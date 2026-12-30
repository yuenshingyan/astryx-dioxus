use std::cell::OnceCell;
use std::fmt::Display;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::HtmlElement;
use web_sys::js_sys::{Array, Error, Function, Object, RangeError, TypeError};

use crate::motion::presentation::Paint;
use crate::motion::resolve_motion::SpringMove;
use crate::motion::role_value::browser::{
    curve_array, format_role_value, get, record, spring_object,
};
use crate::motion::role_value::{RoleKind, RoleValue, RoleValueError};
use crate::motion::roles::RegisterOptions;
use crate::motion::spring::SETTLING_EPSILON;
use crate::motion::uikit::{scroll, springs, timing};
use crate::motion::{linear_easing, resolve_motion, role_value, roles, theme_tempo};

fn error(error: impl Display) -> JsValue {
    Error::new(&error.to_string()).into()
}

#[wasm_bindgen]
pub fn is_spring(value: &JsValue) -> bool {
    role_value::browser::is_spring(value)
}
#[wasm_bindgen]
pub fn is_curve(value: &JsValue) -> bool {
    role_value::browser::is_curve(value)
}
#[wasm_bindgen]
pub fn is_motion_role_id(id: &str) -> bool {
    role_value::is_motion_role_id(id)
}
#[wasm_bindgen]
pub fn motion_role_variable(id: &str) -> Result<String, JsValue> {
    role_value::motion_role_variable(id).map_err(error)
}
#[wasm_bindgen]
pub fn short(value: f64) -> String {
    role_value::short(value)
}

fn kind(name: &str) -> Result<RoleKind, JsValue> {
    match name {
        "spring" => Ok(RoleKind::Spring),
        "duration" => Ok(RoleKind::Duration),
        "curve" => Ok(RoleKind::Curve),
        _ => Err(TypeError::new("unknown motion role kind").into()),
    }
}

#[wasm_bindgen]
pub fn format_motion_role_value(name: &str, value: &JsValue) -> Result<String, JsValue> {
    format_role_value(kind(name)?, value).map_err(|error| match error {
        RoleValueError::CurveBounds
        | RoleValueError::Spring(_)
        | RoleValueError::SpringNeverSettles => RangeError::new(&error.to_string()).into(),
        _ => TypeError::new(&error.to_string()).into(),
    })
}

#[wasm_bindgen]
pub fn parse_motion_role_value(name: &str, text: &str) -> Result<JsValue, JsValue> {
    match roles::parse_motion_role_value(kind(name)?, text) {
        Some(RoleValue::Spring(spring)) => Ok(spring_object(spring)?.into()),
        Some(RoleValue::Curve(points)) => Ok(curve_array(points).into()),
        Some(RoleValue::Duration(ms)) => Ok(ms.into()),
        None => Ok(JsValue::NULL),
    }
}

#[wasm_bindgen]
pub fn parse_css_easing(text: &str) -> JsValue {
    roles::parse_css_easing(text)
        .map(curve_array)
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL)
}

#[wasm_bindgen]
pub fn register_motion_table(
    id: &str,
    table: &Object,
    roles: Vec<String>,
    exclude: Vec<String>,
    renames: &Array,
) -> Result<(), JsValue> {
    let roles: Vec<_> = roles.iter().map(String::as_str).collect();
    let exclude: Vec<_> = exclude.iter().map(String::as_str).collect();
    let renames: Vec<_> = renames
        .iter()
        .filter_map(|pair| {
            let pair = pair.dyn_into::<Array>().ok()?;
            Some((pair.get(0).as_string()?, pair.get(1).as_string()?))
        })
        .collect();
    let rename: Vec<_> = renames
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect();
    roles::with_roles(|registry| {
        registry.register_motion_table(
            id,
            table,
            &RegisterOptions {
                roles: &roles,
                exclude: &exclude,
                rename: &rename,
            },
        )
    })
    .map_err(error)
}

#[wasm_bindgen]
pub fn register_spring_role(id: &str, spring: &Object) -> Result<Object, JsValue> {
    roles::with_roles(|registry| registry.register_spring_role(id, spring)).map_err(error)
}

#[wasm_bindgen]
pub fn motion_role(id: &str) -> JsValue {
    roles::with_roles(|registry| registry.motion_role(id)).unwrap_or(JsValue::UNDEFINED)
}

#[wasm_bindgen]
pub fn motion_role_of(value: &JsValue) -> JsValue {
    roles::with_roles(|registry| registry.motion_role_of(value)).unwrap_or(JsValue::UNDEFINED)
}

#[wasm_bindgen]
pub fn motion_role_in(group: &JsValue, key: &str) -> JsValue {
    roles::with_roles(|registry| registry.motion_role_in(group, key)).unwrap_or(JsValue::UNDEFINED)
}

#[wasm_bindgen]
pub fn list_motion_roles() -> Array {
    roles::with_roles(|registry| registry.list_motion_roles())
        .into_iter()
        .collect()
}

