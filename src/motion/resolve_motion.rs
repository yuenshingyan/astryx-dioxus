//! DEC-15: a role observes only theme tempo, never its individual CSS variable.

use std::fmt::{self, Display, Formatter};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Map, Reflect, WeakMap};

use super::linear_easing::{LinearEasingError, linear_easing, sample_count};
use super::role_value::RoleValueError;
use super::role_value::browser::{get, is_spring, object, record, spring_description};
use super::roles::{RoleRegistry, with_roles};
use super::spring::{SETTLING_EPSILON, Spring, SpringCurve, settling_duration, to_spring};

thread_local! {
    static SPRINGS_AT_TEMPO: WeakMap = WeakMap::new();
}

fn has(value: &JsValue, key: &str) -> Result<bool, JsValue> {
    Reflect::has(value, &JsValue::from_str(key))
}

fn spring_at_tempo(spring: &JsValue, tempo: f64) -> Result<JsValue, JsValue> {
    let Some(leaf) = object(spring) else {
        return Ok(spring.clone());
    };
    SPRINGS_AT_TEMPO.with(|cache| {
        let stored = cache.get(leaf);
        let by_tempo = if stored.is_undefined() {
            let map = Map::new();
            cache.set(leaf, map.as_ref());
            map
        } else {
            stored.unchecked_into()
        };
        let key = JsValue::from_f64(tempo);
        let previous = by_tempo.get(&key);
        if !previous.is_undefined() {
            return Ok(previous);
        }
        let number = |key| get(spring, key).and_then(f64::try_from);
        let scaled = if has(spring, "response")? {
            record([
                ("response", (number("response")? * tempo).into()),
                ("dampingRatio", get(spring, "dampingRatio")?),
            ])?
        } else if has(spring, "duration")? {
            record([
                ("duration", (number("duration")? * tempo).into()),
                ("bounce", get(spring, "bounce")?),
            ])?
        } else {
            let mass = get(spring, "mass")?;
            let scaled = Spring {
                mass: mass.as_f64().unwrap_or(1.0),
                stiffness: number("stiffness")?,
                damping: number("damping")?,
            }
            .at_tempo(tempo);
            record(
                (!mass.is_null() && !mass.is_undefined())
                    .then_some(("mass", mass))
                    .into_iter()
                    .chain([
                        ("stiffness", scaled.stiffness.into()),
                        ("damping", scaled.damping.into()),
                    ]),
            )?
        };
        by_tempo.set(&key, scaled.as_ref());
        Ok(scaled.into())
    })
}

/// `tempo` is lazy: non-roles, curves and fixed roles never read computed style.
pub(crate) fn resolve_motion(
    leaf_or_group: &JsValue,
    key: Option<&str>,
    tempo: impl FnOnce() -> f64,
) -> Result<JsValue, JsValue> {
    with_roles(|registry| resolve_motion_in(registry, leaf_or_group, key, tempo))
}

pub(crate) fn resolve_motion_in(
    registry: &RoleRegistry,
    leaf_or_group: &JsValue,
    key: Option<&str>,
    tempo: impl FnOnce() -> f64,
) -> Result<JsValue, JsValue> {
    let (value, role) = if let Some(key) = key {
        (
            get(leaf_or_group, key)?,
            registry.motion_role_in(leaf_or_group, key),
        )
    } else {
        (
            leaf_or_group.clone(),
            registry.motion_role_of(leaf_or_group),
        )
    };
    let Some(role) = role else { return Ok(value) };
    if get(&role, "kind")?.as_string().as_deref() == Some("curve")
        || matches!(
            get(&role, "id")?.as_string().as_deref(),
            Some(
                "springs.fingerTracking"
                    | "switchControl.tracking"
                    | "progress.reducedMotionPulseMs"
            )
        )
    {
        return Ok(value);
    }
    let tempo = tempo();
    if tempo == 1.0 {
        return Ok(value);
    }
    if let Some(ms) = value.as_f64() {
        return Ok((ms * tempo).into());
    }
    if is_spring(&value) {
        return spring_at_tempo(&value, tempo);
    }
    Ok(value)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpringMove {
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) velocity: f64,
    pub(crate) epsilon: f64,
}

impl SpringMove {
    fn solve(self, spring: Spring) -> SpringCurve {
        spring.solve(self.from, self.to, self.velocity)
    }
}

#[derive(Debug)]
pub(crate) enum ResolveError {
    Boundary(JsValue),
    Value(RoleValueError),
    Easing(LinearEasingError),
}

impl Display for ResolveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Boundary(value) => write!(f, "motion role resolution failed: {value:?}"),
            Self::Value(error) => Display::fmt(error, f),
            Self::Easing(error) => Display::fmt(error, f),
        }
    }
}

impl std::error::Error for ResolveError {}

pub(crate) fn resolve_spring(
    spring: &JsValue,
    tempo: impl FnOnce() -> f64,
) -> Result<Spring, ResolveError> {
    let resolved = resolve_motion(spring, None, tempo).map_err(ResolveError::Boundary)?;
    let description =
        spring_description(&resolved).ok_or(ResolveError::Value(RoleValueError::SpringShape))?;
    to_spring(description).map_err(|error| ResolveError::Value(RoleValueError::Spring(error)))
}

pub(crate) fn resolve_settle_ms(
    spring: &JsValue,
    motion: Option<SpringMove>,
    tempo: impl FnOnce() -> f64,
) -> Result<f64, ResolveError> {
    let spring = resolve_spring(spring, tempo)?;
    Ok(1000.0
        * motion.map_or_else(
            || settling_duration(spring, 0.0, SETTLING_EPSILON),
            |motion| motion.solve(spring).settle_time(motion.epsilon),
        ))
}

#[derive(Debug, PartialEq)]
pub(crate) struct MoveTiming {
    pub(crate) duration_ms: f64,
    pub(crate) easing: String,
}

pub(crate) fn resolve_move_timing(
    spring: &JsValue,
    motion: SpringMove,
    done_at: Option<f64>,
    tempo: impl FnOnce() -> f64,
) -> Result<MoveTiming, ResolveError> {
    let curve = motion.solve(resolve_spring(spring, tempo)?);
    let duration_ms = curve.settle_time(motion.epsilon) * 1000.0;
    let span = done_at.unwrap_or(motion.to) - motion.from;
    let timing = |easing| MoveTiming {
        duration_ms,
        easing,
    };
    if span == 0.0 || duration_ms == 0.0 {
        return linear_easing(duration_ms, |_| 1.0)
            .map(timing)
            .map_err(ResolveError::Easing);
    }
    // There is no finite CSS easing for a curve with an unbounded sample count.
    let count = sample_count(duration_ms);
    if count >= usize::MAX as f64 || count > (1_u64 << 53) as f64 {
        return Err(ResolveError::Easing(
            LinearEasingError::UnrepresentableSampleCount,
        ));
    }
    let progress = |t| (curve.value(t / 1000.0) - motion.from) / span;
    let mut reached_at = f64::INFINITY;
    let mut t = 0.0;
    while t <= duration_ms {
        if progress(t) >= 1.0 {
            reached_at = t;
            break;
        }
        t += 1.0;
    }
    linear_easing(
        duration_ms,
        |t| if t >= reached_at { 1.0 } else { progress(t) },
    )
    .map(timing)
    .map_err(ResolveError::Easing)
}
