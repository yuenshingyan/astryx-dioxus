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
    Ok(Decay {
        from,
        initial_velocity: velocity,
        rate,
        lambda: decay_constant(rate)?,
    })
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
            0.0
        } else {
            (remaining / epsilon).ln() / self.lambda
        }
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
