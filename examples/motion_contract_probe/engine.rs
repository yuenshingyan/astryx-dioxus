use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect, TypeError};

use crate::motion::animator::browser::{
    Call, CallOptions, Curves, EngineOptions, Motion, MotionEngine,
};
use crate::motion::animator::{PartialValues, PlayCurve, Property, Track};
use crate::motion::coast::{self, Bounds, Coast, CoastOptions, Translation};
use crate::motion::reduced_motion_plan::{self, CrossfadeRole, ReducedMotionView, Reduction};
use crate::motion::role_value::browser::{get, record};

use super::math::range_error;

const NAMES: [&str; 6] = ["x", "y", "rotate", "scaleX", "scaleY", "opacity"];

fn name(property: Property) -> &'static str {
    NAMES[property.index()]
}

fn property(key: &str) -> Result<Property, JsValue> {
    Property::ALL
        .into_iter()
        .find(|p| name(*p) == key || (key == "scale" && *p == Property::ScaleX))
        .ok_or_else(|| TypeError::new("unknown motion property").into())
}

fn number(value: &JsValue, key: &str) -> Option<f64> {
    get(value, key).ok()?.as_f64()
}
fn flag(value: &JsValue, key: &str) -> bool {
    get(value, key).is_ok_and(|value| value.is_truthy())
}

fn values(value: &JsValue) -> PartialValues {
    let scale = number(value, "scale");
    NAMES.map(|key| {
        number(value, key).or(if matches!(key, "scaleX" | "scaleY") {
            scale
        } else {
            None
        })
    })
}

fn entries(values: PartialValues) -> impl Iterator<Item = (&'static str, JsValue)> {
    NAMES
        .into_iter()
        .zip(values)
        .filter_map(|(key, value)| Some((key, value?.into())))
}

fn axis_property(axis: Translation) -> Property {
    match axis {
        Translation::X => Property::X,
        Translation::Y => Property::Y,
    }
}

#[wasm_bindgen]
pub fn threshold(key: &str) -> Result<f64, JsValue> {
    Ok(property(key)?.threshold())
}

#[wasm_bindgen]
pub struct ProbeEngine(MotionEngine);

