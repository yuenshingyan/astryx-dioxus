//! Astryx's closed-form damped harmonic motion. Time is in seconds and velocity in units/s.

use std::cmp::Ordering;
use std::f64::consts::TAU;
use std::fmt::{self, Display, Formatter};

const CRITICAL_TOLERANCE: f64 = 1e-6;
pub(crate) const SETTLING_EPSILON: f64 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spring {
    pub(crate) mass: f64,
    pub(crate) stiffness: f64,
    pub(crate) damping: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SpringDescription {
    Response {
        response: f64,
        damping_ratio: f64,
    },
    DurationBounce {
        duration: f64,
        bounce: f64,
    },
    Physics {
        mass: Option<f64>,
        stiffness: f64,
        damping: f64,
        allow_overdamping: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SpringError {
    Positive(&'static str, f64),
    NonNegative(&'static str, f64),
    Bounce(f64),
}

impl Display for SpringError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Positive(name, value) => {
                write!(f, "spring: {name} must be a positive number, got {value}")
            }
            Self::NonNegative(name, value) => {
                write!(f, "spring: {name} must be finite and ≥ 0, got {value}")
            }
            Self::Bounce(value) => write!(f, "spring: bounce must be finite, got {value}"),
        }
    }
}

impl std::error::Error for SpringError {}

fn positive(name: &'static str, value: f64) -> Result<(), SpringError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(SpringError::Positive(name, value))
    }
}

fn non_negative(name: &'static str, value: f64) -> Result<(), SpringError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(SpringError::NonNegative(name, value))
    }
}

impl Spring {
    /// Infallible constructor for the existing trusted factory callers.
    pub(crate) fn response(response: f64, ratio: f64) -> Self {
        Self::unit_mass(TAU / response, ratio)
    }

    fn unit_mass(omega: f64, ratio: f64) -> Self {
        Self {
            mass: 1.0,
            stiffness: omega * omega,
            damping: 2.0 * ratio * omega,
        }
    }

    pub(crate) fn at_tempo(self, tempo: f64) -> Self {
        Self {
            stiffness: self.stiffness / (tempo * tempo),
            damping: self.damping / tempo,
            ..self
        }
    }

    pub(crate) fn solve(self, from: f64, to: f64, velocity: f64) -> SpringCurve {
        solve_spring(self, from, to, velocity)
    }
}

pub(crate) fn spring_from_response(
    response: f64,
    damping_ratio: f64,
) -> Result<Spring, SpringError> {
    positive("response", response)?;
    non_negative("dampingRatio", damping_ratio)?;
    Ok(Spring::response(response, damping_ratio))
}

pub(crate) fn spring_from_duration_bounce(
    duration: f64,
    bounce: f64,
) -> Result<Spring, SpringError> {
    positive("duration", duration)?;
    if !bounce.is_finite() {
        return Err(SpringError::Bounce(bounce));
    }
    let bounce = bounce.clamp(-0.999999, 1.0);
    let damping = if bounce >= 0.0 {
        (1.0 - bounce) * 2.0 * TAU / duration
    } else {
        2.0 * TAU / (duration * (1.0 + bounce))
    };
    Ok(Spring {
        mass: 1.0,
        stiffness: (TAU / duration).powi(2),
        damping,
    })
}

pub(crate) fn spring_from_physics(
    mass: Option<f64>,
    stiffness: f64,
    damping: f64,
    allow_overdamping: bool,
) -> Result<Spring, SpringError> {
    let mass = mass.unwrap_or(1.0);
    positive("mass", mass)?;
    positive("stiffness", stiffness)?;
    non_negative("damping", damping)?;
    let critical = 2.0 * (stiffness * mass).sqrt();
    Ok(Spring {
        mass,
        stiffness,
        damping: if allow_overdamping {
            damping
        } else {
            damping.min(critical)
        },
    })
}

pub(crate) fn to_spring(description: SpringDescription) -> Result<Spring, SpringError> {
    match description {
        SpringDescription::Response {
            response,
            damping_ratio,
        } => spring_from_response(response, damping_ratio),
        SpringDescription::DurationBounce { duration, bounce } => {
            spring_from_duration_bounce(duration, bounce)
        }
        SpringDescription::Physics {
            mass,
            stiffness,
            damping,
            allow_overdamping,
        } => spring_from_physics(mass, stiffness, damping, allow_overdamping),
    }
}

