use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Element;
use web_sys::js_sys::{Array, Date, Function, Object, Reflect};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};

const MESSAGE: &str = "data-date-input-caller-error";
const REJECTION: &str = "data-date-input-rejection";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_date_browser(
    mut today: Signal<Option<String>>,
    should_render: bool,
) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<RejectionObserver>)));
    let cleanup = Rc::clone(&controller);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let active = Rc::clone(&controller);
    use_effect(use_reactive(&should_render, move |should_render| {
        if !should_render {
            drop(active.borrow_mut().take());
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        let data = event.data();
        if let Some(input) = data.downcast::<Element>() {
            if today.peek().is_none() {
                let date = Date::new_0();
                today.set(Some(format!(
                    "{:04}-{:02}-{:02}",
                    date.get_full_year(),
                    date.get_month() + 1,
                    date.get_date(),
                )));
            }
            drop(controller.borrow_mut().take());
            *controller.borrow_mut() = RejectionObserver::attach(input);
        }
    })
}

struct RejectionObserver {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl RejectionObserver {
    fn attach(input: &Element) -> Option<Self> {
        let options = Object::new();
        let filter = Array::of2(&MESSAGE.into(), &REJECTION.into());
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        let input = input.clone();
        let announcer = Announcer::new();
        let previous = RefCell::new((input.get_attribute(MESSAGE), input.get_attribute(REJECTION)));
        let callback = Closure::<dyn Fn()>::own_aborting({
            let input = input.clone();
            move || {
                announcer.withdraw_pending();
                let next = (input.get_attribute(MESSAGE), input.get_attribute(REJECTION));
                let old = previous.replace(next.clone());
                // Field already reads new messages. Repeat only the same
                // caller message for a different surfaced rejection.
                if next.0 == old.0
                    && next.1 != old.1
                    && let (Some(message), Some(rejection)) = next
                    && !message.is_empty()
                    && !rejection.is_empty()
                {
                    let anchor = input.clone();
                    announcer.announce(&input, message, AnnouncePoliteness::Assertive, move || {
                        anchor.is_connected()
                            && anchor.get_attribute(REJECTION).as_deref() == Some(&rejection)
                    });
                }
            }
        });
        let observer = MutationObserver::new(callback.as_js_value().unchecked_ref()).ok()?;
        observer.observe(&input, &options).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for RejectionObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
