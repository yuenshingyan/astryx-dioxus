// Adapted from Astryx Toast/useToastGesture.ts. See THIRD_PARTY_NOTICES.md.
use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Element, Event, HtmlElement, PointerEvent};

use super::browser::{Listener, field};
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;

#[wasm_bindgen]
extern "C" {
    type LayoutElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> JsValue;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Contact {
    Pen(i32),
    Touch(i32),
}

pub(super) enum SwipeDirection {
    Up,
    Down,
}

impl SwipeDirection {
    fn sign(self) -> f64 {
        match self {
            Self::Up => -1.0,
            Self::Down => 1.0,
        }
    }
}

#[derive(Clone, Copy)]
struct Drag {
    contact: Contact,
    x: f64,
    y: f64,
    started: f64,
    direction: f64,
    height: f64,
    has_claim: bool,
}

pub(super) struct Swipe {
    listeners: Vec<Listener>,
    state: Rc<State>,
}

struct State {
    card: HtmlElement,
    interactive: String,
    drag: Cell<Option<Drag>>,
    direction: Box<dyn Fn() -> SwipeDirection>,
    is_enabled: Box<dyn Fn() -> bool>,
    set_hold: Box<dyn Fn(bool)>,
    dismiss: Box<dyn Fn()>,
}

impl Swipe {
    pub(super) fn new(
        card: &HtmlElement,
        direction: impl Fn() -> SwipeDirection + 'static,
        is_enabled: impl Fn() -> bool + 'static,
        set_hold: impl Fn(bool) + 'static,
        dismiss: impl Fn() + 'static,
    ) -> Result<Self, JsValue> {
        let state = Rc::new(State {
            card: card.clone(),
            interactive: format!(
                "{INTERACTIVE_SELECTORS},[tabindex],[contenteditable]:not([contenteditable=false])"
            ),
            drag: Cell::new(None),
            direction: Box::new(direction),
            is_enabled: Box::new(is_enabled),
            set_hold: Box::new(set_hold),
            dismiss: Box::new(dismiss),
        });
        let listen = |name, passive, run: fn(&State, Event)| {
            let state = Rc::downgrade(&state);
            Listener::new(card, name, passive, move |event| {
                if let Some(state) = state.upgrade() {
                    run(&state, event);
                }
            })
        };
        let listeners = vec![
            listen("pointerdown", None, State::pen_start)?,
            listen("pointermove", None, State::pen_move)?,
            listen("pointerup", None, State::pen_end)?,
            listen("pointercancel", None, State::pen_cancel)?,
            listen("lostpointercapture", None, State::pen_cancel)?,
            listen("touchstart", Some(true), State::touch_start)?,
            listen("touchmove", Some(false), State::touch_move)?,
            listen("touchend", None, State::touch_end)?,
            listen("touchcancel", None, |state, _| state.reset())?,
        ];
        Ok(Self { listeners, state })
    }

    pub(super) fn reset(&self) {
        self.state.reset();
    }
}

impl Drop for Swipe {
    fn drop(&mut self) {
        self.listeners.clear();
        self.state.clear();
        let _ = self
            .state
            .card
            .style()
            .remove_property("--_toast-swipe-exit-y");
    }
}

impl State {
    fn clear(&self) -> bool {
        let previous = self.drag.take();
        if let Some(Contact::Pen(pointer)) = previous.map(|drag| drag.contact)
            && self.card.has_pointer_capture(pointer)
        {
            let _ = self.card.release_pointer_capture(pointer);
        }
        let style = self.card.style();
        for property in [
            "--_toast-swipe-y",
            "--_toast-swipe-opacity",
            "--_toast-swipe-scale",
            "transition-duration",
        ] {
            let _ = style.remove_property(property);
        }
        previous.is_some()
    }

    fn reset(&self) {
        if self.clear() {
            (self.set_hold)(false);
        }
    }

    fn begin(&self, event: &Event, contact: Contact, x: f64, y: f64) -> bool {
        if self.drag.get().is_some() || !(self.is_enabled)() {
            return false;
        }
        if event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest(&self.interactive).ok().flatten())
            .is_some_and(|target| self.card.contains(Some(&target)))
        {
            return false;
        }
        (self.set_hold)(true);
        self.drag.set(Some(Drag {
            contact,
            x,
            y,
            started: event.time_stamp(),
            direction: (self.direction)().sign(),
            height: field(
                &self.card.unchecked_ref::<LayoutElement>().bounds(),
                "height",
            )
            .as_f64()
            .unwrap_or(1.0)
            .max(1.0),
            has_claim: false,
        }));
        true
    }

    fn move_contact(&self, event: &Event, contact: Contact, x: f64, y: f64) {
        let Some(mut drag) = self.drag.get().filter(|drag| drag.contact == contact) else {
            return;
        };
        let dx = (x - drag.x).abs();
        let dy = (y - drag.y) * drag.direction;
        let abs_y = dy.abs();
        let style = self.card.style();
        if !drag.has_claim {
            if (dx > 8.0 && dx > abs_y) || (dy < -8.0 && abs_y > dx * 1.2) {
                self.reset();
                return;
            }
            if dy <= 8.0 || dy <= dx * 1.2 {
                return;
            }
            // A non-cancelable touchmove means the browser already owns the gesture.
            if matches!(contact, Contact::Touch(_)) && !event.cancelable() {
                self.reset();
                return;
            }
            drag.has_claim = true;
            self.drag.set(Some(drag));
            let _ = style.set_property("transition-duration", "0s");
        }
        if event.cancelable() {
            event.prevent_default();
        }
        let travel = dy.max(0.0);
        let progress = (travel / drag.height).min(1.0);
        let _ = style.set_property(
            "--_toast-swipe-y",
            &format!("{}px", travel * drag.direction),
        );
        let _ = style.set_property(
            "--_toast-swipe-opacity",
            &(1.0 - progress * 0.4).to_string(),
        );
        let _ = style.set_property("--_toast-swipe-scale", &(1.0 - progress * 0.02).to_string());
    }

    fn end(&self, event: &Event, contact: Contact, y: f64) {
        let Some(drag) = self.drag.get().filter(|drag| drag.contact == contact) else {
            return;
        };
        let travel = ((y - drag.y) * drag.direction).max(0.0);
        if drag.has_claim
            && (travel >= (drag.height * 0.4).max(48.0)
                || travel / (event.time_stamp() - drag.started).max(1.0) > 1.2)
        {
            let _ = self.card.style().set_property(
                "--_toast-swipe-exit-y",
                &format!("{}%", drag.direction * 120.0),
            );
            (self.dismiss)();
        }
        self.reset();
    }

    fn pen_start(&self, event: Event) {
        let Some(point) = event
            .dyn_ref::<PointerEvent>()
            .filter(|point| point.pointer_type() == "pen" && point.button() == 0)
        else {
            return;
        };
        let Some((x, y)) = coordinates(event.as_ref()) else {
            return;
        };
        if self.begin(&event, Contact::Pen(point.pointer_id()), x, y) {
            let _ = self.card.set_pointer_capture(point.pointer_id());
        }
    }

    fn pen_move(&self, event: Event) {
        if let Some((pointer, x, y)) = pen_point(&event) {
            self.move_contact(&event, Contact::Pen(pointer), x, y);
        }
    }

    fn pen_end(&self, event: Event) {
        if let Some((pointer, _, y)) = pen_point(&event) {
            self.end(&event, Contact::Pen(pointer), y);
        }
    }

    fn pen_cancel(&self, event: Event) {
        if let Some(point) = event.dyn_ref::<PointerEvent>()
            && self
                .drag
                .get()
                .is_some_and(|drag| drag.contact == Contact::Pen(point.pointer_id()))
        {
            self.reset();
        }
    }

    fn touch_start(&self, event: Event) {
        let touches = field(event.as_ref(), "touches");
        if touch_count(&touches) != 1 {
            self.reset();
        } else if let Some((contact, x, y)) = touch(&touches, 0) {
            self.begin(&event, contact, x, y);
        }
    }

    fn touch_move(&self, event: Event) {
        if self.has_touch() && touch_count(&field(event.as_ref(), "touches")) != 1 {
            self.reset();
            return;
        }
        let changed = field(event.as_ref(), "changedTouches");
        for index in 0..touch_count(&changed) {
            if let Some((contact, x, y)) = touch(&changed, index) {
                self.move_contact(&event, contact, x, y);
            }
        }
    }

    fn touch_end(&self, event: Event) {
        if self.has_touch() && touch_count(&field(event.as_ref(), "touches")) > 0 {
            self.reset();
            return;
        }
        let changed = field(event.as_ref(), "changedTouches");
        for index in 0..touch_count(&changed) {
            if let Some((contact, _, y)) = touch(&changed, index) {
                self.end(&event, contact, y);
            }
        }
    }

    fn has_touch(&self) -> bool {
        self.drag
            .get()
            .is_some_and(|drag| matches!(drag.contact, Contact::Touch(_)))
    }
}

fn pen_point(event: &Event) -> Option<(i32, f64, f64)> {
    let point = event
        .dyn_ref::<PointerEvent>()
        .filter(|point| point.pointer_type() == "pen")?;
    let (x, y) = coordinates(event.as_ref())?;
    Some((point.pointer_id(), x, y))
}

fn coordinates(point: &JsValue) -> Option<(f64, f64)> {
    Some((
        field(point, "clientX").as_f64()?,
        field(point, "clientY").as_f64()?,
    ))
}

fn touch_count(list: &JsValue) -> u32 {
    field(list, "length").as_f64().unwrap_or_default() as u32
}

fn touch(list: &JsValue, index: u32) -> Option<(Contact, f64, f64)> {
    let point = Reflect::get(list, &index.into()).ok()?;
    let (x, y) = coordinates(&point)?;
    Some((
        Contact::Touch(field(&point, "identifier").as_f64()? as i32),
        x,
        y,
    ))
}
