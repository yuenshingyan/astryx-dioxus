use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Date, Function};
use web_sys::{Event, MouseEvent, PointerEvent, Window};

use super::browser::{DrawerState, Listener, field, matches_click};

const COMPATIBILITY_CLICK_MS: f64 = 800.0;

#[derive(Clone, Copy)]
struct HeldRelease {
    pointer_id: Option<i32>,
    until: f64,
}

/// A Drawer must swallow an already-held press even after entry has settled.
/// The nonmodal hold is panel-local and a second finger must still allow zoom.
#[derive(Default)]
pub(super) struct Entrance {
    last_pointer: RefCell<String>,
    held_presses: RefCell<HashSet<i32>>,
    held_touches: RefCell<HashSet<i32>>,
    held_release: Cell<Option<HeldRelease>>,
}

impl Entrance {
    pub(super) fn listen(state: &Rc<DrawerState>) -> Result<Vec<Listener>, JsValue> {
        [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "touchstart",
            "touchmove",
            "touchend",
            "touchcancel",
            "click",
        ]
        .into_iter()
        .map(|kind| {
            let weak = Rc::downgrade(state);
            Listener::new(state.view.as_ref(), kind, true, move |event| {
                if let Some(state) = weak.upgrade() {
                    state.entrance.on_event(&state, kind, &event);
                }
            })
        })
        .collect()
    }

    fn on_event(&self, state: &DrawerState, kind: &str, event: &Event) {
        match kind {
            "pointerdown" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                self.held_presses.borrow_mut().remove(&pointer.pointer_id());
                self.held_release.set(None);
                let pointer_type = pointer.pointer_type();
                let is_mouse = pointer_type == "mouse";
                let mut previous = self.last_pointer.borrow_mut();
                if !is_mouse {
                    previous.clone_from(&pointer_type);
                }
                let target = event.target().map(JsValue::from).unwrap_or(JsValue::NULL);
                if !state.holds_at(&target) || (is_mouse && *previous == "mouse") {
                    if is_mouse {
                        *previous = pointer_type;
                    }
                    return;
                }
                self.held_presses.borrow_mut().insert(pointer.pointer_id());
                state.clear_scrim_press();
                consume(event);
            }
            "pointermove" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                let pointer_type = pointer.pointer_type();
                if pointer_type != "mouse" || pointer.buttons() == 0 {
                    *self.last_pointer.borrow_mut() = pointer_type;
                }
                if self.held_presses.borrow().contains(&pointer.pointer_id()) {
                    consume(event);
                }
            }
            "pointerup" | "pointercancel" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if self.held_presses.borrow_mut().remove(&pointer.pointer_id()) {
                    self.mark_release(&state.view, Some(pointer.pointer_id()));
                    consume(event);
                }
            }
            "touchstart" => {
                let mut held = self.held_touches.borrow_mut();
                let mut is_held = false;
                for (id, touch) in changed_touches(event) {
                    held.remove(&id);
                    if state.holds_at(&field(&touch, "target")) {
                        held.insert(id);
                        is_held = true;
                    }
                }
                if is_held {
                    event.stop_immediate_propagation();
                }
            }
            "touchmove" | "touchend" | "touchcancel" => {
                let mut held = self.held_touches.borrow_mut();
                let changed = changed_touches(event);
                if !changed.iter().any(|(id, _)| held.contains(id)) {
                    return;
                }
                if kind != "touchmove" {
                    for (id, _) in changed {
                        held.remove(&id);
                    }
                    self.mark_release(
                        &state.view,
                        self.held_release
                            .get()
                            .and_then(|release| release.pointer_id),
                    );
                }
                let touches = field(event.as_ref(), "touches");
                if kind == "touchend"
                    || (kind == "touchmove" && field(&touches, "length").as_f64() == Some(1.0))
                {
                    consume(event);
                } else {
                    event.stop_immediate_propagation();
                }
            }
            "click" => {
                let mouse: &MouseEvent = event.unchecked_ref();
                if mouse.detail() != 0
                    && self.held_release.get().is_some_and(|release| {
                        now(&state.view) <= release.until
                            && matches_click(event, release.pointer_id)
                    })
                {
                    self.held_release.set(None);
                    consume(event);
                }
            }
            _ => {}
        }
    }

    fn mark_release(&self, view: &Window, pointer_id: Option<i32>) {
        self.held_release.set(Some(HeldRelease {
            pointer_id,
            until: now(view) + COMPATIBILITY_CLICK_MS,
        }));
    }
}

fn consume(event: &Event) {
    event.prevent_default();
    event.stop_immediate_propagation();
}

fn changed_touches(event: &Event) -> Vec<(i32, JsValue)> {
    let changed = field(event.as_ref(), "changedTouches");
    if changed.is_null_or_undefined() {
        return Vec::new();
    }
    Array::from(&changed)
        .iter()
        .filter_map(|touch| Some((field(&touch, "identifier").as_f64()? as i32, touch)))
        .collect()
}

fn now(view: &Window) -> f64 {
    let performance = field(view.as_ref(), "performance");
    field(&performance, "now")
        .dyn_into::<Function>()
        .ok()
        .and_then(|now| now.call0(&performance).ok())
        .and_then(|stamp| stamp.as_f64())
        .unwrap_or_else(Date::now)
}
