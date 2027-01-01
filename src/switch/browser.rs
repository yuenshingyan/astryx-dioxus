use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Date, Function, Object, Reflect, parse_float};
use web_sys::{
    Document, Element, Event, EventTarget, HtmlElement, HtmlInputElement, MediaQueryList,
    MouseEvent, PointerEvent, Window,
};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::touch_hit_area::TouchHitArea;
use crate::utils::touch_queries::TOUCH_QUERY;

use super::use_switch_touch::{SwitchTouch, report};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_switch_controller(owner: String) -> EventHandler<MountedEvent> {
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
    control: HtmlElement,
    row: Element,
    track: HtmlElement,
    thumb: HtmlElement,
    document: Document,
    view: Window,
    coarse: Option<MediaQueryList>,
    reduced: Option<MediaQueryList>,
    owner: String,
    announcer: Announcer,
    was_busy: Cell<bool>,
    pending: Cell<Option<i32>>,
    restore: Closure<dyn Fn()>,
    hit: RefCell<Option<TouchHitArea>>,
    reason: RefCell<Option<String>>,
    tip: RefCell<Option<PressRegistration>>,
    press: RefCell<Option<Press>>,
    suppressed: Cell<Option<SuppressedClick>>,
    motion: RefCell<Option<Rc<SwitchTouch>>>,
}

struct Press {
    id: i32,
    drag: Option<Drag>,
    _listeners: Vec<InputSubscription>,
}