#[wasm_bindgen]
impl ProbeEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(initial: &JsValue, clock: Function) -> Result<ProbeEngine, JsValue> {
        MotionEngine::new(
            None,
            EngineOptions {
                initial: values(initial),
                clock: Some(Rc::new(move || {
                    clock
                        .call0(&JsValue::UNDEFINED)
                        .ok()
                        .and_then(|value| value.as_f64())
                        .map(seconds)
                        .unwrap_or(f64::NAN)
                })),
                ..Default::default()
            },
        )
        .map(Self)
    }

    pub fn element(&self) -> JsValue {
        self.0.element().map(JsValue::from).unwrap_or(JsValue::NULL)
    }

    pub fn reduced_motion(&self) -> String {
        match self.0.reduced_motion() {
            Reduction::Off => "off",
            Reduction::Instant => "instant",
            Reduction::CrossFade => "crossfade",
        }
        .into()
    }

    pub fn read(&self, key: &str, velocity: bool) -> Result<f64, JsValue> {
        let (value, speed) = self.0.sample(property(key)?, None);
        Ok(if velocity { speed } else { value })
    }

    pub fn set(&self, target: &JsValue) -> Result<(), JsValue> {
        self.0.set(values(target), false)
    }

    pub fn animate(
        &self,
        target: &JsValue,
        transition: &JsValue,
        at: Option<f64>,
        started: Function,
        finished: Function,
    ) -> Result<ProbeCall, JsValue> {
        let spring = get(transition, "spring")?;
        let motion = Motion::Animate {
            targets: values(target),
            velocities: values(&get(transition, "velocity")?),
            spring: (!spring.is_undefined()).then_some(spring),
        };
        let call = self.0.start(
            motion,
            CallOptions {
                at: at.map(seconds),
                ..Default::default()
            },
            Box::new(move |time| {
                let _ = started.call1(&JsValue::UNDEFINED, &milliseconds(time).into());
            }),
            Box::new(move |result| {
                let args = match result {
                    Ok(done) => [done.into(), JsValue::UNDEFINED],
                    Err(error) => [JsValue::UNDEFINED, error],
                };
                let _ = finished.call2(&JsValue::UNDEFINED, &args[0], &args[1]);
            }),
        )?;
        Ok(ProbeCall {
            engine: self.0.clone(),
            call,
        })
    }

    pub fn play(&self, input: &JsValue, at: Option<f64>) -> Result<(), JsValue> {
        let mut curves = Curves::default();
        for (index, key) in NAMES.into_iter().enumerate() {
            let curve = get(input, key)?;
            if curve.is_undefined() {
                continue;
            }
            let duration = number(&curve, "duration").unwrap_or(f64::NAN);
            let value: Function = get(&curve, "at")?.dyn_into()?;
            let velocity: Function = get(&curve, "velocity")?.dyn_into()?;
            let sample = move |t: f64| {
                let read = |function: &Function| {
                    function
                        .call1(&curve, &t.into())
                        .ok()
                        .and_then(|value| value.as_f64())
                        .unwrap_or(f64::NAN)
                };
                (read(&value), read(&velocity))
            };
            curves[index] = Some(
                PlayCurve::new(duration, sample)
                    .map_err(|reason| range_error(format!("invalid play curve: {reason:?}")))?,
            );
        }
        self.0.start(
            Motion::Play {
                curves,
                is_decay: false,
            },
            CallOptions {
                at: at.map(seconds),
                ..Default::default()
            },
            Box::new(|_| {}),
            Box::new(|_| {}),
        )?;
        Ok(())
    }

    pub fn coast(&self, velocity: &JsValue, options: &JsValue) -> Result<Array, JsValue> {
        let bounds = get(options, "bounds")?;
        let bounds = ["x", "y"].map(|key| {
            let bounds = get(&bounds, key).ok()?;
            Some(Bounds {
                min: number(&bounds, "min")?,
                max: number(&bounds, "max")?,
            })
        });
        let options = CoastOptions {
            bounds,
            at: number(options, "at").map(seconds),
            rate: number(options, "rate"),
            bounce: None,
        };
        let curves = coast::coast(
            |axis, at| self.0.sample(axis_property(axis), at).0,
            [number(velocity, "x"), number(velocity, "y")],
            options,
            |axis| axis_property(axis).threshold(),
        )
        .map_err(range_error)?;
        Ok(curves
            .into_iter()
            .map(|curve| {
                curve
                    .map(ProbeCoast)
                    .map(JsValue::from)
                    .unwrap_or(JsValue::UNDEFINED)
            })
            .collect())
    }

    pub fn stop(&self, keys: &Array) -> Result<(), JsValue> {
        let mut mask = [false; 6];
        for key in keys.iter().filter_map(|key| key.as_string()) {
            if key == "scale" {
                mask[Property::ScaleY.index()] = true;
            }
            mask[property(&key)?.index()] = true;
        }
        self.0.stop(mask, None)
    }

    pub fn dispose(&self) -> Result<(), JsValue> {
        self.0.dispose(false)
    }
}

#[wasm_bindgen]
pub struct ProbeCall {
    engine: MotionEngine,
    call: Call,
}

