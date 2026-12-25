//! Astryx's 60 Hz sampling grid for CSS `linear()` easing.

use std::collections::TryReserveError;
use std::fmt::{self, Display, Formatter};

#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Number;

#[derive(Debug)]
pub(crate) enum LinearEasingError {
    UnrepresentableSampleCount,
    Allocation(TryReserveError),
}

impl Display for LinearEasingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnrepresentableSampleCount => {
                f.write_str("linear easing: sample count is not representable")
            }
            Self::Allocation(error) => {
                write!(f, "linear easing: unable to allocate stops: {error}")
            }
        }
    }
}

impl std::error::Error for LinearEasingError {}

pub(crate) fn sample_count(duration_ms: f64) -> f64 {
    let count = (duration_ms / 1000.0 * 60.0).ceil() + 1.0;
    if count < 2.0 { 2.0 } else { count }
}

pub(crate) fn linear_easing(
    duration_ms: f64,
    mut done: impl FnMut(f64) -> f64,
) -> Result<String, LinearEasingError> {
    let count = sample_count(duration_ms);
    if count.is_nan() {
        return Ok(String::from("linear()"));
    }
    if count >= usize::MAX as f64 || count > (1_u64 << 53) as f64 {
        return Err(LinearEasingError::UnrepresentableSampleCount);
    }
    let mut result = String::new();
    result
        .try_reserve((count as usize).saturating_mul(4))
        .map_err(LinearEasingError::Allocation)?;
    result.push_str("linear(");
    for i in 0..count as usize {
        if i > 0 {
            result.push_str(", ");
        }
        let value = done(i as f64 / (count - 1.0) * duration_ms) * 10000.0;
        let floor = value.floor();
        let rounded = if value - floor >= 0.5 {
            floor + 1.0
        } else {
            floor
        };
        result.push_str(&number_text(rounded / 10000.0));
    }
    result.push(')');
    Ok(result)
}

/// CSS text uses ECMAScript's decimal/scientific cutoffs and spells zero unsigned.
pub(super) fn number_text(value: f64) -> String {
    if value == 0.0 {
        return String::from("0");
    }
    if value.is_nan() {
        return String::from("NaN");
    }
    if value.is_infinite() {
        return String::from(if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        });
    }
    #[cfg(target_arch = "wasm32")]
    if let Ok(text) = Number::from(value).to_string_with_radix(10) {
        if let Some(text) = text.as_string() {
            return text;
        }
    }
    let abs = value.abs();
    if (1e-6..1e21).contains(&abs) {
        value.to_string()
    } else {
        let text = format!("{value:e}");
        if abs >= 1e21 {
            text.replace('e', "e+")
        } else {
            text
        }
    }
}
