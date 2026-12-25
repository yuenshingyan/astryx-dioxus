//! The value half of the motion registry: IDs, structural kinds and CSS formatting.

use std::fmt::{self, Display, Formatter};

#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Number;

use super::linear_easing::number_text;
use super::spring::{SpringDescription, SpringError, duration_bounce_of, to_spring};

#[cfg(target_arch = "wasm32")]
#[path = "role_value/browser.rs"]
pub(crate) mod browser;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoleKind {
    Spring,
    Duration,
    Curve,
}

impl RoleKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Spring => "spring",
            Self::Duration => "duration",
            Self::Curve => "curve",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RoleValue {
    Spring(SpringDescription),
    Duration(f64),
    Curve([f64; 4]),
}

#[derive(Debug)]
pub(crate) enum RoleValueError {
    InvalidId(String),
    SpringShape,
    Spring(SpringError),
    SpringNeverSettles,
    Duration,
    CurveShape,
    CurveBounds,
}

impl Display for RoleValueError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "motion role \"{id}\" must be a dotted table path such as \"springs.sheetPresent\""),
            Self::SpringShape => f.write_str("a spring is {response, dampingRatio}, {duration, bounce} or {mass?, stiffness, damping}"),
            Self::Spring(error) => Display::fmt(error, f),
            Self::SpringNeverSettles => f.write_str("a spring must settle: its bounce must be below 1 (a damping ratio above 0)"),
            Self::Duration => f.write_str("a duration is a finite number of milliseconds ≥ 0"),
            Self::CurveShape => f.write_str("a curve is four finite numbers [x1, y1, x2, y2]"),
            Self::CurveBounds => f.write_str("a curve's x1 and x2 must lie in [0, 1]"),
        }
    }
}

impl std::error::Error for RoleValueError {}

pub(super) fn is_word(word: &str) -> bool {
    let mut bytes = word.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_alphanumeric())
}

pub(crate) fn is_motion_role_id(id: &str) -> bool {
    id.contains('.') && id.split('.').all(is_word)
}

pub(crate) fn motion_role_variable(id: &str) -> Result<String, RoleValueError> {
    if !is_motion_role_id(id) {
        return Err(RoleValueError::InvalidId(id.to_owned()));
    }
    let mut variable = String::from("--motion-");
    for byte in id.bytes() {
        match byte {
            b'.' => variable.push('-'),
            b'A'..=b'Z' => {
                variable.push('-');
                variable.push(byte.to_ascii_lowercase().into());
            }
            _ => variable.push(byte.into()),
        }
    }
    Ok(variable)
}

pub(crate) fn short(value: f64) -> String {
    if !value.is_finite() || value == 0.0 {
        return number_text(value);
    }
    #[cfg(target_arch = "wasm32")]
    if let Ok(rounded) = Number::from(value).to_precision(6) {
        if let Some(rounded) = rounded
            .as_string()
            .and_then(|text| text.parse::<f64>().ok())
        {
            return number_text(rounded);
        }
    }
    // Converting the precision-rounded value back to a number discards trailing zeroes.
    let rounded = format!("{value:.5e}").parse::<f64>().unwrap_or(value);
    number_text(rounded)
}

pub(crate) fn format_motion_role_value(value: RoleValue) -> Result<String, RoleValueError> {
    match value {
        RoleValue::Spring(spring) => {
            let (duration, bounce) =
                duration_bounce_of(to_spring(spring).map_err(RoleValueError::Spring)?);
            if bounce.is_nan() || bounce >= 1.0 {
                return Err(RoleValueError::SpringNeverSettles);
            }
            Ok(format!("{}s {}", short(duration), short(bounce)))
        }
        RoleValue::Duration(ms) => {
            if !ms.is_finite() || ms < 0.0 {
                return Err(RoleValueError::Duration);
            }
            Ok(format!("{}ms", short(ms)))
        }
        RoleValue::Curve(points) => {
            if !points.iter().all(|point| point.is_finite()) {
                return Err(RoleValueError::CurveShape);
            }
            if !has_unit_x(points) {
                return Err(RoleValueError::CurveBounds);
            }
            Ok(format!("cubic-bezier({})", points.map(short).join(", ")))
        }
    }
}

pub(super) fn has_unit_x(points: [f64; 4]) -> bool {
    (0.0..=1.0).contains(&points[0]) && (0.0..=1.0).contains(&points[2])
}
