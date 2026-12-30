//! Structural fixture bindings around the private motion owners.

use std::fmt::Display;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Array, Function, Object, RangeError, TypeError};
use web_sys::{Element, HtmlElement, Node};

use super::{JsResult, field, number, set, time, values};
use crate::motion::animator::Property;
use crate::motion::coast::{Bounds, Coast, CoastOptions, Translation, coast};
use crate::motion::decay::{decay_rest_distance, solve_decay};
use crate::motion::presentation::offsets::{
    batch_presented, clear_presented_resolve, presented_elements, presented_offset_of,
    register_presented_offset, resolve_presented, watch_presented_elements,
    write_presented_resolve,
};
use crate::motion::resolve_motion::{
    SpringMove, resolve_motion, resolve_move_timing, resolve_settle_ms, resolve_spring,
};
use crate::motion::role_value::browser::{
    curve_array, format_role_value, spring_description, spring_object,
};
use crate::motion::role_value::{RoleKind, RoleValue, is_motion_role_id, motion_role_variable};
use crate::motion::roles::{
    RegisterOptions, parse_css_easing, parse_motion_role_value, with_roles,
};
use crate::motion::spring::{
    SETTLING_EPSILON, Spring, absolute_velocity, damping_ratio_of, duration_bounce_of,
    natural_frequency, relative_velocity, response_damping_of, response_of, settling_duration,
    solve_spring, solve_spring_toward_ramp, spring_from_duration_bounce, spring_from_physics,
    spring_from_response, spring_from_ui_kit_damping_duration, to_spring,
};
use crate::motion::theme_tempo::theme_tempo;
use crate::motion::uikit::timing::{reduced_motion_cross_fade, timing};

macro_rules! bind {
    ($object:expr, $key:expr, $sig:ty, $body:expr) => {
        set(
            $object,
            $key,
            &Closure::<$sig>::own_aborting($body).into_js_value(),
        )?
    };
}

pub(super) fn mount_namespaces(probe: &Object) -> Result<(), JsValue> {
    set(probe, "spring", spring_namespace()?.as_ref())?;
    set(probe, "decay", decay_namespace()?.as_ref())?;
    set(probe, "coast", coast_namespace()?.as_ref())?;
    set(probe, "presentation", presentation_namespace()?.as_ref())?;
    set(probe, "roles", roles_namespace()?.as_ref())?;
    set(probe, "resolution", resolution_namespace()?.as_ref())?;
    set(probe, "timing", timing().map_err(type_error)?.as_ref())?;
    set(
        probe,
        "reducedMotionCrossFade",
        reduced_motion_cross_fade().map_err(type_error)?.as_ref(),
    )
}