struct Drag {
    from: bool,
    to: bool,
    start_x: f64,
    start_y: f64,
    direction: f64,
    travel: f64,
    flip_distance: f64,
    phase: DragPhase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragPhase {
    Waiting,
    Dragging,
}

#[derive(Clone, Copy)]
enum PresentationChange {
    Pointer,
    Reduction,
}

#[derive(Clone, Copy)]
struct SuppressedClick {
    id: i32,
    until: f64,
}

impl Registration {
    fn new(input: &HtmlInputElement, owner: String) -> Option<Self> {
        let control: HtmlElement = input.parent_element()?.dyn_into().ok()?;
        let row = control.parent_element()?;
        let track: HtmlElement = input.next_element_sibling()?.dyn_into().ok()?;
        let thumb: HtmlElement = track.first_element_child()?.dyn_into().ok()?;
        let document = input.owner_document()?;
        let view = document.default_view()?;
        let coarse = view.match_media(TOUCH_QUERY).ok().flatten();
        let reduced = view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten();
        let state = Rc::new_cyclic(|weak: &Weak<State>| {
            let weak = weak.clone();
            State {
                input: input.clone(),
                control,
                row,
                track,
                thumb,
                document,
                view,
                coarse,
                reduced,
                owner,
                announcer: Announcer::new(),
                was_busy: Cell::new(false),
                pending: Cell::default(),
                hit: RefCell::default(),
                reason: RefCell::default(),
                tip: RefCell::default(),
                press: RefCell::default(),
                suppressed: Cell::default(),
                motion: RefCell::default(),
                restore: Closure::own_aborting(move || {
                    if let Some(state) = weak.upgrade() {
                        state.pending.set(None);
                        state.sync();
                    }
                }),
            }
        });
        let mut listeners = [
            (
                state.row.unchecked_ref::<EventTarget>(),
                "pointerdown",
                false,
                true,
            ),
            (state.row.unchecked_ref(), "keydown", false, false),
            (state.row.unchecked_ref(), "click", true, false),
            (input.unchecked_ref(), "change", false, false),
            (state.document.unchecked_ref(), "reset", true, false),
        ]
        .into_iter()
        .map(|(target, name, is_capture, is_passive)| {
            let weak = Rc::downgrade(&state);
            listen_input(
                target,
                name,
                move |event| {
                    let Some(state) = weak.upgrade() else {
                        return Ok(());
                    };
                    match name {
                        "pointerdown" => {
                            if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
                                state.start(pointer);
                            }
                        }
                        "keydown" => state.set_modality(false),
                        "click" => state.click(&event),
                        "change" => {
                            state.paint();
                            state.schedule_restore();
                        }
                        "reset" => {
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
                    is_passive,
                    ..Default::default()
                },
            )
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
        for (query, kind) in [
            (state.coarse.as_ref(), PresentationChange::Pointer),
            (state.reduced.as_ref(), PresentationChange::Reduction),
        ] {
            let Some(query) = query else {
                continue;
            };
            let weak = Rc::downgrade(&state);
            listeners.push(
                listen_input(
                    query.unchecked_ref(),
                    "change",
                    move |_| {
                        if let Some(state) = weak.upgrade() {
                            match kind {
                                PresentationChange::Pointer => {
                                    state.cancel_press();
                                    state.sync_presentation();
                                    state.paint();
                                }
                                PresentationChange::Reduction => {
                                    if let Some(motion) = state.motion.borrow().clone() {
                                        report(motion.reduction_changed());
                                    }
                                }
                            }
                        }
                        Ok(())
                    },
                    InputListenerOptions::default(),
                )
                .ok()?,
            );
        }
        let weak = Rc::downgrade(&state);
        let mutations = Closure::<dyn Fn(Array)>::own_aborting(move |records: Array| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if records.iter().any(|record| {
                field(&record, "attributeName").as_string().as_deref() == Some("data-checked")
            }) {
                if state.press.borrow().is_some() {
                    state.clear_press();
                }
                state.sync();
            }
            if records.iter().any(|record| {
                field(&record, "attributeName").as_string().as_deref() == Some("data-size")
            }) {
                state.cancel_press();
                if let Some(motion) = state.motion.borrow().clone() {
                    report(motion.geometry_changed());
                }
            }
            state.sync_availability();
            state.sync_busy();
        });
        let constructor: Function = field(state.view.as_ref(), "MutationObserver")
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
        let options = Object::new();
        let filter: Array = [
            "data-checked",
            "data-size",
            "aria-disabled",
            "aria-busy",
            "disabled",
            "data-astryx-switch-disabled-message",
        ]
        .into_iter()
        .map(JsValue::from_str)
        .collect();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        registration.observer.observe(input, &options).ok()?;
        registration
            .observer
            .observe(&registration.state.control, &options)
            .ok()?;
        registration.state.sync();
        registration
            .state
            .announcer
            .prepare(input, AnnouncePoliteness::Polite);
        registration.state.sync_availability();
        registration.state.sync_busy();
        Some(registration)
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Some(id) = self.state.pending.take() {
            self.state.view.clear_timeout_with_handle(id);
        }
        drop(self.state.clear_press());
        self.state.set_modality(false);
        self.state.motion.borrow_mut().take();
    }
}

impl State {
    fn is_disabled(&self) -> bool {
        self.input.get_attribute("aria-disabled").as_deref() == Some("true")
            || self.input.matches(":disabled").unwrap_or(false)
    }

    fn can_press(&self) -> bool {
        !is_busy(&self.input) && !self.is_disabled()
    }

    fn now(&self) -> f64 {
        let clock = field(self.view.as_ref(), "performance");
        field(&clock, "now")
            .dyn_into::<Function>()
            .ok()
            .and_then(|now| now.call0(&clock).ok()?.as_f64())
            .unwrap_or_else(Date::now)
    }

    fn paint(&self) {
        let next = self
            .input
            .get_attribute("data-switch-preview")
            .map_or_else(|| self.input.checked(), |preview| preview == "on");
        let motion = self.motion.borrow().clone();
        if let Some(motion) = motion {
            report(motion.sync(
                self.input.get_attribute("data-checked").as_deref() == Some("true"),
                next,
            ));
        }
    }

    fn set_modality(&self, is_touch: bool) {
        if is_touch {
            let _ = self
                .row
                .set_attribute("data-astryx-switch-pointer", "touch");
        } else {
            let _ = self.row.remove_attribute("data-astryx-switch-pointer");
        }
    }

    fn start(self: &Rc<Self>, event: &PointerEvent) {
        if self.press.borrow().is_some()
            || !event.is_primary()
            || event.button() != 0
            || !self.can_press()
        {
            return;
        }
        let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
        else {
            return;
        };
        if target
            .closest("button,a[href],input")
            .ok()
            .flatten()
            .is_some_and(|actual| &actual != self.input.unchecked_ref::<Element>())
        {
            return;
        }
        let is_touch = event.pointer_type() == "touch";
        self.suppressed.set(None);
        self.set_modality(is_touch);
        let drag = (is_touch && self.control.contains(Some(&target))).then(|| {
            let direction = if self.computed(&self.track, "direction") == "rtl" {
                -1.0
            } else {
                1.0
            };
            let travel = f64::from(self.track.client_width() - self.thumb.offset_width())
                - 2.0 * parse_float(&self.computed(&self.thumb, "inset-inline-start"));
            let from = self.input.checked();
            Drag {
                from,
                to: from,
                direction,
                travel,
                flip_distance: f64::from(self.track.offset_width() - self.thumb.offset_width()),
                start_x: f64::from(event.client_x()),
                start_y: f64::from(event.client_y()),
                phase: DragPhase::Waiting,
            }
        });
        let Some(listeners) = self.gesture_listeners() else {
            return;
        };
        if is_touch && let Some(motion) = self.motion.borrow().clone() {
            report(motion.begin());
        }
        let _ = self.row.set_attribute("data-astryx-press", "on");
        *self.press.borrow_mut() = Some(Press {
            id: event.pointer_id(),
            drag,
            _listeners: listeners,
        });
    }

    fn gesture_listeners(self: &Rc<Self>) -> Option<Vec<InputSubscription>> {
        [
            (
                self.view.unchecked_ref::<EventTarget>(),
                "pointermove",
                true,
            ),
            (self.view.unchecked_ref(), "pointerup", true),
            (self.view.unchecked_ref(), "pointercancel", true),
            (self.view.unchecked_ref(), "lostpointercapture", true),
            (self.view.unchecked_ref(), "blur", false),
            (self.document.unchecked_ref(), "visibilitychange", true),
        ]
        .into_iter()
        .map(|(target, name, is_capture)| {
            let weak = Rc::downgrade(self);
            listen_input(
                target,
                name,
                move |event| {
                    let Some(state) = weak.upgrade() else {
                        return Ok(());
                    };
                    if name == "blur"
                        || (name == "visibilitychange"
                            && field(state.document.as_ref(), "hidden").as_bool() == Some(true))
                    {
                        state.cancel_press();
                    } else if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
                        let owns_pointer = state
                            .press
                            .borrow()
                            .as_ref()
                            .is_some_and(|press| press.id == pointer.pointer_id());
                        if !owns_pointer {
                            return Ok(());
                        }
                        match name {
                            "pointermove" => state.move_press(pointer),
                            "pointerup" => state.release(pointer),
                            "pointercancel" | "lostpointercapture" => state.cancel_press(),
                            _ => {}
                        }
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture,
                    is_passive: is_capture,
                    ..Default::default()
                },
            )
            .ok()
        })
        .collect()
    }

    fn move_press(&self, event: &PointerEvent) {
        if !self.can_press() || (event.pointer_type() != "touch" && event.buttons() & 1 == 0) {
            self.cancel_press();
            return;
        }
        let mut press = self.press.borrow_mut();
        let Some(drag) = press.as_mut().and_then(|press| press.drag.as_mut()) else {
            return;
        };
        let dx = (f64::from(event.client_x()) - drag.start_x) * drag.direction;
        let dy = f64::from(event.client_y()) - drag.start_y;
        if drag.phase == DragPhase::Waiting {
            if dy.abs() > 6.0 && dy.abs() > dx.abs() {
                drop(press);
                self.cancel_press();
                return;
            }
            if dx.abs() < 6.0 || dx.abs() < dy.abs() {
                return;
            }
            drag.phase = DragPhase::Dragging;
        }
        let x = (if drag.from { drag.travel } else { 0.0 }) + dx;
        let x = if drag.travel.is_nan() {
            f64::NAN
        } else {
            x.min(drag.travel).max(0.0)
        };
        let toward_other = if drag.from { -dx } else { dx };
        if drag.to == drag.from && toward_other >= drag.flip_distance {
            drag.to = !drag.from;
        } else if drag.to != drag.from && toward_other < 0.0 {
            drag.to = drag.from;
        }
        let _ = self
            .input
            .set_attribute("data-switch-preview", if drag.to { "on" } else { "off" });
        if let Some(motion) = self.motion.borrow().clone() {
            report(motion.track(dx, drag.to));
        } else {
            // A touch on a fine-primary-pointer device retains its existing direct path.
            let _ = self
                .control
                .style()
                .set_property("--_switch-drag-x", &format!("{}px", x * drag.direction));
        }
        drop(press);
        self.paint();
    }

    fn release(&self, event: &PointerEvent) {
        let is_dragging = self
            .press
            .borrow()
            .as_ref()
            .and_then(|press| press.drag.as_ref())
            .is_some_and(|drag| drag.phase == DragPhase::Dragging);
        if is_dragging {
            self.move_press(event);
        }
        let Some(press) = self.clear_press() else {
            return;
        };
        let id = press.id;
        let drag = press.drag;
        if let Some(motion) = self.motion.borrow().clone() {
            report(
                motion.end(
                    drag.as_ref()
                        .filter(|drag| drag.phase == DragPhase::Dragging)
                        .map_or(self.input.checked(), |drag| drag.to),
                ),
            );
        }
        drop(press._listeners);
        // A drag owns the native release; taps still follow the label/input click path.
        if let Some(drag) = drag.filter(|drag| drag.phase == DragPhase::Dragging) {
            self.suppressed.set(Some(SuppressedClick {
                id,
                until: self.now() + 500.0,
            }));
            if drag.to != self.input.checked() && self.can_press() {
                self.input.click();
            }
        }
        self.paint();
    }

    fn clear_press(&self) -> Option<Press> {
        let press = self.press.borrow_mut().take();
        let _ = self.row.remove_attribute("data-astryx-press");
        let _ = self.input.remove_attribute("data-switch-preview");
        let _ = self.control.style().remove_property("--_switch-drag-x");
        press
    }

    fn cancel_press(&self) {
        if self.clear_press().is_some()
            && let Some(motion) = self.motion.borrow().clone()
        {
            report(motion.end(self.input.checked()));
        }
        self.paint();
    }

    fn click(&self, event: &Event) {
        let has_pointer_id = Reflect::has(event.as_ref(), &"pointerId".into()).unwrap_or(false);
        let pointer_id = field(event.as_ref(), "pointerId").as_f64();
        let from_touch = field(
            &field(event.as_ref(), "sourceCapabilities"),
            "firesTouchEvents",
        )
        .as_bool()
            == Some(true);
        if let Some(suppressed) = self.suppressed.get()
            && self.now() < suppressed.until
            && event.is_trusted()
            && event
                .dyn_ref::<MouseEvent>()
                .is_some_and(|mouse| mouse.detail() > 0)
            && (!has_pointer_id || pointer_id == Some(f64::from(suppressed.id)) || from_touch)
        {
            event.prevent_default();
            event.stop_immediate_propagation();
            self.suppressed.set(None);
        } else if event.target().as_ref() == Some(self.input.unchecked_ref()) && !self.can_press() {
            event.prevent_default();
        }
    }

    fn sync(&self) {
        self.input
            .set_checked(self.input.get_attribute("data-checked").as_deref() == Some("true"));
        self.paint();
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

    fn sync_presentation(&self) {
        let should_attach =
            !self.is_disabled() && self.coarse.as_ref().is_some_and(MediaQueryList::matches);
        if !should_attach {
            self.motion.borrow_mut().take();
        } else if self.motion.borrow().is_none() {
            match self
                .row
                .clone()
                .dyn_into::<HtmlElement>()
                .map_err(JsValue::from)
                .and_then(|row| SwitchTouch::attach(&self.input, &row, &self.track, &self.thumb))
            {
                Ok(motion) => *self.motion.borrow_mut() = Some(motion),
                Err(error) => report(Err(error)),
            }
        }
    }

    fn sync_availability(&self) {
        if !self.can_press() {
            self.cancel_press();
        }
        self.sync_presentation();
        if self.is_disabled() {
            self.hit.borrow_mut().take();
        } else {
            let mut hit = self.hit.borrow_mut();
            if hit.is_none() {
                *hit = TouchHitArea::hold(&self.control);
            }
        }
        let reason = self
            .input
            .get_attribute("data-astryx-switch-disabled-message");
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
                && self.document.active_element().as_ref() == Some(self.input.unchecked_ref())
            {
                tip.preview();
            }
            *self.tip.borrow_mut() = tip;
        }
    }

    fn sync_busy(&self) {
        let busy = is_busy(&self.input);
        if self.was_busy.replace(busy) == busy {
            return;
        }
        if busy {
            let input = self.input.clone();
            let message = input
                .get_attribute("data-astryx-switch-loading-message")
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

    fn computed(&self, element: &Element, attribute: &str) -> String {
        self.view
            .get_computed_style(element)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value(attribute).ok())
            .unwrap_or_default()
    }
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
fn is_busy(input: &HtmlInputElement) -> bool {
    input.get_attribute("aria-busy").as_deref() == Some("true")
}
