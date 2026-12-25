use std::fmt::Display;

use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Object, RangeError, TypeError};

use crate::motion::role_value::browser::{record, spring_description};
use crate::motion::spring::Spring;
use crate::motion::uikit::scroll::NORMAL_DECELERATION_RATE;
use crate::motion::{bezier, decay, spring};

pub(super) fn range_error(error: impl Display) -> JsValue {
    RangeError::new(&error.to_string()).into()
}

pub(super) fn spring_of(value: &JsValue) -> Result<Spring, JsValue> {
    let description =
        spring_description(value).ok_or_else(|| TypeError::new("not a spring description"))?;
    spring::to_spring(description).map_err(range_error)
}

fn physics(mass: f64, stiffness: f64, damping: f64) -> Spring {
    Spring {
        mass,
        stiffness,
        damping,
    }
}

#[wasm_bindgen]
pub fn normalize_spring(description: &JsValue) -> Result<Object, JsValue> {
    spring_record(spring_of(description)?)
}

fn spring_record(spring: Spring) -> Result<Object, JsValue> {
    record([
        ("mass", spring.mass.into()),
        ("stiffness", spring.stiffness.into()),
        ("damping", spring.damping.into()),
    ])
}

#[wasm_bindgen]
pub fn uikit_spring(duration: f64, ratio: f64) -> Result<Object, JsValue> {
    spring_record(
        spring::spring_from_ui_kit_damping_duration(duration, ratio).map_err(range_error)?,
    )
}

#[wasm_bindgen]
pub fn settling_epsilon() -> f64 {
    spring::SETTLING_EPSILON
}

#[wasm_bindgen]
pub fn natural_frequency(mass: f64, stiffness: f64, damping: f64) -> f64 {
    spring::natural_frequency(physics(mass, stiffness, damping))
}

#[wasm_bindgen]
pub fn damping_ratio(mass: f64, stiffness: f64, damping: f64) -> f64 {
    spring::damping_ratio_of(physics(mass, stiffness, damping))
}

#[wasm_bindgen]
pub fn response(mass: f64, stiffness: f64, damping: f64) -> f64 {
    spring::response_of(physics(mass, stiffness, damping))
}

#[wasm_bindgen]
pub fn response_damping(mass: f64, stiffness: f64, damping: f64) -> Result<Object, JsValue> {
    let (response, damping_ratio) = spring::response_damping_of(physics(mass, stiffness, damping));
    record([
        ("response", response.into()),
        ("dampingRatio", damping_ratio.into()),
    ])
}

#[wasm_bindgen]
pub fn duration_bounce(mass: f64, stiffness: f64, damping: f64) -> Result<Object, JsValue> {
    let (duration, bounce) = spring::duration_bounce_of(physics(mass, stiffness, damping));
    record([("duration", duration.into()), ("bounce", bounce.into())])
}

#[wasm_bindgen]
pub fn relative_velocity(v: f64, from: f64, to: f64) -> f64 {
    spring::relative_velocity(v, from, to)
}

#[wasm_bindgen]
pub fn absolute_velocity(v: f64, from: f64, to: f64) -> f64 {
    spring::absolute_velocity(v, from, to)
}

#[wasm_bindgen]
pub fn settling_duration(
    mass: f64,
    stiffness: f64,
    damping: f64,
    velocity: f64,
    epsilon: f64,
) -> f64 {
    spring::settling_duration(physics(mass, stiffness, damping), velocity, epsilon)
}

#[wasm_bindgen]
pub struct ProbeSpring(spring::SpringCurve);

#[wasm_bindgen]
impl ProbeSpring {
    #[wasm_bindgen(constructor)]
    pub fn new(mass: f64, stiffness: f64, damping: f64, from: f64, to: f64, velocity: f64) -> Self {
        Self(spring::solve_spring(
            physics(mass, stiffness, damping),
            from,
            to,
            velocity,
        ))
    }

    pub fn value(&self, t: f64) -> f64 {
        self.0.value(t)
    }
    pub fn velocity(&self, t: f64) -> f64 {
        self.0.velocity(t)
    }
    pub fn settle_time(&self, epsilon: f64) -> f64 {
        self.0.settle_time(epsilon)
    }
}

#[wasm_bindgen]
pub struct ProbeRamp(spring::RampCurve);

#[wasm_bindgen]
impl ProbeRamp {
    #[wasm_bindgen(constructor)]
    pub fn new(
        mass: f64,
        stiffness: f64,
        damping: f64,
        from: f64,
        target: f64,
        slope: f64,
        velocity: f64,
    ) -> Self {
        Self(spring::solve_spring_toward_ramp(
            physics(mass, stiffness, damping),
            from,
            target,
            slope,
            velocity,
        ))
    }

    pub fn lag(&self) -> f64 {
        self.0.lag
    }
    pub fn value(&self, t: f64) -> f64 {
        self.0.value(t)
    }
    pub fn velocity(&self, t: f64) -> f64 {
        self.0.velocity(t)
    }
}

#[wasm_bindgen]
pub fn bezier_sample(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    bezier::cubic_bezier([x1, y1, x2, y2])(t)
}

#[wasm_bindgen]
pub fn decay_rest_distance(velocity: f64, rate: Option<f64>) -> Result<f64, JsValue> {
    decay::decay_rest_distance(velocity, rate.unwrap_or(NORMAL_DECELERATION_RATE))
        .map_err(range_error)
}

#[wasm_bindgen]
pub struct ProbeDecay(decay::Decay);

#[wasm_bindgen]
impl ProbeDecay {
    #[wasm_bindgen(constructor)]
    pub fn new(from: f64, velocity: f64, rate: Option<f64>) -> Result<ProbeDecay, JsValue> {
        decay::solve_decay(from, velocity, rate.unwrap_or(NORMAL_DECELERATION_RATE))
            .map(Self)
            .map_err(range_error)
    }

    pub fn rest(&self) -> f64 {
        self.0.rest()
    }
    pub fn value(&self, t: f64) -> f64 {
        self.0.value(t)
    }
    pub fn velocity(&self, t: f64) -> f64 {
        self.0.velocity(t)
    }
    pub fn settle_time(&self, epsilon: f64) -> f64 {
        self.0.settle_time(epsilon)
    }
    pub fn time_to_speed(&self, speed: f64) -> f64 {
        self.0.time_to_speed(speed)
    }
    pub fn time_to_reach(&self, target: f64) -> Option<f64> {
        self.0.time_to_reach(target)
    }
}
