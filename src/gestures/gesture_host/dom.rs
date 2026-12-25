use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Reflect};
use web_sys::{Event, Node};

use crate::utils::input_age::EventClock;
use crate::utils::node_type::is_node;

use super::super::types::{PointerKind, TouchInput, TouchSample};

pub(super) fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn number(value: &JsValue, name: &str) -> f64 {
    property(value, name).as_f64().unwrap_or(f64::NAN)
}

pub(super) fn invoke(value: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let function = Reflect::get(value, &name.into())?.dyn_into::<Function>()?;
    let array = Array::new();
    for arg in args {
        array.push(arg);
    }
    function.apply(value, &array)
}

pub(super) fn event_time(event: &Event, clock: Option<&EventClock>) -> f64 {
    let time = event.time_stamp();
    if time > 1e12 && clock.is_some_and(|clock| clock.time_origin() > 0.0) {
        time - clock.map_or(0.0, EventClock::time_origin)
    } else {
        time
    }
}

pub(super) fn landed_on(event: &Event, target: Option<Node>) -> Option<Node> {
    let native = event
        .target()
        .filter(|target| is_node(target.as_ref()))
        .map(JsCast::unchecked_into::<Node>);
    if target.is_some() && target != native {
        return target;
    }
    let first = event.composed_path().get(0);
    if is_node(&first) {
        Some(first.unchecked_into())
    } else {
        native
    }
}

#[derive(Clone)]
pub(super) struct TouchSnapshot {
    pub(super) identifier: i32,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) target: Option<Node>,
    pub(super) is_stylus: bool,
}

pub(super) fn touches(event: &Event, name: &str) -> Vec<TouchSnapshot> {
    let list = property(event, name);
    if list.is_null_or_undefined() {
        return Vec::new();
    }
    Array::from(&list)
        .iter()
        .filter_map(|touch| {
            let identifier = number(&touch, "identifier");
            let x = number(&touch, "clientX");
            let y = number(&touch, "clientY");
            if !identifier.is_finite() || !x.is_finite() || !y.is_finite() {
                return None;
            }
            let target = property(&touch, "target");
            Some(TouchSnapshot {
                identifier: identifier as i32,
                x,
                y,
                target: landed_on(event, is_node(&target).then(|| target.unchecked_into())),
                is_stylus: property(&touch, "touchType").as_string().as_deref() == Some("stylus"),
            })
        })
        .collect()
}

pub(super) fn pointer_kind(event: &Event) -> Option<PointerKind> {
    match property(event, "pointerType").as_string()?.as_str() {
        "touch" => Some(PointerKind::Touch),
        "pen" => Some(PointerKind::Pen),
        "mouse" => Some(PointerKind::Mouse),
        _ => None,
    }
}

pub(super) fn input(
    event: &Event,
    id: i32,
    clock: Option<&EventClock>,
    has_history: bool,
) -> TouchInput {
    let time = event_time(event, clock);
    let history = if has_history && property(event, "getCoalescedEvents").is_function() {
        invoke(event, "getCoalescedEvents", &[])
            .ok()
            .map(|events| {
                let events = Array::from(&events);
                events
                    .iter()
                    .take(events.length().saturating_sub(1) as usize)
                    .filter_map(|sample| {
                        if !sample.is_object() {
                            return None;
                        }
                        let sample = sample.unchecked_into::<Event>();
                        Some(TouchSample {
                            x: number(&sample, "clientX"),
                            y: number(&sample, "clientY"),
                            time: event_time(&sample, clock),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    TouchInput {
        id,
        x: number(event, "clientX"),
        y: number(event, "clientY"),
        time,
        history,
    }
}

pub(super) fn touch_input(touch: &TouchSnapshot, id: i32, time: f64) -> TouchInput {
    TouchInput {
        id,
        x: touch.x,
        y: touch.y,
        time,
        history: Vec::new(),
    }
}

pub(super) fn same_place(a: &TouchSnapshot, b: &TouchSnapshot) -> bool {
    a.target == b.target && (a.x - b.x).abs() <= 1.0 && (a.y - b.y).abs() <= 1.0
}
