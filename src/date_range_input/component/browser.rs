use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Event, EventTarget, MouseEvent, Node};

use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};

const MESSAGE: &str = "data-range-tooltip";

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

#[derive(Clone, Copy)]
pub(super) enum TooltipTarget {
    Control,
    Status,
}

pub(super) fn use_range_tooltip(
    owner: String,
    target: TooltipTarget,
    should_render: bool,
) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<RangeTooltip>)));
    let cleanup = Rc::clone(&controller);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let active = Rc::clone(&controller);
    use_effect(use_reactive(&should_render, move |should_render| {
        if !should_render {
            drop(active.borrow_mut().take());
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        let data = event.data();
        let Some(control) = data
            .downcast::<Element>()
            .and_then(|node| node.closest("[data-range-owner]").ok().flatten())
            .filter(|root| {
                root.get_attribute("data-range-owner").as_deref() == Some(owner.as_str())
            })
        else {
            return;
        };
        *controller.borrow_mut() = RangeTooltip::attach(control, owner.clone(), target);
    })
}

struct RangeTooltip {
    observer: MutationObserver,
    _on_message: Closure<dyn Fn()>,
    gesture: Option<StatusGesture>,
}

struct State {
    control: Element,
    owner: String,
    target: TooltipTarget,
    registration: RefCell<Option<PressRegistration>>,
}

impl RangeTooltip {
    fn attach(control: Element, owner: String, target: TooltipTarget) -> Option<Self> {
        let state = Rc::new(State {
            control,
            owner,
            target,
            registration: RefCell::default(),
        });
        let on_message = Closure::<dyn Fn()>::own_aborting({
            let state = Rc::clone(&state);
            move || state.sync()
        });
        let options = Object::new();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE).ok()?;
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            &Array::of1(&MESSAGE.into()),
        )
        .ok()?;
        let observer = MutationObserver::new(on_message.as_js_value().unchecked_ref()).ok()?;
        observer.observe(&state.control, &options).ok()?;
        let mut controller = Self {
            observer,
            _on_message: on_message,
            gesture: None,
        };
        if matches!(target, TooltipTarget::Status) {
            controller.gesture = Some(StatusGesture::attach(&state)?);
        }
        state.sync();
        Some(controller)
    }
}

impl Drop for RangeTooltip {
    fn drop(&mut self) {
        drop(self.gesture.take());
        self.observer.disconnect();
    }
}

impl State {
    fn sync(&self) {
        let Some(message) = self
            .control
            .get_attribute(MESSAGE)
            .filter(|message| !message.is_empty())
        else {
            drop(self.registration.borrow_mut().take());
            return;
        };
        let config = PressFeedbackConfig {
            id: self.owner.clone(),
            label: String::new(),
            tooltip: Some(message),
            is_icon_only: false,
            is_loading: false,
            is_disabled: false,
        };
        if let Some(tooltip) = self.registration.borrow().as_ref() {
            tooltip.update(config);
            return;
        }
        let Some(tooltip) = PressRegistration::attach(
            &self.control,
            config,
            None,
            matches!(self.target, TooltipTarget::Control),
        ) else {
            return;
        };
        if let Some(focus) = self
            .control
            .owner_document()
            .and_then(|doc| doc.active_element())
            && self.control.contains(Some(&focus))
        {
            tooltip.preview();
        }
        *self.registration.borrow_mut() = Some(tooltip);
    }
}

struct StatusGesture {
    _pointerdown: Listener,
    _click: Listener,
}

impl StatusGesture {
    fn attach(state: &Rc<State>) -> Option<Self> {
        let view = state.control.owner_document()?.default_view()?;
        let was_open = Rc::new(Cell::new(false));
        // Shared tooltip handling may hide it on pointerdown; sample first.
        let pointerdown = Listener::attach(view.as_ref(), "pointerdown", true, {
            let state = Rc::downgrade(state);
            let was_open = Rc::clone(&was_open);
            move |event| {
                let Some(state) = state.upgrade() else { return };
                let target = event
                    .target()
                    .and_then(|target| target.dyn_into::<Node>().ok());
                was_open.set(
                    state.control.contains(target.as_ref())
                        && state
                            .registration
                            .borrow()
                            .as_ref()
                            .is_some_and(PressRegistration::is_open),
                );
            }
        })?;
        let click = Listener::attach(state.control.as_ref(), "click", false, {
            let state = Rc::downgrade(state);
            move |event| {
                let Some(state) = state.upgrade() else { return };
                if !event
                    .dyn_ref::<MouseEvent>()
                    .is_some_and(|mouse| mouse.detail() != 0)
                    || !view
                        .match_media("(hover: none)")
                        .ok()
                        .flatten()
                        .is_some_and(|query| query.matches())
                {
                    return;
                }
                let should_hide = was_open.replace(false);
                if let Some(tooltip) = state.registration.borrow().as_ref() {
                    if should_hide {
                        tooltip.hide();
                    } else {
                        tooltip.preview();
                    }
                }
            }
        })?;
        Some(Self {
            _pointerdown: pointerdown,
            _click: click,
        })
    }
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    fn attach(
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        run: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback = Closure::<dyn Fn(Event)>::own_aborting(run);
        target
            .add_event_listener_with_callback_and_bool(
                name,
                callback.as_js_value().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            self.is_capture,
        );
    }
}
