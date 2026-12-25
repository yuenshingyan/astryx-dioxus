//! Momentum curves and continuous velocity handoff from a glide to an edge spring.

use std::fmt::{self, Display, Formatter};

use super::decay::{Decay, DecayError, solve_decay};
use super::spring::{Spring, SpringCurve, SpringError, spring_from_duration_bounce};
use super::uikit::scroll::{BOUNCE, NORMAL_DECELERATION_RATE};

#[cfg(target_arch = "wasm32")]
#[path = "coast/browser.rs"]
pub(crate) mod browser;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub(crate) min: f64,
    pub(crate) max: f64,
}

impl Bounds {
    fn edge_for(self, value: f64) -> Option<f64> {
        if value < self.min {
            Some(self.min)
        } else if value > self.max {
            Some(self.max)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CoastOptions {
    pub(crate) at: Option<f64>,
    pub(crate) bounds: [Option<Bounds>; 2],
    pub(crate) rate: Option<f64>,
    /// A caller-supplied spring is normalized and tempo-resolved before coasting.
    pub(crate) bounce: Option<Spring>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum CoastError {
    Decay(DecayError),
    Spring(SpringError),
}

impl Display for CoastError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decay(error) => Display::fmt(error, f),
            Self::Spring(error) => Display::fmt(error, f),
        }
    }
}

impl std::error::Error for CoastError {}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Translation {
    X,
    Y,
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Glide(Decay),
    Spring(SpringCurve),
    Handoff {
        glide: Decay,
        hit: f64,
        spring: SpringCurve,
    },
    Rest,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Coast {
    shape: Shape,
    pub(crate) duration: f64,
    pub(crate) end: f64,
}

impl Coast {
    /// Non-translation factory momentum. An opacity glide stops at a unit edge.
    pub(crate) fn new(from: f64, velocity: f64, epsilon: f64, is_unit: bool) -> Self {
        let glide = Decay::new(from, velocity, NORMAL_DECELERATION_RATE);
        let rest = glide.rest();
        let edge = is_unit
            .then(|| Bounds { min: 0.0, max: 1.0 }.edge_for(rest))
            .flatten();
        let hit = edge.and_then(|edge| glide.time_to_reach(edge));
        Self {
            shape: Shape::Glide(glide),
            duration: hit.unwrap_or_else(|| glide.settle_time(epsilon)),
            end: edge.unwrap_or(rest),
        }
    }

    fn translate(
        from: f64,
        velocity: f64,
        bounds: Option<Bounds>,
        rate: f64,
        bounce: Spring,
        epsilon: f64,
    ) -> Result<Self, DecayError> {
        if let Some(edge) = bounds.and_then(|bounds| bounds.edge_for(from)) {
            let spring = bounce.solve(from, edge, velocity);
            return Ok(Self {
                shape: Shape::Spring(spring),
                end: edge,
                duration: spring.settle_time(epsilon),
            });
        }
        let glide = solve_decay(from, velocity, rate)?;
        let edge = bounds.and_then(|bounds| bounds.edge_for(glide.rest()));
        if let Some((edge, hit)) =
            edge.and_then(|edge| glide.time_to_reach(edge).map(|hit| (edge, hit)))
        {
            let spring = bounce.solve(edge, edge, glide.velocity(hit));
            return Ok(Self {
                shape: Shape::Handoff { glide, hit, spring },
                end: edge,
                duration: hit + spring.settle_time(epsilon),
            });
        }
        Ok(if velocity == 0.0 {
            Self {
                shape: Shape::Rest,
                duration: 0.0,
                end: from,
            }
        } else {
            Self {
                shape: Shape::Glide(glide),
                duration: glide.settle_time(epsilon * 2.0),
                end: edge.unwrap_or_else(|| glide.rest()),
            }
        })
    }

    /// Only an out-of-bounds release starts as a transition instead of momentum.
    pub(crate) fn is_transition(self) -> bool {
        matches!(self.shape, Shape::Spring(_))
    }

    pub(crate) fn sample(self, t: f64) -> (f64, f64) {
        if t >= self.duration {
            return (self.end, 0.0);
        }
        match self.shape {
            Shape::Glide(glide) => glide.sample(t),
            Shape::Spring(spring) => (spring.value(t), spring.velocity(t)),
            Shape::Handoff { glide, hit, spring } => {
                if t < hit {
                    glide.sample(t)
                } else {
                    (spring.value(t - hit), spring.velocity(t - hit))
                }
            }
            Shape::Rest => (self.end, 0.0),
        }
    }
}

/// Read each moving axis from the animator's presentation, at `options.at`.
/// `threshold` is the motion engine's settling threshold for that axis.
pub(crate) fn coast(
    mut presentation: impl FnMut(Translation, Option<f64>) -> f64,
    velocity: [Option<f64>; 2],
    options: CoastOptions,
    threshold: impl Fn(Translation) -> f64,
) -> Result<[Option<Coast>; 2], CoastError> {
    let bounce = match options.bounce {
        Some(bounce) => bounce,
        None => spring_from_duration_bounce(BOUNCE.0, BOUNCE.1).map_err(CoastError::Spring)?,
    };
    let rate = options.rate.unwrap_or(NORMAL_DECELERATION_RATE);
    let mut curves = [None; 2];
    for (index, axis) in [Translation::X, Translation::Y].into_iter().enumerate() {
        if let Some(velocity) = velocity[index].filter(|velocity| velocity.is_finite()) {
            curves[index] = Some(
                Coast::translate(
                    presentation(axis, options.at),
                    velocity,
                    options.bounds[index],
                    rate,
                    bounce,
                    threshold(axis),
                )
                .map_err(CoastError::Decay)?,
            );
        }
    }
    Ok(curves)
}
