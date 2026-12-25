use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Number, Object, Reflect};
use web_sys::{Element, Event, EventTarget, HtmlElement, MouseEvent, PointerEvent, Window};

use super::SnapPages;
use super::stops::{Stops, is_precise_delta};

const WHEEL_IDLE_MS: i32 = 140;
const POINTER_SLOP: f64 = 8.0;
const POINTER_STILL_MS: f64 = 75.0;
const FLICK_PROJECTION_MS: f64 = 120.0;
const SNAP_TYPE: &str = "scroll-snap-type";
const READY: &str = "data-snap-paging-ready";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type ScrollElement;

    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn scroll_left(this: &ScrollElement) -> f64;

    #[wasm_bindgen(method, structural, js_name = scrollTo)]
    fn scroll_to(this: &ScrollElement, options: &Object);

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &ScrollElement) -> Bounds;

    type Bounds;

    #[wasm_bindgen(method, getter, structural)]
    fn left(this: &Bounds) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn right(this: &Bounds) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn width(this: &Bounds) -> f64;

    // Stable web-sys mouse coordinates round to integers; gestures need the DOM values.
    #[wasm_bindgen(extends = PointerEvent, js_name = PointerEvent)]
    type PrecisePointerEvent;

    #[wasm_bindgen(method, getter, structural, js_name = clientX)]
    fn precise_x(this: &PrecisePointerEvent) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = clientY)]
    fn precise_y(this: &PrecisePointerEvent) -> f64;

    #[wasm_bindgen(extends = MouseEvent, js_name = WheelEvent)]
    type WheelEvent;

    #[wasm_bindgen(method, getter, structural, js_name = deltaX)]
    fn delta_x(this: &WheelEvent) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = deltaY)]
    fn delta_y(this: &WheelEvent) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = deltaMode)]
    fn delta_mode(this: &WheelEvent) -> u32;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type ListeningTarget;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen(
        this: &ListeningTarget,
        event: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

/// Component-owned native listeners for the hook-valued (not ordinary CSS) snap mode.
pub(crate) struct SnapPagingController {
    state: Rc<Paging>,
    listeners: Vec<Listener>,
}

impl SnapPagingController {
    pub(crate) fn attach(scroller: HtmlElement) -> Option<Self> {
        let view = scroller.owner_document()?.default_view()?;
        let state = Rc::new_cyclic(|weak: &Weak<Paging>| {
            let weak = weak.clone();
            let on_idle = Closure::<dyn Fn()>::own_aborting(move || {
                if let Some(state) = weak.upgrade() {
                    state.finish(Finish::Settle {
                        was_still: state.wheel_was_still.get(),
                        should_animate: true,
                    });
                }
            });
            Paging {
                scroller,
                view,
                pointer: Cell::new(None),
                gesture: RefCell::new(None),
                timer: Cell::new(None),
                wheel_was_still: Cell::new(false),
                on_idle,
            }
        });
        let mut controller = Self {
            state,
            listeners: Vec::new(),
        };
        for (name, handler) in [
            (
                "pointerdown",
                Paging::pointer_down as fn(&Paging, &PointerEvent),
            ),
            ("pointermove", Paging::pointer_move),
            ("pointerup", Paging::pointer_end),
            ("pointercancel", Paging::pointer_end),
            ("lostpointercapture", Paging::pointer_end),
        ] {
            controller.listen(name, false, move |state, event| {
                handler(state, event.unchecked_ref())
            })?;
        }
        controller.listen("wheel", true, |state, event| {
            state.wheel(event, event.unchecked_ref())
        })?;
        controller.state.scroller.set_attribute(READY, "").ok()?;
        Some(controller)
    }

    fn listen(
        &mut self,
        name: &'static str,
        has_capture: bool,
        handler: impl Fn(&Paging, &Event) + 'static,
    ) -> Option<()> {
        let weak = Rc::downgrade(&self.state);
        let callback = Closure::<dyn Fn(Event)>::own_aborting(move |event| {
            if let Some(state) = weak.upgrade() {
                handler(&state, &event);
            }
        });
        let target: &EventTarget = self.state.scroller.as_ref();
        let callback_ref = callback.as_js_value().unchecked_ref();
        if has_capture {
            let options = Object::new();
            Reflect::set(&options, &"capture".into(), &JsValue::TRUE).ok()?;
            Reflect::set(&options, &"passive".into(), &JsValue::FALSE).ok()?;
            target
                .unchecked_ref::<ListeningTarget>()
                .listen(name, callback_ref, &options)
                .ok()?;
        } else {
            target
                .add_event_listener_with_callback(name, callback_ref)
                .ok()?;
        }
        self.listeners.push(Listener {
            target: target.clone(),
            name,
            has_capture,
            callback,
        });
        Some(())
    }
}

impl Drop for SnapPagingController {
    fn drop(&mut self) {
        self.listeners.clear();
        if let Some(pointer) = self.state.pointer.take()
            && self.state.scroller.has_pointer_capture(pointer.id)
        {
            let _ = self.state.scroller.release_pointer_capture(pointer.id);
        }
        self.state.finish(Finish::Cancel {
            should_animate: false,
        });
        let _ = self.state.scroller.remove_attribute(READY);
    }
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    has_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            self.has_capture,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Pointer,
    Wheel,
}

#[derive(Clone, Copy)]
struct Pointer {
    id: i32,
    x: f64,
    y: f64,
}

struct Layout {
    origin: f64,
    sign: f64,
    stops: Stops,
}

struct Gesture {
    input: Input,
    layout: Layout,
    distance: f64,
    velocity: f64,
    moved_at: Option<f64>,
    snap: String,
    priority: String,
}

enum Finish {
    Cancel {
        should_animate: bool,
    },
    Settle {
        was_still: bool,
        should_animate: bool,
    },
}

struct Paging {
    scroller: HtmlElement,
    view: Window,
    pointer: Cell<Option<Pointer>>,
    gesture: RefCell<Option<Gesture>>,
    timer: Cell<Option<i32>>,
    wheel_was_still: Cell<bool>,
    on_idle: Closure<dyn Fn()>,
}

impl Paging {
    fn measure(&self) -> Option<Layout> {
        let end = f64::from(self.scroller.scroll_width() - self.scroller.client_width());
        if end <= 1.0 {
            return None;
        }
        let style = self.view.get_computed_style(&self.scroller).ok()??;
        let is_rtl = style.get_property_value("direction").ok().as_deref() == Some("rtl");
        let (sign, start, finish, border) = if is_rtl {
            (
                -1.0,
                "scroll-padding-right",
                "scroll-padding-left",
                self.scroller.offset_width()
                    - self.scroller.client_width()
                    - self.scroller.client_left(),
            )
        } else {
            (
                1.0,
                "scroll-padding-left",
                "scroll-padding-right",
                self.scroller.client_left(),
            )
        };
        let padding_start = style
            .get_property_value(start)
            .map_or(0.0, |value| parsed_px(&value));
        let padding_end = style
            .get_property_value(finish)
            .map_or(0.0, |value| parsed_px(&value));
        let scroll: &ScrollElement = self.scroller.unchecked_ref();
        let bounds = scroll.bounds();
        let ratio = bounds.width() / f64::from(self.scroller.offset_width());
        let scale = if ratio.is_nan() || ratio == 0.0 {
            1.0
        } else {
            ratio
        };
        let offset = sign * scroll.scroll_left();
        let origin = offset.clamp(0.0, end);
        let mut positions = Vec::new();
        for slide in std::iter::successors(
            self.scroller.first_element_child(),
            Element::next_element_sibling,
        ) {
            let item = slide.unchecked_ref::<ScrollElement>().bounds();
            let from_edge = if is_rtl {
                bounds.right() - item.right()
            } else {
                item.left() - bounds.left()
            };
            let position =
                (offset + from_edge / scale - f64::from(border) - padding_start).clamp(0.0, end);
            if positions
                .last()
                .is_none_or(|previous| position > previous + 0.5)
            {
                positions.push(position);
            }
        }
        if positions.len() < 2 {
            return None;
        }
        let width =
            (f64::from(self.scroller.client_width()) - padding_start - padding_end).max(1.0);
        let pages = if self.scroller.get_attribute("data-snap-paging").as_deref() == Some("item") {
            SnapPages::Item
        } else {
            SnapPages::View
        };
        Some(Layout {
            origin,
            sign,
            stops: Stops::around(&positions, origin, width, pages),
        })
    }

    fn owns(&self, event: &Event) -> bool {
        event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest(".astryx-carousel__scroller").ok().flatten())
            .is_some_and(|owner| owner.is_same_node(Some(&self.scroller)))
    }

    fn input(&self) -> Option<Input> {
        self.gesture.borrow().as_ref().map(|gesture| gesture.input)
    }

    fn begin(&self, input: Input) -> bool {
        let Some(layout) = self.measure() else {
            return false;
        };
        let style = self.scroller.style();
        let snap = style.get_property_value(SNAP_TYPE).unwrap_or_default();
        let priority = style.get_property_priority(SNAP_TYPE);
        if style.set_property(SNAP_TYPE, "none").is_err() {
            return false;
        }
        // Catch a previous smooth scroll at the actual measured position.
        self.scroll_to(layout.sign * layout.origin, "instant");
        *self.gesture.borrow_mut() = Some(Gesture {
            input,
            layout,
            distance: 0.0,
            velocity: 0.0,
            moved_at: None,
            snap,
            priority,
        });
        true
    }

    fn move_to(&self, gesture: &mut Gesture, distance: f64, time: f64) {
        let dt = gesture
            .moved_at
            .map_or(16.0, |last| (time - last).max(16.0));
        gesture.velocity = (distance - gesture.distance) / dt;
        gesture.moved_at = Some(time);
        gesture.distance = distance;
        let Layout {
            origin,
            sign,
            stops,
        } = gesture.layout;
        self.scroll_to(sign * stops.constrain(origin, distance), "instant");
    }

    fn finish(&self, finish: Finish) {
        self.clear_timer();
        let Some(gesture) = self.gesture.borrow_mut().take() else {
            return;
        };
        let style = self.scroller.style();
        if gesture.snap.is_empty() {
            let _ = style.remove_property(SNAP_TYPE);
        } else {
            let _ = style.set_property_with_priority(SNAP_TYPE, &gesture.snap, &gesture.priority);
        }
        let Layout {
            origin,
            sign,
            stops,
        } = gesture.layout;
        let (target, should_animate) = match finish {
            Finish::Cancel { should_animate } => (stops.anchor, should_animate),
            Finish::Settle {
                was_still,
                should_animate,
            } => {
                let projected = origin
                    + gesture.distance
                    + if was_still {
                        0.0
                    } else {
                        gesture.velocity * FLICK_PROJECTION_MS
                    };
                (stops.target(projected), should_animate)
            }
        };
        let is_reduced = self
            .view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|query| query.matches());
        self.scroll_to(
            sign * target,
            if should_animate && !is_reduced {
                "smooth"
            } else {
                "instant"
            },
        );
    }

    fn pointer_down(&self, event: &PointerEvent) {
        if !self.owns(event)
            || !event.is_primary()
            || !matches!(event.pointer_type().as_str(), "touch" | "pen")
        {
            return;
        }
        if self.input() == Some(Input::Wheel) {
            self.finish(Finish::Settle {
                was_still: false,
                should_animate: false,
            });
        }
        let position: &PrecisePointerEvent = event.unchecked_ref();
        self.pointer.set(Some(Pointer {
            id: event.pointer_id(),
            x: position.precise_x(),
            y: position.precise_y(),
        }));
    }

    fn pointer_move(&self, event: &PointerEvent) {
        let Some(pointer) = self
            .pointer
            .get()
            .filter(|pointer| pointer.id == event.pointer_id())
        else {
            return;
        };
        let position: &PrecisePointerEvent = event.unchecked_ref();
        let dx = position.precise_x() - pointer.x;
        if self.input() != Some(Input::Pointer) {
            let dy = position.precise_y() - pointer.y;
            if dx.abs().max(dy.abs()) < POINTER_SLOP {
                return;
            }
            if dx.abs() <= dy.abs() || !self.begin(Input::Pointer) {
                self.pointer.set(None);
                return;
            }
            if event.is_trusted() {
                let _ = self.scroller.set_pointer_capture(pointer.id);
            }
        }
        if let Some(gesture) = self.gesture.borrow_mut().as_mut() {
            let distance = -gesture.layout.sign * dx;
            self.move_to(gesture, distance, event.time_stamp());
        }
    }

    fn pointer_end(&self, event: &PointerEvent) {
        if self
            .pointer
            .get()
            .is_none_or(|pointer| pointer.id != event.pointer_id())
        {
            return;
        }
        let kind = event.type_();
        let is_active = self.input() == Some(Input::Pointer);
        let target: &EventTarget = self.scroller.as_ref();
        if kind == "lostpointercapture" && is_active && event.target().as_ref() != Some(target) {
            // Losing a child's implicit capture to the scroller is a handoff, not a cancel.
            return;
        }
        self.pointer.set(None);
        if is_active {
            let finish = if kind == "pointerup" {
                let was_still = self
                    .gesture
                    .borrow()
                    .as_ref()
                    .and_then(|gesture| gesture.moved_at)
                    .is_some_and(|last| event.time_stamp() - last > POINTER_STILL_MS);
                Finish::Settle {
                    was_still,
                    should_animate: true,
                }
            } else {
                Finish::Cancel {
                    should_animate: true,
                }
            };
            self.finish(finish);
        }
    }

    fn wheel(&self, event: &Event, wheel: &WheelEvent) {
        let input = self.input();
        if !self.owns(event)
            || event.default_prevented()
            || !event.cancelable()
            || input == Some(Input::Pointer)
        {
            return;
        }
        let Some(dx) = continuous_horizontal_delta(wheel) else {
            if input == Some(Input::Wheel) {
                self.finish(Finish::Settle {
                    was_still: false,
                    should_animate: false,
                });
            }
            return;
        };
        if input.is_none() && !self.begin(Input::Wheel) {
            return;
        }
        self.pointer.set(None);
        event.prevent_default();
        let was_still = {
            let mut active = self.gesture.borrow_mut();
            let Some(gesture) = active.as_mut() else {
                return;
            };
            let distance = gesture.distance + gesture.layout.sign * dx;
            self.move_to(gesture, distance, event.time_stamp());
            let Layout { origin, stops, .. } = gesture.layout;
            let edge = if distance < 0.0 {
                stops.before
            } else {
                stops.after
            };
            distance.abs() < (edge - origin).abs() / 10.0
        };
        self.clear_timer();
        self.wheel_was_still.set(was_still);
        match self
            .view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                self.on_idle.as_js_value().unchecked_ref(),
                WHEEL_IDLE_MS,
            ) {
            Ok(timer) => self.timer.set(Some(timer)),
            Err(_) => self.finish(Finish::Settle {
                was_still,
                should_animate: true,
            }),
        }
    }

    fn clear_timer(&self) {
        if let Some(timer) = self.timer.take() {
            self.view.clear_timeout_with_handle(timer);
        }
    }

    fn scroll_to(&self, left: f64, behavior: &str) {
        let options = Object::new();
        let _ = Reflect::set(&options, &"left".into(), &left.into());
        let _ = Reflect::set(&options, &"behavior".into(), &behavior.into());
        self.scroller
            .unchecked_ref::<ScrollElement>()
            .scroll_to(&options);
    }
}

fn parsed_px(value: &str) -> f64 {
    let number = Number::parse_float(value);
    if number.is_finite() { number } else { 0.0 }
}

// Device kind is not exposed by WheelEvent; ambiguous input keeps native scrolling.
fn continuous_horizontal_delta(wheel: &WheelEvent) -> Option<f64> {
    if wheel.delta_mode() != 0 || wheel.shift_key() || wheel.ctrl_key() {
        return None;
    }
    let dx = wheel.delta_x();
    let dy = wheel.delta_y();
    let legacy = |name: &str| Reflect::get(wheel.as_ref(), &name.into()).ok()?.as_f64();
    (is_precise_delta(dx, legacy("wheelDeltaX"))
        && is_precise_delta(dy, legacy("wheelDeltaY"))
        && dx.abs() > dy.abs())
    .then_some(dx)
}