#[wasm_bindgen]
pub fn spring_table() -> Result<Object, JsValue> {
    springs::springs().map_err(error)
}
#[wasm_bindgen]
pub fn register_springs_table() -> Result<(), JsValue> {
    springs::register_springs_table().map_err(error)
}
#[wasm_bindgen]
pub fn scroll_table() -> Result<Object, JsValue> {
    scroll::scroll().map_err(error)
}
#[wasm_bindgen]
pub fn delays_content_touches_ms() -> u32 {
    scroll::DELAYS_CONTENT_TOUCHES_MS
}
#[wasm_bindgen]
pub fn register_scroll_table() -> Result<(), JsValue> {
    scroll::register_scroll_table().map_err(error)
}
#[wasm_bindgen]
pub fn timing_table() -> Result<Object, JsValue> {
    timing::timing().map_err(error)
}
thread_local! {
    static LEGACY_TIMING_SHAPE: OnceCell<Object> = const { OnceCell::new() };
}

#[wasm_bindgen]
pub fn legacy_timing_table() -> Result<Object, JsValue> {
    // This frozen, reduced shape belongs only to the historical probe contract;
    // the upstream runtime exports the full timing table instead.
    LEGACY_TIMING_SHAPE.with(|cell| {
        if let Some(table) = cell.get() {
            return Ok(table.clone());
        }
        let timing = timing::timing().map_err(error)?;
        let curves = get(timing.as_ref(), "curves")?;
        let move_curve = get(&curves, "move")?;
        let curves = Object::freeze(&record([("move", move_curve)])?);
        let table = Object::freeze(&record([("curves", curves.into())])?);
        let _ = cell.set(table.clone());
        Ok(table)
    })
}
#[wasm_bindgen]
pub fn press_table() -> Result<Object, JsValue> {
    timing::press().map_err(error)
}
#[wasm_bindgen]
pub fn fade_table() -> Result<Object, JsValue> {
    timing::reduced_motion_cross_fade().map_err(error)
}
#[wasm_bindgen]
pub fn register_timing_table() -> Result<(), JsValue> {
    timing::register_timing_table(None).map_err(error)
}
#[wasm_bindgen]
pub fn register_fade_table() -> Result<(), JsValue> {
    timing::register_reduced_motion_cross_fade().map_err(error)
}

// The fixture supplies structural host objects, so cast without a same-realm
// constructor check and execute the ordinary web-sys document/style calls.
#[wasm_bindgen]
pub fn theme_tempo(element: &JsValue) -> f64 {
    let style = element
        .is_object()
        .then(|| element.unchecked_ref::<HtmlElement>())
        .and_then(|element| Paint::new(element.clone(), None, Default::default()).computed());
    theme_tempo::theme_tempo(style.as_ref())
}

#[wasm_bindgen]
pub fn resolve_motion(
    element: &JsValue,
    leaf: &JsValue,
    key: Option<String>,
) -> Result<JsValue, JsValue> {
    resolve_motion::resolve_motion(leaf, key.as_deref(), || theme_tempo(element))
}

fn spring_move(motion: &JsValue) -> Result<SpringMove, JsValue> {
    let number = |key: &str| get(motion, key).map(|value| value.as_f64());
    Ok(SpringMove {
        from: number("from")?.unwrap_or(f64::NAN),
        to: number("to")?.unwrap_or(f64::NAN),
        velocity: number("velocity")?.unwrap_or(0.0),
        epsilon: number("epsilon")?.unwrap_or(SETTLING_EPSILON),
    })
}

#[wasm_bindgen]
pub fn resolve_settle_ms(
    element: &JsValue,
    spring: &JsValue,
    motion: &JsValue,
) -> Result<f64, JsValue> {
    let motion = (!motion.is_undefined())
        .then(|| spring_move(motion))
        .transpose()?;
    let spring = resolve_motion::resolve_spring(spring, || theme_tempo(element)).map_err(error)?;
    let (curve, epsilon) = motion.map_or_else(
        || (spring.solve(0.0, 1.0, 0.0), SETTLING_EPSILON),
        |motion| {
            (
                spring.solve(motion.from, motion.to, motion.velocity),
                motion.epsilon,
            )
        },
    );
    Ok(resolve_motion::resolve_settle_ms(curve, epsilon))
}

#[wasm_bindgen]
pub fn resolve_move_timing(
    element: &JsValue,
    spring: &JsValue,
    motion: &JsValue,
    done_at: Option<f64>,
) -> Result<Object, JsValue> {
    let timing = resolve_motion::resolve_move_timing(spring, spring_move(motion)?, done_at, || {
        theme_tempo(element)
    })
    .map_err(error)?;
    record([
        ("durationMs", timing.duration_ms.into()),
        ("easing", timing.easing.into()),
    ])
}

#[wasm_bindgen]
pub fn sample_count(duration: f64) -> f64 {
    linear_easing::sample_count(duration)
}

#[wasm_bindgen]
pub fn linear_easing(duration: f64, done: &Function) -> Result<String, JsValue> {
    let mut callback_error = None;
    let easing = linear_easing::linear_easing(duration, |time| {
        match done.call1(&JsValue::UNDEFINED, &time.into()) {
            Ok(value) => value.as_f64().unwrap_or(f64::NAN),
            Err(error) => {
                callback_error = Some(error);
                f64::NAN
            }
        }
    });
    if let Some(error) = callback_error {
        return Err(error);
    }
    easing.map_err(error)
}
