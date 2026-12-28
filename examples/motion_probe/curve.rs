//! Native fixture boundary: preserve a supplied curve object's identity.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Object, RangeError, Reflect, WeakMap};

use crate::motion::animator::{PlayCurve, SharedCurve};

type WeakCurve = Weak<dyn Fn(f64) -> (f64, f64)>;

struct CurveSources {
    ids: WeakMap<Object, JsValue>,
    samples: BTreeMap<u32, WeakCurve>,
    next_id: u32,
}

impl Default for CurveSources {
    fn default() -> Self {
        Self {
            ids: WeakMap::new_typed(),
            samples: BTreeMap::new(),
            next_id: 0,
        }
    }
}

thread_local! {
    static SOURCES: RefCell<CurveSources> = RefCell::new(CurveSources::default());
}

fn field(curve: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(curve, &JsValue::from_str(key))
}

/// Decode only the boundary. Sampling and baking remain in the production owner.
pub(crate) fn play_curve(curve: JsValue) -> Result<PlayCurve, JsValue> {
    let duration = field(&curve, "duration")?.as_f64().unwrap_or(f64::NAN);
    if !duration.is_finite() || duration < 0.0 {
        return Err(RangeError::new("animator: a curve needs a finite duration ≥ 0").into());
    }
    field(&curve, "at")?.dyn_into::<Function>()?;
    field(&curve, "velocity")?.dyn_into::<Function>()?;
    let is_transition = field(&curve, "isTransition")?.as_bool() == Some(true);
    let sample = SOURCES.with(|sources| -> Result<SharedCurve, JsValue> {
        let mut sources = sources.borrow_mut();
        sources
            .samples
            .retain(|_, sample| sample.strong_count() > 0);
        let object = curve.unchecked_ref::<Object>();
        let id = sources
            .ids
            .get_checked(object)
            .and_then(|id| id.as_f64())
            .map(|id| id as u32);
        if let Some(sample) = id
            .and_then(|id| sources.samples.get(&id))
            .and_then(Weak::upgrade)
        {
            return Ok(sample);
        }
        let id = sources.next_id.checked_add(1).ok_or_else(|| {
            JsValue::from_str("The fixture exhausted its native curve identity range")
        })?;
        sources.next_id = id;
        let source = curve.clone();
        let sample: SharedCurve = Rc::new(move |time| {
            // The original closures read the object's current functions too.
            let read = |key| {
                field(&source, key)
                    .ok()
                    .and_then(|value| value.dyn_into::<Function>().ok())
                    .and_then(|function| function.call1(&source, &JsValue::from_f64(time)).ok())
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN)
            };
            (read("at"), read("velocity"))
        });
        sources.ids.set(object, &JsValue::from_f64(f64::from(id)));
        sources.samples.insert(id, Rc::downgrade(&sample));
        Ok(sample)
    })?;
    let mut play = PlayCurve::new(duration, sample)
        .map_err(|_| JsValue::from_str("The fixture could not construct its validated curve"))?;
    play.is_transition = is_transition;
    Ok(play)
}
