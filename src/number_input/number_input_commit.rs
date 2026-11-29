use super::number_parser::{NumberSymbols, parse_number};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Bounds {
    pub(super) min: Option<f64>,
    pub(super) max: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rejection {
    Unreadable,
    OutOfRange,
}

impl Bounds {
    pub(super) fn judge(
        self,
        draft: &str,
        symbols: NumberSymbols,
    ) -> Result<Option<f64>, Rejection> {
        if draft.trim().is_empty() {
            return Ok(None);
        }
        let value = parse_number(draft, symbols).ok_or(Rejection::Unreadable)?;
        if self.is_empty() {
            return Err(Rejection::OutOfRange);
        }
        Ok(Some(self.clamp(value)))
    }

    pub(super) fn step(self, value: Option<f64>, step: f64, direction: f64) -> Option<f64> {
        if self.is_empty() {
            return value;
        }
        let base = self.min.unwrap_or(0.0);
        let next = if let Some(value) = value {
            let position = (value - base) / step;
            let tolerance = f64::EPSILON * position.abs().max(1.0) * 4.0;
            let grid = if direction > 0.0 {
                (position + tolerance).floor() + 1.0
            } else {
                (position - tolerance).ceil() - 1.0
            };
            // Round arithmetic noise, then clamp so a finer bound stays exact.
            let precision = decimal_places(step).max(decimal_places(base)).min(12);
            let next = base + grid * step;
            if next.abs() >= 1e21 || (step < 1e-12 && precision == 12) {
                next
            } else {
                format!("{next:.precision$}").parse().ok()?
            }
        } else if direction > 0.0 {
            base
        } else {
            self.max.unwrap_or(0.0)
        };
        let clamped = self.clamp(next);
        if clamped.is_finite() {
            Some(if clamped == 0.0 { 0.0 } else { clamped })
        } else {
            value
        }
    }

    fn is_empty(self) -> bool {
        self.min.zip(self.max).is_some_and(|(min, max)| min > max)
    }

    fn clamp(self, value: f64) -> f64 {
        value
            .max(self.min.unwrap_or(f64::NEG_INFINITY))
            .min(self.max.unwrap_or(f64::INFINITY))
    }
}

fn decimal_places(value: f64) -> usize {
    value
        .to_string()
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len())
}
