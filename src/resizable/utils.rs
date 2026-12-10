//! Server-safe measurement helpers for resizable regions.

use std::fmt::{Display, Formatter, Result as FormatResult};
use std::str::FromStr;

/// A pixel bound applied to a percentage measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizePercentLimit {
    /// The percentage cannot resolve below these pixels.
    Floor(f64),
    /// The percentage cannot resolve above these pixels.
    Ceiling(f64),
}

/// A structured measurement for a resizable region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizeSize {
    /// An absolute pixel size.
    Pixels(f64),
    /// A percentage of the region's sizing basis, with an optional pixel limit.
    Percent(f64, Option<ResizePercentLimit>),
}

/// Construct an absolute size in pixels.
pub const fn pixel(value: f64) -> ResizeSize {
    ResizeSize::Pixels(value)
}

/// Construct a percentage with exactly one pixel floor or ceiling.
/// Use `"N%".parse::<ResizeSize>()` for an unbounded percentage.
pub const fn percent(value: f64, limit: ResizePercentLimit) -> ResizeSize {
    ResizeSize::Percent(value, Some(limit))
}

impl From<f64> for ResizeSize {
    fn from(pixels: f64) -> Self {
        pixel(pixels)
    }
}

impl From<i32> for ResizeSize {
    fn from(pixels: i32) -> Self {
        pixel(f64::from(pixels))
    }
}

impl From<u32> for ResizeSize {
    fn from(pixels: u32) -> Self {
        pixel(f64::from(pixels))
    }
}

/// An invalid pixel or percentage string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseResizeSizeError;

impl Display for ParseResizeSizeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str("expected an exact non-negative Npx or an exact N% from 0% to 100%")
    }
}

impl std::error::Error for ParseResizeSizeError {}

impl FromStr for ResizeSize {
    type Err = ParseResizeSizeError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (number, is_percent) = if let Some(number) = input.strip_suffix("px") {
            (number, false)
        } else if let Some(number) = input.strip_suffix('%') {
            (number, true)
        } else {
            return Err(ParseResizeSizeError);
        };
        let is_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        if !number.split_once('.').map_or_else(
            || is_digits(number),
            |(whole, fraction)| is_digits(whole) && is_digits(fraction),
        ) {
            return Err(ParseResizeSizeError);
        }
        let value = number.parse::<f64>().map_err(|_| ParseResizeSizeError)?;
        match is_percent {
            true if value <= 100.0 => Ok(Self::Percent(value, None)),
            false if value.is_finite() => Ok(pixel(value)),
            _ => Err(ParseResizeSizeError),
        }
    }
}

impl ResizeSize {
    pub(super) fn resolve(self, basis: f64) -> Option<f64> {
        match self {
            Self::Pixels(value) => valid_pixels(value),
            Self::Percent(value, limit) if (0.0..=100.0).contains(&value) => {
                let pixels = (value / 100.0 * basis).round();
                match limit {
                    Some(ResizePercentLimit::Floor(floor)) => {
                        Some(pixels.max(valid_pixels(floor)?))
                    }
                    Some(ResizePercentLimit::Ceiling(ceiling)) => {
                        Some(pixels.min(valid_pixels(ceiling)?))
                    }
                    None => Some(pixels),
                }
            }
            Self::Percent(..) => None,
        }
    }
}

fn valid_pixels(value: f64) -> Option<f64> {
    (value.is_finite() && value >= 0.0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{ResizePercentLimit, ResizeSize, percent, pixel};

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
