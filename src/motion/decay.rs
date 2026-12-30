//! Astryx's analytic UIScrollView momentum decay, in seconds and units/s.

use std::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DecayError(pub(crate) f64);

impl Display for DecayError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "decay: rate must be in (0, 1), got {}", self.0)
    }
}

impl std::error::Error for DecayError {}

fn decay_constant(rate: f64) -> Result<f64, DecayError> {
    if rate > 0.0 && rate < 1.0 {
        Ok(-1000.0 * rate.ln())
    } else {
        Err(DecayError(rate))
    }
}

pub(crate) fn decay_rest_distance(velocity: f64, rate: f64) -> Result<f64, DecayError> {
    Ok(velocity / decay_constant(rate)?)
}

pub(crate) fn solve_decay(from: f64, velocity: f64, rate: f64) -> Result<Decay, DecayError> {
    let mut curve = Decay {
        from,
        initial_velocity: velocity,
        rate,
        lambda: 0.0,
    };
    // Keep the retained rate and the coefficient used by the curve coherent.
    curve.lambda = decay_constant(curve.rate)?;
    Ok(curve)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Decay {
    pub(crate) from: f64,
    pub(crate) initial_velocity: f64,
    pub(crate) rate: f64,
    lambda: f64,
}

impl Decay {
    /// Compatibility constructor for callers using a trusted UIKit rate.
    pub(crate) fn new(from: f64, velocity: f64, rate: f64) -> Self {
        Self {
            from,
            initial_velocity: velocity,
            rate,
            lambda: -1000.0 * rate.ln(),
        }
    }

    pub(crate) fn rest(self) -> f64 {
        self.from + self.initial_velocity / self.lambda
    }

    pub(crate) fn sample(self, t: f64) -> (f64, f64) {
        (self.value(t), self.velocity(t))
    }

    pub(crate) fn value(self, t: f64) -> f64 {
        self.from + self.initial_velocity * -(-self.lambda * t).exp_m1() / self.lambda
    }

    pub(crate) fn velocity(self, t: f64) -> f64 {
        self.initial_velocity * (-self.lambda * t).exp()
    }

    pub(crate) fn settle_time(self, epsilon: f64) -> f64 {
        if epsilon <= 0.0 || epsilon.is_nan() {
            return f64::INFINITY;
        }
        let remaining = self.initial_velocity.abs() / self.lambda;
        if remaining <= epsilon {
            return 0.0;
        }
        // |v| = lambda * remaining. Reuse the speed clock only when threshold
        // conversion preserves the ratio exactly; subnormals and near-rest
        // cancellation otherwise need the original distance-domain expression.
        let ratio = remaining / epsilon;
        let speed = epsilon * self.lambda;
        if ratio.is_finite()
            && speed.is_finite()
            && speed > 0.0
            && self.initial_velocity.is_finite()
            && (self.initial_velocity.abs() / speed).to_bits() == ratio.to_bits()
        {
            return self.time_to_speed(speed);
        }
        ratio.ln() / self.lambda
    }

    pub(crate) fn time_to_speed(self, speed: f64) -> f64 {
        let speed0 = self.initial_velocity.abs();
        if speed0 <= speed {
            0.0
        } else if speed > 0.0 {
            (speed0 / speed).ln() / self.lambda
        } else {
            f64::INFINITY
        }
    }

    pub(crate) fn time_to_reach(self, target: f64) -> Option<f64> {
        if self.initial_velocity == 0.0 {
            return (target == self.from).then_some(0.0);
        }
        let fraction = self.lambda * (target - self.from) / self.initial_velocity;
        // A NaN target is not a crossed bound; retain the analytic NaN result.
        (fraction.is_nan() || (0.0..1.0).contains(&fraction))
            .then(|| -(-fraction).ln_1p() / self.lambda)
    }
}

#[cfg(test)]
mod tests {
    use super::{Decay, solve_decay};

    fn distance_clock(curve: Decay, epsilon: f64) -> f64 {
        if epsilon <= 0.0 || epsilon.is_nan() {
            return f64::INFINITY;
        }
        let remaining = curve.initial_velocity.abs() / curve.lambda;
        if remaining <= epsilon {
            0.0
        } else {
            (remaining / epsilon).ln() / curve.lambda
        }
    }

    #[test]
    fn near_rest_thresholds_keep_the_distance_clock_exact() {
        for rate in [0.002, 0.998, 1.0 - f64::EPSILON] {
            let curve = solve_decay(0.0, 1.0, rate).unwrap();
            let bits = (curve.initial_velocity.abs() / curve.lambda).to_bits();
            for epsilon in [
                f64::from_bits(bits - 1),
                f64::from_bits(bits),
                f64::from_bits(bits + 1),
            ] {
                assert_eq!(
                    curve.settle_time(epsilon).to_bits(),
                    distance_clock(curve, epsilon).to_bits()
                );
            }
        }
    }

    #[test]
    fn speed_threshold_conversion_preserves_distance_clock_boundaries() {
        let rates = [
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            0.002,
            0.99,
            0.998,
            1.0 - f64::EPSILON,
        ];
        let velocities = [
            0.0,
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            1e-200,
            1.0,
            -1200.0,
            1e200,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        let thresholds = [
            -1.0,
            0.0,
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            1e-200,
            0.001,
            0.05,
            1.0,
            1e200,
            f64::MAX,
            f64::INFINITY,
            f64::NAN,
        ];
        for rate in rates {
            for velocity in velocities {
                let curve = solve_decay(0.0, velocity, rate).unwrap();
                assert_eq!(curve.rate, rate);
                for epsilon in thresholds {
                    let expected = distance_clock(curve, epsilon);
                    let actual = curve.settle_time(epsilon);
                    if expected.is_nan() {
                        assert!(actual.is_nan());
                    } else if expected.is_infinite() {
                        assert_eq!(actual, expected);
                    } else {
                        assert!(
                            (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
                            "rate={rate}, velocity={velocity}, epsilon={epsilon}: {actual} != {expected}"
                        );
                        assert_eq!(actual == 0.0, expected == 0.0);
                        assert_eq!(
                            actual.to_bits(),
                            expected.to_bits(),
                            "distance clock must retain its floating-point result"
                        );
                    }
                }
            }
        }
    }
}