fn spring_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    for (name, convert) in [
        ("springFromResponse", spring_from_response as fn(_, _) -> _),
        ("springFromDurationBounce", spring_from_duration_bounce),
        (
            "springFromUIKitDampingDuration",
            spring_from_ui_kit_damping_duration,
        ),
    ] {
        bind!(
            &object,
            name,
            dyn FnMut(JsValue) -> JsResult,
            move |value: JsValue| {
                let (a, b) = match name {
                    "springFromResponse" => ("response", "dampingRatio"),
                    "springFromUIKitDampingDuration" => ("duration", "dampingRatio"),
                    _ => ("duration", "bounce"),
                };
                spring_values(convert(number(&value, a), number(&value, b)).map_err(range_error)?)
            }
        );
    }
    bind!(
        &object,
        "springFromPhysics",
        dyn FnMut(JsValue) -> JsResult,
        |value: JsValue| {
            spring_values(
                spring_from_physics(
                    field(&value, "mass").as_f64(),
                    number(&value, "stiffness"),
                    number(&value, "damping"),
                    field(&value, "allowOverdamping").is_truthy(),
                )
                .map_err(range_error)?,
            )
        }
    );
    bind!(
        &object,
        "toSpring",
        dyn FnMut(JsValue) -> JsResult,
        |value: JsValue| spring_values(spring_from_input(&value)?)
    );
    for (name, query) in [
        ("naturalFrequency", natural_frequency as fn(Spring) -> f64),
        ("dampingRatioOf", damping_ratio_of),
        ("responseOf", response_of),
    ] {
        bind!(
            &object,
            name,
            dyn FnMut(JsValue) -> JsResult,
            move |value: JsValue| Ok(query(normalized_spring(&value)?).into())
        );
    }
    bind!(
        &object,
        "durationBounceOf",
        dyn FnMut(JsValue) -> JsResult,
        |value: JsValue| {
            let (duration, bounce) = duration_bounce_of(normalized_spring(&value)?);
            record([("duration", duration.into()), ("bounce", bounce.into())]).map(Into::into)
        }
    );
    bind!(
        &object,
        "responseDampingOf",
        dyn FnMut(JsValue) -> JsResult,
        |value: JsValue| {
            let (response, ratio) = response_damping_of(normalized_spring(&value)?);
            record([
                ("response", response.into()),
                ("dampingRatio", ratio.into()),
            ])
            .map(Into::into)
        }
    );
    bind!(
        &object,
        "relativeVelocity",
        dyn FnMut(f64, f64, f64) -> f64,
        relative_velocity
    );
    bind!(
        &object,
        "absoluteVelocity",
        dyn FnMut(f64, f64, f64) -> f64,
        absolute_velocity
    );
    bind!(
        &object,
        "solveSpring",
        dyn FnMut(JsValue, JsValue) -> JsResult,
        |spring: JsValue, release: JsValue| {
            let curve = solve_spring(
                normalized_spring(&spring)?,
                number(&release, "from"),
                number(&release, "to"),
                default_number(&release, "velocity", 0.0),
            );
            let result = record([
                ("spring", spring_values(curve.spring)?),
                ("from", curve.from.into()),
                ("to", curve.to.into()),
                ("initialVelocity", curve.initial_velocity.into()),
            ])?;
            bind!(&result, "value", dyn FnMut(f64) -> f64, move |t| curve
                .value(t));
            bind!(&result, "velocity", dyn FnMut(f64) -> f64, move |t| curve
                .velocity(t));
            bind!(
                &result,
                "settleTime",
                dyn FnMut(f64) -> f64,
                move |epsilon| curve.settle_time(epsilon)
            );
            Ok(result.into())
        }
    );
    bind!(
        &object,
        "solveSpringTowardRamp",
        dyn FnMut(JsValue, JsValue) -> JsResult,
        |spring: JsValue, release: JsValue| {
            let curve = solve_spring_toward_ramp(
                normalized_spring(&spring)?,
                number(&release, "from"),
                number(&release, "target"),
                number(&release, "slope"),
                default_number(&release, "velocity", 0.0),
            );
            let result = record([("lag", curve.lag.into())])?;
            bind!(&result, "value", dyn FnMut(f64) -> f64, move |t| curve
                .value(t));
            bind!(&result, "velocity", dyn FnMut(f64) -> f64, move |t| curve
                .velocity(t));
            Ok(result.into())
        }
    );
    bind!(
        &object,
        "settlingDuration",
        dyn FnMut(JsValue, JsValue) -> JsResult,
        |spring: JsValue, options: JsValue| {
            Ok(settling_duration(
                normalized_spring(&spring)?,
                default_number(&options, "initialVelocity", 0.0),
                default_number(&options, "epsilon", SETTLING_EPSILON),
            )
            .into())
        }
    );
    set(&object, "SETTLING_EPSILON", &SETTLING_EPSILON.into())?;
    Ok(object)
}

fn decay_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    bind!(
        &object,
        "decayRestDistance",
        dyn FnMut(f64, JsValue) -> JsResult,
        |velocity, rate: JsValue| {
            decay_rest_distance(velocity, rate.as_f64().unwrap_or(0.998))
                .map(Into::into)
                .map_err(range_error)
        }
    );
    bind!(
        &object,
        "solveDecay",
        dyn FnMut(JsValue) -> JsResult,
        |config: JsValue| {
            let curve = solve_decay(
                number(&config, "from"),
                number(&config, "velocity"),
                default_number(&config, "rate", 0.998),
            )
            .map_err(range_error)?;
            let result = record([
                ("rest", curve.rest().into()),
                ("rate", curve.rate.into()),
                ("from", curve.from.into()),
                ("initialVelocity", curve.initial_velocity.into()),
            ])?;
            bind!(&result, "value", dyn FnMut(f64) -> f64, move |t| curve
                .value(t));
            bind!(&result, "velocity", dyn FnMut(f64) -> f64, move |t| curve
                .velocity(t));
            bind!(
                &result,
                "settleTime",
                dyn FnMut(f64) -> f64,
                move |threshold| curve.settle_time(threshold)
            );
            bind!(
                &result,
                "timeToSpeed",
                dyn FnMut(f64) -> f64,
                move |speed| curve.time_to_speed(speed)
            );
            bind!(
                &result,
                "timeToReach",
                dyn FnMut(f64) -> JsValue,
                move |value| curve.time_to_reach(value).map_or(JsValue::NULL, Into::into)
            );
            Ok(result.into())
        }
    );
    Ok(object)
}

