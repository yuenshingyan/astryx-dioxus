use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Number, Reflect};
use web_sys::{Element, Event, PointerEvent};

use super::{Hold, Phase, State};
use crate::toast::browser::{Listener, field, now};

const INTERACTIVE: &str = "button,a[href],input,select,textarea,[role=button],[role=link],[tabindex],[contenteditable]:not([contenteditable=false])";

#[wasm_bindgen]
extern "C" {
    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> JsValue;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Pen,
    Touch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Pending,
    Vertical,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum TouchClaim {
    #[default]
    Pending,
    Claimed,
    Rejected,
}

#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy)]
struct Gesture {
    origin: Point,
    started: f64,
    height: f64,
    intent: Intent,
    source: Source,
}

#[derive(Default)]
pub(super) struct Swipe {
    gesture: Cell<Option<Gesture>>,
    touch_claim: Cell<TouchClaim>,
}

impl State {
    pub(super) fn listen_swipe(self: &Rc<Self>, listeners: &mut Vec<Listener>) -> Option<()> {
        let card = self.card.as_ref();
        listeners.extend([
            self.listen(card, "pointerdown", None, Self::pen_start)?,
            self.listen(card, "pointermove", None, Self::pen_move)?,
            self.listen(card, "pointerup", None, Self::pen_end)?,
            self.listen(card, "pointercancel", None, |state, _| state.reset_swipe())?,
            self.listen(card, "lostpointercapture", None, |state, _| {
                state.reset_swipe()
            })?,
            self.listen(card, "touchstart", Some(true), Self::touch_start)?,
            self.listen(card, "touchmove", Some(false), Self::touch_move)?,
            self.listen(card, "touchend", None, Self::touch_end)?,
            self.listen(card, "touchcancel", None, |state, _| {
                state.swipe.touch_claim.set(TouchClaim::Pending);
                state.reset_swipe();
            })?,
        ]);
        Some(())
    }

    fn reset_swipe(self: &Rc<Self>) {
        if self.phase.get() != Phase::Active {
            return;
        }
        self.swipe.gesture.set(None);
        let style = self.card.style();
        for property in [
            "transition-duration",
            "--_toast-swipe-y",
            "--_toast-swipe-exit-y",
            "--_toast-swipe-opacity",
            "--_toast-swipe-scale",
        ] {
            let _ = style.remove_property(property);
        }
        self.resume(Hold::Gesture);
    }

    fn begin_swipe(self: &Rc<Self>, event: &Event, origin: Point, source: Source) {
        if self.phase.get() != Phase::Active
            || event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .and_then(|target| target.closest(INTERACTIVE).ok().flatten())
                .is_some()
        {
            return;
        }
        if self.swipe.gesture.get().is_some() {
            self.reset_swipe();
            return;
        }
        self.pause(Hold::Gesture);
        self.swipe.gesture.set(Some(Gesture {
            origin,
            started: now(&self.view),
            height: field(
                &self.card.unchecked_ref::<LayoutElement>().bounds(),
                "height",
            )
            .as_f64()
            .unwrap_or(1.0)
            .max(1.0),
            intent: Intent::Pending,
            source,
        }));
    }

    fn move_swipe(self: &Rc<Self>, event: &Event, point: Point) {
        let Some(mut gesture) = self.swipe.gesture.get() else {
            return;
        };
        let dx = (point.x - gesture.origin.x).abs();
        let dy = point.y - gesture.origin.y;
        let style = self.card.style();
        if gesture.intent == Intent::Pending {
            if dx > 8.0 && dx > dy.abs() {
                self.reset_swipe();
                return;
            }
            if dy.abs() <= 8.0 || dy.abs() <= dx * 1.2 {
                if gesture.source == Source::Touch && event.cancelable() {
                    event.prevent_default();
                }
                return;
            }
            if dy < 0.0 {
                self.reset_swipe();
                return;
            }
            gesture.intent = Intent::Vertical;
            self.swipe.gesture.set(Some(gesture));
            let _ = style.set_property("transition-duration", "0s");
        }
        if event.cancelable() {
            event.prevent_default();
        }
        let travel = dy.max(0.0);
        let progress = (travel / gesture.height).min(1.0);
        let _ = style.set_property("--_toast-swipe-y", &format!("{travel}px"));
        for (property, value) in [
            ("--_toast-swipe-opacity", 1.0 - progress * 0.4),
            ("--_toast-swipe-scale", 1.0 - progress * 0.02),
        ] {
            if let Ok(value) = Number::from(value).to_fixed(3) {
                let _ = style.set_property(property, &String::from(value));
            }
        }
    }

    fn end_swipe(self: &Rc<Self>, point: Point) {
        let Some(gesture) = self.swipe.gesture.get() else {
            return;
        };
        let travel = (point.y - gesture.origin.y).max(0.0);
        let elapsed = (now(&self.view) - gesture.started).max(1.0);
        if gesture.intent == Intent::Vertical
            && (travel >= (gesture.height * 0.4).max(48.0) || travel / elapsed > 1.2)
        {
            self.swipe.gesture.set(None);
            let style = self.card.style();
            let _ = style.remove_property("transition-duration");
            let _ = style.set_property("--_toast-swipe-exit-y", "120%");
            self.dismiss();
        } else {
            self.reset_swipe();
        }
    }

    fn pen_start(self: &Rc<Self>, event: Event) {
        if let Some((pen, point)) = pen_point(&event) {
            self.begin_swipe(&event, point, Source::Pen);
            if self.swipe.gesture.get().is_some() {
                let _ = self.card.set_pointer_capture(pen.pointer_id());
            }
        }
    }

    fn pen_move(self: &Rc<Self>, event: Event) {
        if let Some((_, point)) = pen_point(&event) {
            self.move_swipe(&event, point);
        }
    }

    fn pen_end(self: &Rc<Self>, event: Event) {
        if let Some((_, point)) = pen_point(&event) {
            self.end_swipe(point);
        }
    }

    fn touch_start(self: &Rc<Self>, event: Event) {
        let touches = field(event.as_ref(), "touches");
        if touch_count(&touches) != 1 {
            self.swipe.touch_claim.set(TouchClaim::Rejected);
            self.reset_swipe();
        } else {
            self.swipe.touch_claim.set(TouchClaim::Pending);
            if let Some(point) = first_touch(&touches) {
                self.begin_swipe(&event, point, Source::Touch);
            }
        }
    }

    fn touch_move(self: &Rc<Self>, event: Event) {
        let touches = field(event.as_ref(), "touches");
        if touch_count(&touches) != 1 {
            return;
        }
        let Some(point) = first_touch(&touches) else {
            return;
        };
        let claim = &self.swipe.touch_claim;
        if let Some(gesture) = self.swipe.gesture.get()
            && claim.get() == TouchClaim::Pending
        {
            let dx = point.x - gesture.origin.x;
            let dy = point.y - gesture.origin.y;
            if dx != 0.0 || dy != 0.0 {
                claim.set(if dy > 0.0 && dy > dx.abs() {
                    TouchClaim::Claimed
                } else {
                    TouchClaim::Rejected
                });
            }
        }
        if claim.get() == TouchClaim::Rejected {
            self.reset_swipe();
            return;
        }
        // Pan ownership survives a reset of the visible drag; don't return the touch to scroll.
        if claim.get() == TouchClaim::Claimed && event.cancelable() {
            event.prevent_default();
        }
        self.move_swipe(&event, point);
    }

    fn touch_end(self: &Rc<Self>, event: Event) {
        if let Some(point) = first_touch(&field(event.as_ref(), "changedTouches")) {
            self.end_swipe(point);
        }
        self.swipe.touch_claim.set(TouchClaim::Pending);
    }
}

fn pen_point(event: &Event) -> Option<(&PointerEvent, Point)> {
    let pen = event
        .dyn_ref::<PointerEvent>()
        .filter(|pen| pen.pointer_type() == "pen")?;
    Some((pen, coordinates(event.as_ref())?))
}

fn coordinates(point: &JsValue) -> Option<Point> {
    Some(Point {
        x: field(point, "clientX").as_f64()?,
        y: field(point, "clientY").as_f64()?,
    })
}

fn touch_count(list: &JsValue) -> u32 {
    field(list, "length").as_f64().unwrap_or_default() as u32
}

fn first_touch(list: &JsValue) -> Option<Point> {
    coordinates(&Reflect::get(list, &0.into()).ok()?)
}
