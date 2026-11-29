use super::number_parser::{NumberSymbols, parse_number};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Bounds {
    pub(super) min: Option<f64>,
    pub(super) max: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Rejection {
    Unreadable,
    OutOfRange,
}

#[derive(Debug, PartialEq)]
pub(super) enum Commit {
    Empty,
    Number { value: f64, was_clamped: bool },
}

impl Bounds {
    pub(super) fn judge(self, draft: &str, symbols: NumberSymbols) -> Result<Commit, Rejection> {
        if draft.trim().is_empty() {
            return Ok(Commit::Empty);
        }
        let parsed = parse_number(draft, symbols).ok_or(Rejection::Unreadable)?;
        if self.is_empty() {
            return Err(Rejection::OutOfRange);
        }
        let value = self.clamp(parsed);
        Ok(Commit::Number {
            value,
            was_clamped: value != parsed,
        })
    }

    pub(super) fn step(self, value: Option<f64>, step: f64, direction: f64) -> Option<f64> {
        if self.is_empty() {
            return None;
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

#[cfg(test)]
mod tests {
    use super::{Bounds, Commit, NumberSymbols, Rejection};

    #[test]
    fn distinguishes_clamping_from_rejection_and_empty_entry() {
        let symbols = NumberSymbols::default();
        let bounds = Bounds {
            min: Some(-2.5),
            max: Some(10.0),
        };
        assert_eq!(
            bounds.judge(" 1,234 ", symbols),
            Ok(Commit::Number {
                value: 10.0,
                was_clamped: true,
            })
        );
        assert_eq!(
            bounds.judge("2.00", symbols),
            Ok(Commit::Number {
                value: 2.0,
                was_clamped: false,
            })
        );
        let empty_range = Bounds {
            min: bounds.max,
            max: bounds.min,
        };
        assert_eq!(empty_range.judge(" ", symbols), Ok(Commit::Empty));
        assert_eq!(empty_range.judge("2", symbols), Err(Rejection::OutOfRange));
        assert_eq!(empty_range.judge("-", symbols), Err(Rejection::Unreadable));
        assert_eq!(empty_range.step(Some(5.0), 1.0, 1.0), None);
    }
}