fn coast_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    bind!(
        &object,
        "coast",
        dyn FnMut(JsValue, JsValue, JsValue) -> JsResult,
        |engine: JsValue, velocities: JsValue, config: JsValue| {
            let velocity = values(&velocities);
            let get = field(&engine, "get").dyn_into::<Function>()?;
            let bounds = field(&config, "bounds");
            let bounce = field(&config, "bounce");
            let element = field(&engine, "element");
            let config = CoastOptions {
                at: time(&config, "at"),
                bounds: ["x", "y"].map(|axis| {
                    let bounds = field(&bounds, axis);
                    if !bounds.is_object() {
                        return None;
                    }
                    Some(Bounds {
                        min: number(&bounds, "min"),
                        max: number(&bounds, "max"),
                    })
                }),
                rate: field(&config, "rate").as_f64(),
                bounce: if bounce.is_null_or_undefined() {
                    None
                } else {
                    Some(resolve_spring(&bounce, || tempo(&element)).map_err(range_error)?)
                },
            };
            let curves = coast(
                |axis, at| {
                    let name = match axis {
                        Translation::X => "x",
                        Translation::Y => "y",
                    };
                    get.call2(
                        &engine,
                        &name.into(),
                        &at.map_or(JsValue::UNDEFINED, |time| (time * 1000.0).into()),
                    )
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN)
                },
                [velocity[Property::X.index()], velocity[Property::Y.index()]],
                config,
                |axis| match axis {
                    Translation::X => Property::X.threshold(),
                    Translation::Y => Property::Y.threshold(),
                },
            )
            .map_err(range_error)?;
            let result = Object::new();
            for (name, curve) in ["x", "y"].into_iter().zip(curves) {
                if let Some(curve) = curve {
                    set(&result, name, coast_curve(curve)?.as_ref())?;
                }
            }
            Ok(result.into())
        }
    );
    Ok(object)
}

fn coast_curve(curve: Coast) -> Result<Object, JsValue> {
    let object = record([("duration", curve.duration.into())])?;
    if curve.is_transition() {
        set(&object, "isTransition", &JsValue::TRUE)?;
    }
    bind!(&object, "at", dyn FnMut(f64) -> f64, move |t| curve
        .sample(t)
        .0);
    bind!(&object, "velocity", dyn FnMut(f64) -> f64, move |t| curve
        .sample(t)
        .1);
    Ok(object)
}

fn presentation_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    bind!(
        &object,
        "batchPresented",
        dyn FnMut(Function) -> Result<(), JsValue>,
        |apply: Function| batch_presented(|| apply.call0(&JsValue::UNDEFINED)).map(|_| ())
    );
    bind!(
        &object,
        "watchPresentedElements",
        dyn FnMut(Function) -> JsValue,
        |listener| {
            let mut watch = Some(watch_presented_elements(listener));
            Closure::<dyn FnMut()>::own_aborting(move || drop(watch.take())).into_js_value()
        }
    );
    bind!(
        &object,
        "registerPresentedOffset",
        dyn FnMut(Element, JsValue) -> JsResult,
        |element: Element, source: JsValue| {
            let offset = field(&source, "offset").dyn_into::<Function>()?;
            let resolve = field(&source, "resolve").dyn_into::<Function>()?;
            let offset_source = source.clone();
            let mut registered = Some(register_presented_offset(
                element,
                move |time| {
                    let point = offset
                        .call1(&offset_source, &time)
                        .unwrap_or(JsValue::UNDEFINED);
                    Array::of2(&field(&point, "x"), &field(&point, "y"))
                },
                move || {
                    let _ = resolve.call0(&source);
                },
            ));
            Ok(
                Closure::<dyn FnMut()>::own_aborting(move || drop(registered.take()))
                    .into_js_value(),
            )
        }
    );
    bind!(
        &object,
        "presentedElements",
        dyn FnMut() -> Array,
        presented_elements
    );
    bind!(
        &object,
        "presentedOffsetOf",
        dyn FnMut(Node, JsValue) -> JsResult,
        |element: Node, time: JsValue| {
            let (x, y) = presented_offset_of(&element, time.as_f64());
            record([("x", x.into()), ("y", y.into())]).map(Into::into)
        }
    );
    bind!(
        &object,
        "writePresentedResolve",
        dyn FnMut(HtmlElement),
        |element| write_presented_resolve(&element)
    );
    bind!(
        &object,
        "clearPresentedResolve",
        dyn FnMut(HtmlElement),
        |element| clear_presented_resolve(&element)
    );
    bind!(&object, "resolvePresented", dyn FnMut(Array), |elements| {
        resolve_presented(&elements)
    });
    Ok(object)
}

