use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Element, EventTarget, HtmlElement, HtmlInputElement, MediaQueryList, MouseEvent, PointerEvent,
    Window,
};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::touch_hit_area::TouchHitArea;

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
    type Row;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &Row) -> JsValue;
}

pub(super) fn use_checkbox_controller(owner: String) -> EventHandler<MountedEvent> {
    let registration = use_hook(|| Rc::new(RefCell::new(None::<Registration>)));
    let cleanup = registration.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(registration.borrow_mut().take());
        if let Some(input) = event
            .data()
            .downcast::<Element>()
            .and_then(|node| node.dyn_ref::<HtmlInputElement>())
        {
            *registration.borrow_mut() = Registration::new(input, owner.clone());
        }
    })
}

struct Registration {
    state: Rc<State>,
    observer: MutationObserver,
    _mutations: Closure<dyn Fn(Array)>,
    _listeners: Vec<InputSubscription>,
}

struct State {
    input: HtmlInputElement,
    row: HtmlElement,
    view: Window,
    coarse: Option<MediaQueryList>,
    owner: String,
    announcer: Announcer,
    was_busy: Cell<bool>,
    pending: Cell<Option<i32>>,
    restore: Closure<dyn Fn()>,
    press: Cell<Option<(f64, f64)>>,
    hit: RefCell<Option<TouchHitArea>>,
    reason: RefCell<Option<String>>,
    tip: RefCell<Option<PressRegistration>>,
}

