//! Astryx `utils/inputAge.ts` at 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Date, Function, Reflect};
use web_sys::{Document, Node, window};

use super::node_type::{is_document, is_node};

#[derive(Clone)]
pub(crate) struct EventClock(JsValue);

impl EventClock {
    pub(crate) fn now(&self) -> f64 {
        Reflect::get(&self.0, &"now".into())
            .ok()
            .and_then(|now| now.dyn_into::<Function>().ok())
            .and_then(|now| now.call0(&self.0).ok())
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0)
    }

    pub(crate) fn time_origin(&self) -> f64 {
        Reflect::get(&self.0, &"timeOrigin".into())
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0)
    }
}

pub(crate) fn clock_of(source: &JsValue) -> Option<EventClock> {
    let view = if is_document(source) {
        source
            .unchecked_ref::<Document>()
            .default_view()
            .map(JsValue::from)
    } else if is_node(source) {
        source
            .unchecked_ref::<Node>()
            .owner_document()?
            .default_view()
            .map(JsValue::from)
    } else {
        Reflect::get(source, &"view".into())
            .ok()
            .filter(|value| !value.is_null_or_undefined())
    }
    .or_else(|| window().map(JsValue::from))?;
    let clock = Reflect::get(&view, &"performance".into()).ok()?;
    (!clock.is_null_or_undefined()).then_some(EventClock(clock))
}

pub(crate) fn time_on(clock: Option<&EventClock>, stamp: f64) -> Option<f64> {
    if !stamp.is_finite() || stamp <= 0.0 {
        return None;
    }
    let wall = Date::now();
    Some(match clock {
        Some(clock) if (wall - stamp).abs() < (clock.now() - stamp).abs() => {
            clock.now() - (wall - stamp)
        }
        _ => stamp,
    })
}

pub(crate) fn ms_since_input(time: f64, source: &JsValue) -> f64 {
    let clock = clock_of(source);
    match (clock.as_ref(), time_on(clock.as_ref(), time)) {
        (Some(clock), Some(at)) => (clock.now() - at).max(0.0),
        _ => 0.0,
    }
}