fn roles_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    bind!(
        &object,
        "isMotionRoleId",
        dyn FnMut(String) -> bool,
        |id: String| is_motion_role_id(&id)
    );
    bind!(
        &object,
        "motionRoleVariable",
        dyn FnMut(String) -> JsResult,
        |id: String| motion_role_variable(&id)
            .map(Into::into)
            .map_err(type_error)
    );
    bind!(
        &object,
        "motionRoleOf",
        dyn FnMut(JsValue) -> JsValue,
        |value: JsValue| with_roles(|roles| roles.motion_role_of(&value))
            .unwrap_or(JsValue::UNDEFINED)
    );
    bind!(
        &object,
        "motionRoleIn",
        dyn FnMut(JsValue, String) -> JsValue,
        |group: JsValue, key: String| with_roles(|roles| roles.motion_role_in(&group, &key))
            .unwrap_or(JsValue::UNDEFINED)
    );
    bind!(
        &object,
        "motionRole",
        dyn FnMut(String) -> JsValue,
        |id: String| with_roles(|roles| roles.motion_role(&id)).unwrap_or(JsValue::UNDEFINED)
    );
    bind!(&object, "listMotionRoles", dyn FnMut() -> Array, || {
        with_roles(|roles| roles.list_motion_roles())
            .into_iter()
            .collect()
    });
    bind!(
        &object,
        "parseMotionRoleValue",
        dyn FnMut(String, String) -> JsResult,
        |kind: String, text: String| {
            let Some(value) =
                role_kind(&kind).and_then(|kind| parse_motion_role_value(kind, &text))
            else {
                return Ok(JsValue::NULL);
            };
            match value {
                RoleValue::Spring(spring) => spring_object(spring).map(Into::into),
                RoleValue::Duration(ms) => Ok(ms.into()),
                RoleValue::Curve(points) => Ok(curve_array(points).into()),
            }
        }
    );
    bind!(
        &object,
        "parseCssEasing",
        dyn FnMut(String) -> JsValue,
        |text: String| parse_css_easing(&text)
            .map_or(JsValue::NULL, |points| curve_array(points).into())
    );
    bind!(
        &object,
        "formatMotionRoleValue",
        dyn FnMut(String, JsValue) -> JsResult,
        |kind: String, value: JsValue| {
            let kind =
                role_kind(&kind).ok_or_else(|| TypeError::new("unknown motion role kind"))?;
            format_role_value(kind, &value)
                .map(Into::into)
                .map_err(type_error)
        }
    );
    bind!(
        &object,
        "registerSpringRole",
        dyn FnMut(String, Object) -> JsResult,
        |id: String, leaf: Object| {
            with_roles(|roles| roles.register_spring_role(&id, &leaf))
                .map(Into::into)
                .map_err(type_error)
        }
    );
    bind!(
        &object,
        "registerMotionTable",
        dyn FnMut(String, Object, JsValue) -> Result<(), JsValue>,
        |id: String, table: Object, config: JsValue| {
            let roles = strings(&field(&config, "roles"));
            let exclude = strings(&field(&config, "exclude"));
            let rename = field(&config, "rename");
            let rename = rename
                .dyn_into::<Object>()
                .ok()
                .map_or_else(Array::new, |rename| Object::entries(&rename));
            let rename = rename
                .iter()
                .filter_map(|entry| {
                    let entry = entry.dyn_into::<Array>().ok()?;
                    Some((entry.get(0).as_string()?, entry.get(1).as_string()?))
                })
                .collect::<Vec<_>>();
            with_roles(|registry| {
                registry.register_motion_table(
                    &id,
                    &table,
                    &RegisterOptions {
                        roles: &roles.iter().map(String::as_str).collect::<Vec<_>>(),
                        exclude: &exclude.iter().map(String::as_str).collect::<Vec<_>>(),
                        rename: &rename
                            .iter()
                            .map(|(key, value)| (key.as_str(), value.as_str()))
                            .collect::<Vec<_>>(),
                    },
                )
            })
            .map_err(type_error)
        }
    );
    Ok(object)
}