impl Registration {
    fn new(input: &HtmlInputElement, owner: String) -> Option<Self> {
        let row: HtmlElement = input
            .closest(".astryx-checkbox-input__row")
            .ok()??
            .dyn_into()
            .ok()?;
        let document = input.owner_document()?;
        let view = document.default_view()?;
        let coarse = view.match_media("(pointer: coarse)").ok().flatten();
        let state = Rc::new_cyclic(|weak: &Weak<State>| {
            let weak = weak.clone();
            State {
                input: input.clone(),
                row,
                view,
                coarse,
                owner,
                announcer: Announcer::new(),
                was_busy: Cell::new(false),
                pending: Cell::default(),
                press: Cell::default(),
                hit: RefCell::default(),
                reason: RefCell::default(),
                tip: RefCell::default(),
                restore: Closure::own_aborting(move || {
                    if let Some(state) = weak.upgrade() {
                        state.pending.set(None);
                        state.sync();
                    }
                }),
            }
        });
        let listeners = [
            (
                state.row.unchecked_ref::<EventTarget>(),
                "pointerdown",
                false,
            ),
            (state.row.unchecked_ref(), "pointercancel", false),
            (state.row.unchecked_ref(), "click", false),
            (input.unchecked_ref(), "click", true),
            (input.unchecked_ref(), "change", false),
            (document.unchecked_ref(), "reset", true),
        ]
        .into_iter()
        .map(|(target, name, is_capture)| {
            let weak = Rc::downgrade(&state);
            listen_input(
                target,
                name,
                move |event| {
                    let Some(state) = weak.upgrade() else {
                        return Ok(());
                    };
                    match (name, is_capture) {
                        ("pointerdown", _) => {
                            state.press.set(
                                event
                                    .dyn_ref::<PointerEvent>()
                                    .filter(|pointer| {
                                        state.is_coarse()
                                            && pointer.is_primary()
                                            && pointer.button() == 0
                                            && event.target().as_ref()
                                                == Some(state.row.unchecked_ref())
                                    })
                                    .map(|pointer| {
                                        (
                                            f64::from(pointer.client_x()),
                                            f64::from(pointer.client_y()),
                                        )
                                    }),
                            );
                        }
                        ("pointercancel", _) => state.press.set(None),
                        ("click", true) if !state.can_activate() => event.prevent_default(),
                        ("click", false) => {
                            if let Some((x, y)) = state.press.take()
                                && state.can_activate()
                                && state.is_coarse()
                                && state.row.has_attribute("data-hit-area")
                                && event.target().as_ref() == Some(state.row.unchecked_ref())
                                && event
                                    .dyn_ref::<MouseEvent>()
                                    .is_some_and(|event| event.detail() != 0)
                            {
                                let bounds = state.row.unchecked_ref::<Row>().bounds();
                                let edge = |side: &str| {
                                    Reflect::get(&bounds, &side.into())
                                        .ok()
                                        .and_then(|edge| edge.as_f64())
                                        .unwrap_or_default()
                                };
                                if x < edge("left")
                                    || x > edge("right")
                                    || y < edge("top")
                                    || y > edge("bottom")
                                {
                                    state.input.click();
                                }
                            }
                        }
                        ("change", _) => state.schedule_restore(),
                        ("reset", _) => {
                            if let Some(target) = event.target()
                                && Reflect::get(state.input.as_ref(), &"form".into())
                                    .is_ok_and(|form| Object::is(&form, target.as_ref()))
                            {
                                state.schedule_restore();
                            }
                        }
                        _ => {}
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture,
                    ..Default::default()
                },
            )
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
        let weak = Rc::downgrade(&state);
        let mutations = Closure::<dyn Fn(Array)>::own_aborting(move |records: Array| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if records.iter().any(|record| {
                let name = Reflect::get(&record, &"attributeName".into())
                    .ok()
                    .and_then(|value| value.as_string());
                matches!(name.as_deref(), Some("data-checked" | "data-mixed"))
            }) {
                state.sync();
            }
            state.sync_interaction();
        });
        let constructor: Function = Reflect::get(state.view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(mutations.as_js_value()))
                .ok()?
                .unchecked_into();
        let registration = Self {
            state,
            observer,
            _mutations: mutations,
            _listeners: listeners,
        };
        registration.observe(
            input,
            &[
                "data-checked",
                "data-mixed",
                "aria-busy",
                "data-astryx-checkbox-disabled-message",
            ],
        )?;
        registration.observe(&registration.state.row, &["data-hit-area"])?;
        registration.state.sync();
        registration
            .state
            .announcer
            .prepare(input, AnnouncePoliteness::Polite);
        registration.state.sync_interaction();
        Some(registration)
    }

    fn observe(&self, element: &Element, attributes: &[&str]) -> Option<()> {
        let options = Object::new();
        let filter: Array = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        self.observer.observe(element, &options).ok()
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Some(id) = self.state.pending.take() {
            self.state.view.clear_timeout_with_handle(id);
        }
    }
}

impl State {
    fn is_coarse(&self) -> bool {
        self.coarse.as_ref().is_some_and(MediaQueryList::matches)
    }
    fn can_activate(&self) -> bool {
        !is_busy(&self.input)
            && !self.input.has_attribute("aria-disabled")
            && !self.input.read_only()
    }

    fn sync(&self) {
        self.input
            .set_checked(self.input.get_attribute("data-checked").as_deref() == Some("true"));
        self.input
            .set_indeterminate(self.input.get_attribute("data-mixed").as_deref() == Some("true"));
    }

    fn schedule_restore(&self) {
        if let Some(id) = self.pending.take() {
            self.view.clear_timeout_with_handle(id);
        }
        self.pending.set(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.restore.as_ref().unchecked_ref(),
                    0,
                )
                .ok(),
        );
    }

    fn sync_interaction(&self) {
        if self.row.has_attribute("data-hit-area") {
            let mut hit = self.hit.borrow_mut();
            if hit.is_none() {
                *hit = TouchHitArea::hold(&self.row);
            }
        } else {
            self.hit.borrow_mut().take();
        }
        let busy = is_busy(&self.input);
        if self.was_busy.replace(busy) != busy {
            if busy {
                let input = self.input.clone();
                let message = input
                    .get_attribute("data-astryx-checkbox-loading-message")
                    .unwrap_or_default();
                self.announcer.announce(
                    &self.input,
                    message,
                    AnnouncePoliteness::Polite,
                    move || input.is_connected() && is_busy(&input),
                );
            } else {
                self.announcer.withdraw_pending();
            }
        }
        let reason = self
            .input
            .get_attribute("data-astryx-checkbox-disabled-message");
        if *self.reason.borrow() == reason {
            return;
        }
        *self.reason.borrow_mut() = reason.clone();
        self.tip.borrow_mut().take();
        if let Some(reason) = reason.filter(|reason| !reason.is_empty()) {
            let tip = PressRegistration::attach(
                &self.row,
                PressFeedbackConfig {
                    id: self.owner.clone(),
                    label: String::new(),
                    tooltip: Some(reason),
                    is_icon_only: false,
                    is_loading: false,
                    is_disabled: false,
                },
                None,
                true,
            );
            if let Some(tip) = &tip
                && self
                    .input
                    .owner_document()
                    .and_then(|document| document.active_element())
                    .as_ref()
                    == Some(self.input.unchecked_ref())
            {
                tip.preview();
            }
            *self.tip.borrow_mut() = tip;
        }
    }
}

fn is_busy(input: &HtmlInputElement) -> bool {
    input.get_attribute("aria-busy").as_deref() == Some("true")
}