pub(crate) fn natural_frequency(spring: Spring) -> f64 {
    (spring.stiffness / spring.mass).sqrt()
}

pub(crate) fn damping_ratio_of(spring: Spring) -> f64 {
    spring.damping / (2.0 * (spring.stiffness * spring.mass).sqrt())
}

pub(crate) fn response_of(spring: Spring) -> f64 {
    TAU / natural_frequency(spring)
}

pub(crate) fn response_damping_of(spring: Spring) -> (f64, f64) {
    (response_of(spring), damping_ratio_of(spring))
}

pub(crate) fn duration_bounce_of(spring: Spring) -> (f64, f64) {
    let (duration, ratio) = response_damping_of(spring);
    (
        duration,
        if ratio <= 1.0 {
            1.0 - ratio
        } else {
            1.0 / ratio - 1.0
        },
    )
}

pub(crate) fn relative_velocity(velocity: f64, from: f64, to: f64) -> f64 {
    velocity / (to - from)
}

pub(crate) fn absolute_velocity(relative: f64, from: f64, to: f64) -> f64 {
    relative * (to - from)
}

// Measured UIKit ω₀ × duration, in order of damping ratio.
const UIKIT_LEGACY_OMEGA_DURATION: [(f64, f64); 19] = [
    (0.1, 46.102),
    (0.15, 33.4801),
    (0.2, 26.5936),
    (0.25, 22.2149),
    (0.3, 19.1698),
    (0.35, 16.9236),
    (0.4, 15.1966),
    (0.45, 13.8275),
    (0.5, 12.7169),
    (0.55, 11.8001),
    (0.6, 11.0335),
    (0.65, 10.3869),
    (0.7, 9.8396),
    (0.75, 9.3779),
    (0.8, 8.9943),
    (0.85, 8.6897),
    (0.9, 8.4808),
    (0.95, 8.4425),
    (1.0, 9.2334),
];

pub(crate) fn spring_from_ui_kit_damping_duration(
    duration: f64,
    damping_ratio: f64,
) -> Result<Spring, SpringError> {
    positive("duration", duration)?;
    let ratio = damping_ratio.clamp(1e-3, 1.0);
    let (first_ratio, first_value) = UIKIT_LEGACY_OMEGA_DURATION[0];
    let c = UIKIT_LEGACY_OMEGA_DURATION
        .windows(2)
        .find_map(|pair| {
            let [(lo, a), (hi, b)] = pair else {
                return None;
            };
            (*lo..=*hi)
                .contains(&ratio)
                .then(|| a + (b - a) * (ratio - lo) / (hi - lo))
        })
        .unwrap_or(first_ratio * first_value / ratio);
    Ok(Spring::unit_mass(c / duration, ratio))
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Under {
        decay: f64,
        rate: f64,
        a: f64,
        b: f64,
        bv: f64,
    },
    Critical {
        a: f64,
        b: f64,
    },
    Over {
        slow: f64,
        fast: f64,
        a: f64,
        b: f64,
    },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpringCurve {
    pub(crate) spring: Spring,
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) initial_velocity: f64,
    frequency: f64,
    is_undamped: bool,
    mode: Mode,
}

pub(crate) fn solve_spring(spring: Spring, from: f64, to: f64, velocity: f64) -> SpringCurve {
    let w = natural_frequency(spring);
    let ratio = damping_ratio_of(spring);
    let x = from - to;
    let decay = ratio * w;
    let mode = if ratio < 1.0 - CRITICAL_TOLERANCE {
        let rate = w * (1.0 - ratio * ratio).sqrt();
        Mode::Under {
            decay,
            rate,
            a: x,
            b: (velocity + decay * x) / rate,
            bv: (decay * velocity + w * w * x) / rate,
        }
    } else if ratio <= 1.0 + CRITICAL_TOLERANCE {
        Mode::Critical {
            a: x,
            b: velocity + w * x,
        }
    } else {
        let root = w * (ratio * ratio - 1.0).sqrt();
        let slow = -decay + root;
        let fast = -decay - root;
        let a = (velocity - fast * x) / (slow - fast);
        Mode::Over {
            slow,
            fast,
            a,
            b: x - a,
        }
    };
    SpringCurve {
        spring,
        from,
        to,
        initial_velocity: velocity,
        frequency: w,
        is_undamped: ratio == 0.0,
        mode,
    }
}

