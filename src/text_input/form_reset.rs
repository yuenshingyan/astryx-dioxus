use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::{Object, Reflect};
use web_sys::{Element, Window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

pub(super) fn use_form_reset(update: Arc<dyn Fn() + Send + Sync>) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<ResetBinding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.borrow_mut().take());
        if let Some(input) = event.data().downcast::<Element>() {
            *binding.borrow_mut() = ResetBinding::new(input, update.clone());
        }
    })
}

struct ResetBinding {
    view: Window,
    timer: Rc<Cell<Option<i32>>>,
    _listener: InputSubscription,
}

impl ResetBinding {
    fn new(input: &Element, update: Arc<dyn Fn() + Send + Sync>) -> Option<Self> {
        let document = input.owner_document()?;
        let view = document.default_view()?;
        let timer = Rc::new(Cell::new(None));
        let pending = timer.clone();
        let callback = Closure::<dyn Fn()>::own_aborting(move || {
            pending.set(None);
            update();
        });
        let listener = listen_input(
            &document,
            "reset",
            {
                let input = input.clone();
                let view = view.clone();
                let timer = timer.clone();
                move |event| {
                    if let Some(target) = event.target()
                        && Reflect::get(input.as_ref(), &"form".into())
                            .is_ok_and(|form| Object::is(&form, target.as_ref()))
                    {
                        if let Some(id) = timer.take() {
                            view.clear_timeout_with_handle(id);
                        }
                        // Reapply the current volatile value after the native reset default action.
                        timer.set(
                            view.set_timeout_with_callback_and_timeout_and_arguments_0(
                                callback.as_ref().unchecked_ref(),
                                0,
                            )
                            .ok(),
                        );
                    }
                    Ok(())
                }
            },
            InputListenerOptions {
                is_capture: true,
                ..Default::default()
            },
        )
        .ok()?;
        Some(Self {
            view,
            timer,
            _listener: listener,
        })
    }
}

impl Drop for ResetBinding {
    fn drop(&mut self) {
        if let Some(id) = self.timer.take() {
            self.view.clear_timeout_with_handle(id);
        }
    }
}
