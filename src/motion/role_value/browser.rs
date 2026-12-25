//! Structural value boundary for role tables, including cross-realm objects.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Object, Reflect};

use super::super::spring::SpringDescription;
use super::{RoleKind, RoleValue, RoleValueError, format_motion_role_value, short};

pub(crate) fn get(value: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(value, &JsValue::from_str(key))
}

pub(crate) fn record(
    entries: impl IntoIterator<Item = (&'static str, JsValue)>,
) -> Result<Object, JsValue> {
    let entries = entries
        .into_iter()
        .map(|(key, value)| Array::of2(&JsValue::from_str(key), &value))
        .collect::<Array>();
    Object::from_entries(entries.as_ref())
}

pub(crate) fn object(value: &JsValue) -> Option<&Object> {
    value.is_object().then(|| value.unchecked_ref())
}

pub(crate) fn is_spring(value: &JsValue) -> bool {
    if object(value).is_none() || Array::is_array(value) {
        return false;
    }
    let has = |key: &str| Reflect::has(value, &JsValue::from_str(key)).unwrap_or(false);
    (has("response") && has("dampingRatio"))
        || (has("duration") && has("bounce"))
        || (has("stiffness") && has("damping"))
}

pub(crate) fn is_curve(value: &JsValue) -> bool {
    if !Array::is_array(value) {
        return false;
    }
    let array: &Array = value.unchecked_ref();
    array.length() == 4
        && (0..4).all(|index| {
            let key = JsValue::from_f64(f64::from(index));
            !Reflect::has(value, &key).unwrap_or(false) || array.get(index).as_f64().is_some()
        })
}

pub(crate) fn curve_points(value: &JsValue) -> Option<[f64; 4]> {
    if !is_curve(value) {
        return None;
    }
    let array: &Array = value.unchecked_ref();
    Some([0, 1, 2, 3].map(|index| array.get(index).as_f64().unwrap_or(f64::NAN)))
}

pub(crate) fn spring_description(value: &JsValue) -> Option<SpringDescription> {
    if !is_spring(value) {
        return None;
    }
    let has = |key: &str| Reflect::has(value, &JsValue::from_str(key)).unwrap_or(false);
    let number = |key| {
        get(value, key)
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(f64::NAN)
    };
    // toSpring's precedence is structural, not the order the shape guard checks.
    Some(if has("stiffness") {
        let mass = get(value, "mass").ok()?;
        SpringDescription::Physics {
            mass: (!mass.is_undefined()).then(|| mass.as_f64().unwrap_or(f64::NAN)),
            stiffness: number("stiffness"),
            damping: number("damping"),
            allow_overdamping: get(value, "allowOverdamping").is_ok_and(|value| value.is_truthy()),
        }
    } else if has("bounce") {
        SpringDescription::DurationBounce {
            duration: number("duration"),
            bounce: number("bounce"),
        }
    } else {
        SpringDescription::Response {
            response: number("response"),
            damping_ratio: number("dampingRatio"),
        }
    })
}

pub(crate) fn spring_object(description: SpringDescription) -> Result<Object, JsValue> {
    match description {
        SpringDescription::Response {
            response,
            damping_ratio,
        } => record([
            ("response", response.into()),
            ("dampingRatio", damping_ratio.into()),
        ]),
        SpringDescription::DurationBounce { duration, bounce } => {
            record([("duration", duration.into()), ("bounce", bounce.into())])
        }
        SpringDescription::Physics {
            mass,
            stiffness,
            damping,
            allow_overdamping,
        } => record(
            mass.into_iter()
                .map(|mass| ("mass", mass.into()))
                .chain([("stiffness", stiffness.into()), ("damping", damping.into())])
                .chain(allow_overdamping.then_some(("allowOverdamping", JsValue::TRUE))),
        ),
    }
}

pub(crate) fn curve_array(points: [f64; 4]) -> Array {
    let [a, b, c, d] = points.map(JsValue::from_f64);
    Array::of4(&a, &b, &c, &d)
}

pub(crate) fn format_role_value(kind: RoleKind, value: &JsValue) -> Result<String, RoleValueError> {
    let value = match kind {
        RoleKind::Spring => {
            RoleValue::Spring(spring_description(value).ok_or(RoleValueError::SpringShape)?)
        }
        RoleKind::Duration => RoleValue::Duration(value.as_f64().ok_or(RoleValueError::Duration)?),
        RoleKind::Curve => return format_curve(value),
    };
    format_motion_role_value(value)
}

fn format_curve(value: &JsValue) -> Result<String, RoleValueError> {
    if !is_curve(value) {
        return Err(RoleValueError::CurveShape);
    }
    let array: &Array = value.unchecked_ref();
    let mut points = [None; 4];
    for (index, point) in points.iter_mut().enumerate() {
        if Reflect::has(value, &JsValue::from_f64(index as f64)).unwrap_or(false) {
            let number = array
                .get(index as u32)
                .as_f64()
                .ok_or(RoleValueError::CurveShape)?;
            if !number.is_finite() {
                return Err(RoleValueError::CurveShape);
            }
            *point = Some(number);
        }
    }
    if [points[0], points[2]]
        .into_iter()
        .flatten()
        .any(|value| !(0.0..=1.0).contains(&value))
    {
        return Err(RoleValueError::CurveBounds);
    }
    // JS array `every` and `map` skip holes; `join` retains their separators.
    Ok(format!(
        "cubic-bezier({})",
        points
            .map(|point| point.map(short).unwrap_or_default())
            .join(", ")
    ))
}