impl SpringCurve {
    /// Retains the existing factory's clamped sampling interface. `value` and
    /// `velocity` expose the unbounded analytic curve used by the foundation.
    pub(crate) fn sample(self, t: f64) -> (f64, f64) {
        if t <= 0.0 {
            (self.from, self.initial_velocity)
        } else {
            self.evaluate(t)
        }
    }

    pub(crate) fn value(self, t: f64) -> f64 {
        self.evaluate(t).0
    }

    pub(crate) fn velocity(self, t: f64) -> f64 {
        self.evaluate(t).1
    }

    fn evaluate(self, t: f64) -> (f64, f64) {
        let (x, v) = match self.mode {
            Mode::Under {
                decay,
                rate,
                a,
                b,
                bv,
            } => {
                let (sin, cos) = (rate * t).sin_cos();
                let envelope = (-decay * t).exp();
                (
                    envelope * (a * cos + b * sin),
                    envelope * (self.initial_velocity * cos - bv * sin),
                )
            }
            Mode::Critical { a, b } => {
                let envelope = (-self.frequency * t).exp();
                (
                    (a + b * t) * envelope,
                    (self.initial_velocity - self.frequency * b * t) * envelope,
                )
            }
            Mode::Over { slow, fast, a, b } => {
                let e1 = (slow * t).exp();
                let e2 = (fast * t).exp();
                (a * e1 + b * e2, slow * a * e1 + fast * b * e2)
            }
        };
        (self.to + x, v)
    }

    pub(crate) fn settle_time(self, epsilon: f64) -> f64 {
        if epsilon.partial_cmp(&0.0) != Some(Ordering::Greater) {
            return f64::INFINITY;
        }
        if self.is_undamped {
            return if self.from - self.to == 0.0 && self.initial_velocity == 0.0 {
                0.0
            } else {
                f64::INFINITY
            };
        }
        if let Mode::Under { decay, a, b, .. } = self.mode {
            let amplitude = a.abs() + b.abs();
            return if amplitude <= epsilon {
                0.0
            } else {
                (amplitude / epsilon).ln() / decay
            };
        }
        let envelope = |t: f64| match self.mode {
            Mode::Critical { a, b } => (a.abs() + b.abs() * t) * (-self.frequency * t).exp(),
            Mode::Over { slow, fast, a, b } => {
                a.abs() * (slow * t).exp() + b.abs() * (fast * t).exp()
            }
            Mode::Under { decay, a, b, .. } => (a.abs() + b.abs()) * (-decay * t).exp(),
        };
        let mut lo = match self.mode {
            Mode::Critical { a, b } if b.abs() > 0.0 => {
                (1.0 / self.frequency - a.abs() / b.abs()).max(0.0)
            }
            _ => 0.0,
        };
        if envelope(lo) <= epsilon {
            return 0.0;
        }
        let period = 1.0 / self.frequency;
        let mut hi = if period < lo { lo } else { period };
        while envelope(hi) > epsilon {
            lo = hi;
            hi *= 2.0;
            if hi > 1e6 {
                return f64::INFINITY;
            }
        }
        // Return the upper bound so the curve is inside the envelope from then on.
        for _ in 0..100 {
            if hi - lo <= 1e-12 {
                break;
            }
            let mid = (lo + hi) / 2.0;
            if envelope(mid) > epsilon {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RampCurve {
    pub(crate) spring: Spring,
    pub(crate) lag: f64,
    target: f64,
    slope: f64,
    free: SpringCurve,
}

impl RampCurve {
    pub(crate) fn value(self, t: f64) -> f64 {
        self.target + self.slope * t - self.lag + self.free.value(t)
    }

    pub(crate) fn velocity(self, t: f64) -> f64 {
        self.slope + self.free.velocity(t)
    }
}

pub(crate) fn solve_spring_toward_ramp(
    spring: Spring,
    from: f64,
    target: f64,
    slope: f64,
    initial_velocity: f64,
) -> RampCurve {
    let lag = spring.damping * slope / spring.stiffness;
    let free = solve_spring(spring, from - target + lag, 0.0, initial_velocity - slope);
    RampCurve {
        spring,
        lag,
        target,
        slope,
        free,
    }
}

pub(crate) fn settling_duration(spring: Spring, initial_velocity: f64, epsilon: f64) -> f64 {
    solve_spring(spring, 0.0, 1.0, initial_velocity).settle_time(epsilon)
}
