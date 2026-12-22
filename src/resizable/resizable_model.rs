use std::error::Error;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

use super::{ResizePercentLimit, ResizeSize};

pub(super) const SERVER_BASIS: f64 = 1200.0;
pub(super) const DEFAULT_SIZE_FALLBACK: f64 = 250.0;
pub(super) const DEFAULT_MIN: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PersistedState {
    pub(super) size: Option<f64>,
    pub(super) is_collapsed: Option<bool>,
}

impl PersistedState {
    #[cfg(any(target_arch = "wasm32", test))]
    fn decode(value: &str) -> Option<Self> {
        let (size, collapse) = value.split_once('|')?;
        let size = if size.is_empty() {
            None
        } else {
            Some(size.parse::<f64>().ok().filter(|value| value.is_finite())?)
        };
        let is_collapsed = match collapse {
            "u" => None,
            "1" => Some(true),
            "0" => Some(false),
            _ => return None,
        };
        Some(Self { size, is_collapsed })
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/resizable/resizable_model_storage.js")]
extern "C" {
    #[wasm_bindgen(js_name = loadResizableState)]
    fn load_storage(key: &str) -> Option<String>;
    #[wasm_bindgen(js_name = persistResizableState)]
    fn persist_storage(key: &str, size: f64, is_collapsed: bool);
}

pub(super) fn load_persisted_state(key: &str) -> Option<PersistedState> {
    #[cfg(target_arch = "wasm32")]
    return load_storage(key).and_then(|value| PersistedState::decode(&value));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        None
    }
}

pub(super) fn persist_state(key: &str, size: f64, is_collapsed: bool) {
    #[cfg(target_arch = "wasm32")]
    persist_storage(key, size, is_collapsed);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (key, size, is_collapsed);
}

/// Why an atomic Resizable measurement could not be parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseResizeSizeError {
    /// The input is not an exact decimal followed by `px` or `%`.
    InvalidSyntax,
    /// The measurement is not finite and nonnegative.
    InvalidNumber,
    /// The percentage exceeds one hundred.
    PercentageOutOfRange,
}

impl Display for ParseResizeSizeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidSyntax => "Resize size must be an exact decimal followed by px or %",
            Self::InvalidNumber => "Resize size must be finite and nonnegative",
            Self::PercentageOutOfRange => "Resize percentage must be between zero and one hundred",
        })
    }
}

impl Error for ParseResizeSizeError {}

fn is_valid_pixel(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn normalize_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

impl ResizeSize {
    pub(super) fn depends_on_basis(self) -> bool {
        matches!(self, Self::Percent(..)) && self.resolve(0.0).is_some()
    }

    pub(super) fn resolve(self, basis: f64) -> Option<f64> {
        match self {
            Self::Pixels(value) => is_valid_pixel(value).then_some(normalize_zero(value)),
            Self::Percent(value, limit) => {
                if !value.is_finite() || !(0.0..=100.0).contains(&value) || !is_valid_pixel(basis) {
                    return None;
                }
                let pixels = (value / 100.0 * basis).round();
                match limit {
                    Some(ResizePercentLimit::Floor(floor)) => {
                        is_valid_pixel(floor).then_some(pixels.max(floor))
                    }
                    Some(ResizePercentLimit::Ceiling(ceiling)) => {
                        is_valid_pixel(ceiling).then_some(pixels.min(ceiling))
                    }
                    None => Some(pixels),
                }
                .map(normalize_zero)
            }
        }
    }
}

impl From<f64> for ResizeSize {
    fn from(value: f64) -> Self {
        Self::Pixels(value)
    }
}

impl From<i32> for ResizeSize {
    fn from(value: i32) -> Self {
        Self::Pixels(f64::from(value))
    }
}

impl From<u32> for ResizeSize {
    fn from(value: u32) -> Self {
        Self::Pixels(f64::from(value))
    }
}

impl FromStr for ResizeSize {
    type Err = ParseResizeSizeError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (number, is_percentage) = if let Some(number) = input.strip_suffix("px") {
            (number, false)
        } else if let Some(number) = input.strip_suffix('%') {
            (number, true)
        } else {
            return Err(ParseResizeSizeError::InvalidSyntax);
        };
        let mut parts = number.split('.');
        let whole = parts.next().ok_or(ParseResizeSizeError::InvalidSyntax)?;
        let fraction = parts.next();
        let is_digits =
            |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        if !is_digits(whole)
            || fraction.is_some_and(|part| !is_digits(part))
            || parts.next().is_some()
        {
            return Err(ParseResizeSizeError::InvalidSyntax);
        }
        let value = number
            .parse::<f64>()
            .map_err(|_| ParseResizeSizeError::InvalidNumber)?;
        if !is_valid_pixel(value) {
            return Err(ParseResizeSizeError::InvalidNumber);
        }
        if is_percentage {
            if value > 100.0 {
                return Err(ParseResizeSizeError::PercentageOutOfRange);
            }
            Ok(Self::Percent(value, None))
        } else {
            Ok(Self::Pixels(value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PersistedState;
    use crate::resizable::utils::{ResizePercentLimit, ResizeSize, percent, pixel};

    #[test]
    fn storage_bridge_decodes_legacy_and_current_state() {
        assert_eq!(
            PersistedState::decode("320|u"),
            Some(PersistedState {
                size: Some(320.0),
                is_collapsed: None
            })
        );
        assert_eq!(
            PersistedState::decode("|1"),
            Some(PersistedState {
                size: None,
                is_collapsed: Some(true)
            })
        );
        assert_eq!(
            PersistedState::decode("280|0"),
            Some(PersistedState {
                size: Some(280.0),
                is_collapsed: Some(false)
            })
        );
        for invalid in ["bad", "NaN|1", "Infinity|0", "1|bad", "1|0|1"] {
            assert_eq!(PersistedState::decode(invalid), None);
        }
    }

    #[test]
    fn required_single_percentage_limit_resolves_floor_or_ceiling() {
        let floor = percent(40.0, ResizePercentLimit::Floor(333.0));
        let ceiling = percent(10.0, ResizePercentLimit::Ceiling(400.0));
        assert_eq!(floor.resolve(500.0), Some(333.0));
        assert_eq!(floor.resolve(1000.0), Some(400.0));
        assert_eq!(ceiling.resolve(1000.0), Some(100.0));
        assert_eq!(ceiling.resolve(5000.0), Some(400.0));
        assert_eq!(
            "40%".parse::<ResizeSize>().unwrap().resolve(500.0),
            Some(200.0)
        );
    }

    #[test]
    fn structured_sizes_validate_external_values() {
        assert_eq!(pixel(-1.0).resolve(500.0), None);
        assert_eq!(pixel(f64::NAN).resolve(500.0), None);
        assert_eq!(
            percent(101.0, ResizePercentLimit::Floor(10.0)).resolve(500.0),
            None
        );
        assert_eq!(
            percent(40.0, ResizePercentLimit::Ceiling(-1.0)).resolve(500.0),
            None
        );
    }
}