#[wasm_bindgen]
impl ProbeCall {
    pub fn properties(&self) -> Vec<String> {
        NAMES
            .into_iter()
            .zip(self.call.properties)
            .filter(|(_, has)| *has)
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    pub fn curve(&self, key: &str) -> Result<Option<ProbeTrack>, JsValue> {
        Ok(self.call.tracks[property(key)?.index()]
            .clone()
            .map(ProbeTrack))
    }

    pub fn stop(&self) -> Result<(), JsValue> {
        self.engine
            .stop(self.call.properties, Some(self.call.owner))
    }
}

#[wasm_bindgen]
pub struct ProbeTrack(Track);

#[wasm_bindgen]
impl ProbeTrack {
    pub fn duration(&self) -> f64 {
        self.0.duration()
    }
    pub fn at(&self, time: f64) -> f64 {
        self.0.sample(self.0.origin() + time, false).0
    }
    pub fn velocity(&self, time: f64) -> f64 {
        self.0.sample(self.0.origin() + time, false).1
    }
}

#[wasm_bindgen]
pub struct ProbeCoast(Coast);

#[wasm_bindgen]
impl ProbeCoast {
    pub fn duration(&self) -> f64 {
        self.0.duration
    }
    pub fn at(&self, time: f64) -> f64 {
        self.0.sample(time).0
    }
    pub fn velocity(&self, time: f64) -> f64 {
        self.0.sample(time).1
    }
    pub fn is_transition(&self) -> bool {
        self.0.is_transition()
    }
}

fn seconds(ms: f64) -> f64 {
    ms / 1000.0
}
fn milliseconds(seconds: f64) -> f64 {
    seconds * 1000.0
}

#[wasm_bindgen]
pub fn travel_properties() -> Vec<String> {
    reduced_motion_plan::TRAVEL_PROPERTIES
        .map(|p| name(p).into())
        .into()
}

#[wasm_bindgen]
pub fn reduced_plan(
    input: &JsValue,
    time: f64,
    targets: &JsValue,
    fade: bool,
    role: Option<String>,
) -> Result<Object, JsValue> {
    let role = match role.as_deref() {
        None => None,
        Some("entrance") => Some(CrossfadeRole::Entrance),
        Some("exit") => Some(CrossfadeRole::Exit),
        Some(_) => return Err(TypeError::new("unknown crossfade role").into()),
    };
    let target = values(targets);
    let view = ReducedMotionView {
        values: NAMES.map(|key| number(input, key).unwrap_or(f64::NAN)),
        opacity_heading: number(input, "opacityHeading").unwrap_or(f64::NAN),
        own_opacity: number(input, "ownOpacity").unwrap_or(f64::NAN),
        writes_own_opacity: flag(input, "writesOwnOpacity"),
        borrowed_opacity: number(input, "borrowedOpacity"),
        has_opacity_curve: flag(input, "hasOpacityCurve"),
        resting_opacity: number(input, "restingOpacity").unwrap_or(f64::NAN),
        has_pending_landing: flag(input, "hasPendingLanding"),
        has_waiting_dip: flag(input, "hasWaitingDip"),
    };
    let result = reduced_motion_plan::plan_reduced_motion(&view, target, fade, role);
    let at_once: Array = entries(result.at_once)
        .map(|(key, _)| JsValue::from_str(key))
        .collect();
    let opacity_fade = result
        .opacity_fade
        .map(|fade| {
            let point = |at: f64, value: f64| record([("at", at.into()), ("value", value.into())]);
            Ok::<_, JsValue>(
                Array::of2(
                    point(time, fade.from)?.as_ref(),
                    point(time + milliseconds(fade.duration), fade.to)?.as_ref(),
                )
                .into(),
            )
        })
        .transpose()?
        .unwrap_or(JsValue::NULL);
    let has_fade_in = result
        .landing
        .as_ref()
        .is_some_and(|landing| landing.fade_in.is_some());
    let landing = result
        .landing
        .map(|landing| {
            let values: Array = entries(landing.values)
                .map(|(key, value)| Array::of2(&key.into(), &value))
                .collect();
            let fade_in = landing
                .fade_in
                .map(|fade| {
                    record([
                        ("to", fade.to.into()),
                        ("ms", milliseconds(fade.duration).into()),
                        ("isBorrowed", fade.is_borrowed.into()),
                    ])
                })
                .transpose()?
                .map(JsValue::from)
                .unwrap_or(JsValue::NULL);
            record([
                ("at", (time + milliseconds(landing.delay)).into()),
                ("values", values.into()),
                ("fadeIn", fade_in),
                (
                    "restore",
                    landing.restore.map(JsValue::from).unwrap_or(JsValue::NULL),
                ),
                ("restoreIsBorrowed", landing.restore_is_borrowed.into()),
            ])
        })
        .transpose()?
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL);
    let output = record([
        ("atOnce", at_once.into()),
        ("opacityFade", opacity_fade),
        ("holds", record(entries(result.holds))?.into()),
        ("landing", landing),
    ])?;
    if result.borrowed.is_some() || has_fade_in {
        Reflect::set(
            output.as_ref(),
            &"borrowed".into(),
            &result.borrowed.map(JsValue::from).unwrap_or(JsValue::NULL),
        )?;
    }
    if result.joins {
        Reflect::set(output.as_ref(), &"joins".into(), &JsValue::TRUE)?;
    }
    Ok(output)
}