fn resolution_namespace() -> Result<Object, JsValue> {
    let object = Object::new();
    bind!(
        &object,
        "resolveMotion",
        dyn FnMut(JsValue, JsValue, JsValue) -> JsResult,
        |element: JsValue, value: JsValue, key: JsValue| {
            resolve_motion(&value, key.as_string().as_deref(), || tempo(&element))
        }
    );
    bind!(
        &object,
        "resolveSettleMs",
        dyn FnMut(JsValue, JsValue, JsValue) -> JsResult,
        |element: JsValue, spring: JsValue, release: JsValue| {
            let release = release.is_object().then(|| motion(&release));
            let spring = resolve_spring(&spring, || tempo(&element)).map_err(range_error)?;
            let (curve, epsilon) = release.map_or_else(
                || (spring.solve(0.0, 1.0, 0.0), SETTLING_EPSILON),
                |motion| {
                    (
                        spring.solve(motion.from, motion.to, motion.velocity),
                        motion.epsilon,
                    )
                },
            );
            Ok(resolve_settle_ms(curve, epsilon).into())
        }
    );
    bind!(
        &object,
        "resolveMoveTiming",
        dyn FnMut(JsValue, JsValue, JsValue, JsValue) -> JsResult,
        |element: JsValue, spring: JsValue, release: JsValue, done_at: JsValue| {
            let timing = resolve_move_timing(&spring, motion(&release), done_at.as_f64(), || {
                tempo(&element)
            })
            .map_err(range_error)?;
            record([
                ("durationMs", timing.duration_ms.into()),
                ("easing", timing.easing.into()),
            ])
            .map(Into::into)
        }
    );
    Ok(object)
}

fn motion(release: &JsValue) -> SpringMove {
    SpringMove {
        from: number(release, "from"),
        to: number(release, "to"),
        velocity: default_number(release, "velocity", 0.0),
        epsilon: number(release, "epsilon"),
    }
}

fn tempo(element: &JsValue) -> f64 {
    let style = element.dyn_ref::<Element>().and_then(|element| {
        element
            .owner_document()?
            .default_view()?
            .get_computed_style(element)
            .ok()
            .flatten()
    });
    theme_tempo(style.as_ref())
}

fn strings(value: &JsValue) -> Vec<String> {
    if !Array::is_array(value) {
        return Vec::new();
    }
    Array::from(value)
        .iter()
        .filter_map(|value| value.as_string())
        .collect()
}

fn role_kind(kind: &str) -> Option<RoleKind> {
    match kind {
        "spring" => Some(RoleKind::Spring),
        "duration" => Some(RoleKind::Duration),
        "curve" => Some(RoleKind::Curve),
        _ => None,
    }
}

fn spring_values(spring: Spring) -> JsResult {
    record([
        ("mass", spring.mass.into()),
        ("stiffness", spring.stiffness.into()),
        ("damping", spring.damping.into()),
    ])
    .map(Into::into)
}

fn normalized_spring(value: &JsValue) -> Result<Spring, JsValue> {
    if let (Some(mass), Some(stiffness), Some(damping)) = (
        field(value, "mass").as_f64(),
        field(value, "stiffness").as_f64(),
        field(value, "damping").as_f64(),
    ) {
        return Ok(Spring {
            mass,
            stiffness,
            damping,
        });
    }
    spring_from_input(value)
}

fn spring_from_input(value: &JsValue) -> Result<Spring, JsValue> {
    let description =
        spring_description(value).ok_or_else(|| TypeError::new("expected a spring description"))?;
    to_spring(description).map_err(range_error)
}

fn default_number(value: &JsValue, key: &str, fallback: f64) -> f64 {
    field(value, key).as_f64().unwrap_or(fallback)
}

fn range_error(error: impl Display) -> JsValue {
    RangeError::new(&error.to_string()).into()
}

fn type_error(error: impl Display) -> JsValue {
    TypeError::new(&error.to_string()).into()
}

fn record<const N: usize>(entries: [(&str, JsValue); N]) -> Result<Object, JsValue> {
    let object = Object::new();
    for (key, value) in entries {
        set(&object, key, &value)?;
    }
    Ok(object)
}
