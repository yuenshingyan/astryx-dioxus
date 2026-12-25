//! Fixture bindings only; motion and reduction run in the source owners.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::HtmlElement;
use web_sys::js_sys::{
    Array, Function, Map, Object, Promise, RangeError, Reflect, TypeError, WeakMap,
};

use self::foundation::mount_namespaces;

use crate::motion::animator::browser::{
    Call, CallOptions, Curves, EngineOptions, Motion, MotionEngine, PROMOTION_LINGER_MS,
    PropertyMask, StartMode,
};
use crate::motion::animator::{PROPERTY_COUNT, PartialValues, PlayCurve, Property, Track};
use crate::motion::presentation::custom::{Companion, CustomChannel, CustomProperty, CustomSyntax};
use crate::motion::presentation::{END_HOLD_MS, is_identity_text, now};
use crate::motion::reduced_motion_plan::{CrossfadeRole, Reduction};
use crate::motion::uikit::springs::springs;
use crate::private_attributes::reduced_motion::set_root_reduced_motion_mark;

#[path = "probe/foundation.rs"]
mod foundation;

const PROBE: &str = "__motionFoundation";
const NAMES: [&str; PROPERTY_COUNT] = ["x", "y", "rotate", "scaleX", "scaleY", "opacity"];

thread_local! {
    static ENGINES: RefCell<Vec<MotionEngine>> = const { RefCell::new(Vec::new()) };
    static SHARED: RefCell<WeakMap> = RefCell::new(WeakMap::new());
}

type JsResult = Result<JsValue, JsValue>;

pub(super) fn mount_motion_foundation() -> Result<(), JsValue> {
    cleanup_motion_foundation();
    let Some(window) = web_sys::window() else {
        return Ok(());
    };
    let probe = Object::new();
    let create = Closure::<dyn FnMut(JsValue, JsValue) -> JsResult>::own_aborting(create_engine)
        .into_js_value();
    set(&probe, "create", &create)?;
    set(&probe, "createMotionEngine", &create)?;
    let shared = Closure::<dyn FnMut(Object, JsValue) -> JsResult>::own_aborting(shared_engine);
    set(&probe, "animatorFor", &shared.into_js_value())?;
    let clock = Closure::<dyn FnMut() -> f64>::own_aborting(|| now(None) * 1000.0);
    set(&probe, "motionNow", &clock.into_js_value())?;
    let identity = Closure::<dyn FnMut(String, String) -> bool>::own_aborting(
        |channel: String, text: String| is_identity_text(&channel, &text),
    );
    set(&probe, "isIdentityText", &identity.into_js_value())?;
    for (name, query) in [
        (
            "defaultPrefersReducedMotion",
            "(prefers-reduced-motion: reduce)",
        ),
        ("defaultIsCoarsePointer", "(pointer: coarse)"),
    ] {
        let matches = Closure::<dyn FnMut() -> bool>::own_aborting(move || {
            web_sys::window()
                .and_then(|window| window.match_media(query).ok().flatten())
                .is_some_and(|query| query.matches())
        });
        set(&probe, name, &matches.into_js_value())?;
    }
    let cleanup = Closure::<dyn FnMut()>::own_aborting(cleanup_motion_foundation);
    set(&probe, "cleanup", &cleanup.into_js_value())?;
    let reduction = Object::new();
    let root = Closure::<dyn FnMut(web_sys::Element, bool) -> Result<(), JsValue>>::own_aborting(
        set_root_reduced_motion_mark_owned,
    );
    set(
        &reduction,
        "setRootReducedMotionMark",
        &root.into_js_value(),
    )?;
    set(&probe, "reduction", &reduction)?;
    let thresholds = Object::new();
    for (name, property) in NAMES.into_iter().zip(Property::ALL) {
        set(&thresholds, name, &property.threshold().into())?;
    }
    set(&probe, "SETTLE_THRESHOLD", &Object::freeze(&thresholds))?;
    set(&probe, "END_HOLD_MS", &END_HOLD_MS.into())?;
    set(&probe, "PROMOTION_LINGER_MS", &PROMOTION_LINGER_MS.into())?;
    let springs = springs().map_err(|error| TypeError::new(&error.to_string()))?;
    set(&probe, "springs", &springs)?;
    mount_namespaces(&probe)?;
    Reflect::set(&window, &PROBE.into(), &probe).map(|_| ())
}

fn set_root_reduced_motion_mark_owned(
    root: web_sys::Element,
    is_marked: bool,
) -> Result<(), JsValue> {
    set_root_reduced_motion_mark(&root, is_marked)
}

pub(super) fn cleanup_motion_foundation() {
    SHARED.with_borrow_mut(|shared| *shared = WeakMap::new());
    let engines = ENGINES.with_borrow_mut(std::mem::take);
    for engine in engines {
        let _ = engine.dispose(false);
    }
    if let Some(window) = web_sys::window() {
        let _ = Reflect::delete_property(window.unchecked_ref::<Object>(), &PROBE.into());
    }
}

fn shared_engine(element: Object, config: JsValue) -> JsResult {
    let key = field(&config, "pseudoElement")
        .as_string()
        .unwrap_or_default();
    let key = JsValue::from_str(&key);
    let map: Map = SHARED
        .with_borrow(|shared| shared.get(&element))
        .dyn_into()
        .unwrap_or_default();
    let current = map.get(&key);
    if !current.is_undefined() {
        return Ok(current);
    }
    let engine = create_engine(element.clone().into(), config)?;
    map.set(&key, &engine);
    SHARED.with_borrow(|shared| {
        shared.set(&element, map.as_ref());
    });
    Ok(engine)
}

fn create_engine(element: JsValue, config: JsValue) -> JsResult {
    let element = element.dyn_into::<HtmlElement>().ok();
    let clock = field(&config, "now")
        .dyn_into::<Function>()
        .ok()
        .map(|clock| {
            let read = move || {
                clock
                    .call0(&JsValue::UNDEFINED)
                    .ok()
                    .and_then(|time| time.as_f64())
                    .unwrap_or(f64::NAN)
                    / 1000.0
            };
            Rc::new(read) as Rc<dyn Fn() -> f64>
        });
    let engine = MotionEngine::new(
        element.as_ref(),
        EngineOptions {
            initial: values(&field(&config, "initial")),
            base: values(&field(&config, "base")),
            pseudo: field(&config, "pseudoElement").as_string(),
            clock,
            request_frame: field(&config, "requestFrame").dyn_into::<Function>().ok(),
            custom: custom_channel(&field(&config, "customProperty"))?.map(Rc::new),
        },
    )?;
    let result = engine_object(&engine)?;
    ENGINES.with_borrow_mut(|engines| engines.push(engine));
    Ok(result.into())
}

fn engine_object(engine: &MotionEngine) -> Result<Object, JsValue> {
    let object = Object::new();
    let descriptor = Object::new();
    let element = {
        let engine = engine.clone();
        Closure::<dyn FnMut() -> JsValue>::own_aborting(move || {
            engine.element().map_or(JsValue::NULL, Into::into)
        })
    };
    set(&descriptor, "get", &element.into_js_value())?;
    set(&descriptor, "enumerable", &JsValue::TRUE)?;
    Reflect::define_property(&object, &JsValue::from_str("element"), &descriptor)?;
    bind_read(&object, "get", engine, false)?;
    bind_read(&object, "getVelocity", engine, true)?;
    let update = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue, JsValue) -> Result<(), JsValue>>::own_aborting(
            move |target: JsValue, config: JsValue| {
                engine.set(
                    values(&target),
                    field(&config, "promote").as_bool() != Some(false),
                )
            },
        )
    };
    set(&object, "set", &update.into_js_value())?;
    let animate = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue, JsValue, JsValue) -> JsResult>::own_aborting(
            move |target, transition, config| animate(&engine, target, &transition, &config, None),
        )
    };
    set(&object, "animate", &animate.into_js_value())?;
    for (name, is_decay) in [("play", false), ("decay", true)] {
        let engine = engine.clone();
        let play = Closure::<dyn FnMut(JsValue, JsValue) -> JsResult>::own_aborting(
            move |curves: JsValue, config: JsValue| {
                let curves = play_curves(&curves)?;
                motion_call(
                    &engine,
                    Motion::Play { curves, is_decay },
                    options(&config),
                    None,
                )
            },
        );
        set(&object, name, &play.into_js_value())?;
    }
    let stop = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue) -> Result<(), JsValue>>::own_aborting(move |list: JsValue| {
            engine.stop(properties(&list), None)
        })
    };
    set(&object, "stop", &stop.into_js_value())?;
    let rebase = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue, JsValue) -> Result<(), JsValue>>::own_aborting(
            move |deltas: JsValue, config: JsValue| {
                engine.rebase(
                    values(&deltas),
                    values(&field(&config, "towards")),
                    time(&config, "at"),
                )
            },
        )
    };
    set(&object, "rebase", &rebase.into_js_value())?;
    let attach = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue) -> Result<(), JsValue>>::own_aborting(
            move |element: JsValue| engine.attach(element.dyn_into::<HtmlElement>().ok().as_ref()),
        )
    };
    set(&object, "attach", &attach.into_js_value())?;
    let at_rest = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue) -> JsResult>::own_aborting(move |list: JsValue| {
            let (promise, resolve, _) = promise_capability();
            engine.at_rest(
                properties(&list),
                Box::new(move || {
                    let _ = resolve.call0(&JsValue::UNDEFINED);
                }),
            )?;
            Ok(promise.into())
        })
    };
    set(&object, "atRest", &at_rest.into_js_value())?;
    let policy = {
        let engine = engine.clone();
        Closure::<dyn FnMut() -> JsValue>::own_aborting(move || {
            JsValue::from_str(match engine.reduced_motion() {
                Reduction::Off => "off",
                Reduction::Instant => "instant",
                Reduction::CrossFade => "crossfade",
            })
        })
    };
    set(&object, "reducedMotion", &policy.into_js_value())?;
    let dispose = {
        let engine = engine.clone();
        Closure::<dyn FnMut() -> Result<(), JsValue>>::own_aborting(move || engine.dispose(false))
    };
    set(&object, "dispose", &dispose.into_js_value())?;
    Ok(object)
}

fn animate(
    engine: &MotionEngine,
    target: JsValue,
    transition: &JsValue,
    config: &JsValue,
    fallback: Option<JsValue>,
) -> JsResult {
    let spring = field(transition, "spring");
    let spring = if spring.is_null_or_undefined() {
        fallback.ok_or_else(|| TypeError::new("animator: a spring is required"))?
    } else {
        spring
    };
    motion_call(
        engine,
        Motion::Animate {
            targets: values(&target),
            velocities: values(&field(transition, "velocity")),
            spring: Some(spring.clone()),
        },
        options(config),
        Some(spring),
    )
}

fn motion_call(
    engine: &MotionEngine,
    motion: Motion,
    config: CallOptions,
    spring: Option<JsValue>,
) -> JsResult {
    let (started, resolve_start, _) = promise_capability();
    let (finished, resolve_finish, reject) = promise_capability();
    let call = engine.start(
        motion,
        config,
        Box::new(move |time| {
            let _ = resolve_start.call1(&JsValue::UNDEFINED, &(time * 1000.0).into());
        }),
        Box::new(move |result| {
            let _ = match result {
                Ok(success) => resolve_finish.call1(&JsValue::UNDEFINED, &success.into()),
                Err(error) => reject.call1(&JsValue::UNDEFINED, &error),
            };
        }),
    )?;
    handle_object(engine, call, started, finished, spring).map(Into::into)
}

fn handle_object(
    engine: &MotionEngine,
    call: Call,
    started: Promise,
    finished: Promise,
    spring: Option<JsValue>,
) -> Result<Object, JsValue> {
    let object = Object::new();
    let affected = Array::new();
    for (name, selected) in NAMES.into_iter().zip(call.properties) {
        if selected {
            affected.push(&name.into());
        }
    }
    set(
        &object,
        "properties",
        &Object::freeze(affected.unchecked_ref::<Object>()),
    )?;
    set(&object, "started", &started)?;
    set(&object, "finished", &finished)?;
    bind_read(&object, "value", engine, false)?;
    bind_read(&object, "velocity", engine, true)?;
    let stop = {
        let engine = engine.clone();
        let owner = call.owner;
        let properties = call.properties;
        Closure::<dyn FnMut() -> Result<(), JsValue>>::own_aborting(move || {
            engine.stop(properties, Some(owner))
        })
    };
    set(&object, "stop", &stop.into_js_value())?;
    let curve = Closure::<dyn FnMut(JsValue) -> JsResult>::own_aborting(move |key: JsValue| {
        let Some(track) = property(&key).and_then(|property| call.tracks[property.index()].clone())
        else {
            return Ok(JsValue::NULL);
        };
        track_object(track).map(Into::into)
    });
    set(&object, "curve", &curve.into_js_value())?;
    let retarget = {
        let engine = engine.clone();
        Closure::<dyn FnMut(JsValue, JsValue, JsValue) -> JsResult>::own_aborting(
            move |target, transition, config| {
                animate(&engine, target, &transition, &config, spring.clone())
            },
        )
    };
    set(&object, "retarget", &retarget.into_js_value())?;
    Ok(object)
}

fn track_object(track: Track) -> Result<Object, JsValue> {
    let object = Object::new();
    set(&object, "duration", &track.duration().into())?;
    for (name, is_velocity) in [("at", false), ("velocity", true)] {
        let track = track.clone();
        let read = Closure::<dyn FnMut(f64) -> f64>::own_aborting(move |elapsed: f64| {
            let (value, velocity) = track.sample(track.origin() + elapsed.max(0.0), false);
            if is_velocity { velocity } else { value }
        });
        set(&object, name, &read.into_js_value())?;
    }
    Ok(object)
}

fn bind_read(
    object: &Object,
    name: &str,
    engine: &MotionEngine,
    is_velocity: bool,
) -> Result<(), JsValue> {
    let engine = engine.clone();
    let read = Closure::<dyn FnMut(JsValue, JsValue) -> JsValue>::own_aborting(
        move |key: JsValue, at: JsValue| {
            property(&key).map_or(JsValue::UNDEFINED, |property| {
                let (value, velocity) = engine.sample(property, at.as_f64().map(|ms| ms / 1000.0));
                JsValue::from_f64(if is_velocity { velocity } else { value })
            })
        },
    );
    set(object, name, &read.into_js_value())
}

fn play_curves(source: &JsValue) -> Result<Curves, JsValue> {
    let scale = field(source, "scale");
    let mut curves = Curves::default();
    for (name, property) in NAMES.into_iter().zip(Property::ALL) {
        let mut curve = field(source, name);
        if curve.is_null_or_undefined() && matches!(property, Property::ScaleX | Property::ScaleY) {
            curve = scale.clone();
        }
        if curve.is_null_or_undefined() {
            continue;
        }
        let duration = number(&curve, "duration");
        let at = field(&curve, "at").dyn_into::<Function>()?;
        let velocity = field(&curve, "velocity").dyn_into::<Function>()?;
        let is_transition = field(&curve, "isTransition").as_bool() == Some(true);
        let mut play = PlayCurve::new(duration, move |elapsed| {
            let at_time = JsValue::from_f64(elapsed);
            let read = |function: &Function| {
                function
                    .call1(&curve, &at_time)
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN)
            };
            (read(&at), read(&velocity))
        })
        .map_err(|_| {
            RangeError::new(&format!(
                "animator: a curve needs a finite duration ≥ 0 (got {duration})"
            ))
        })?;
        play.is_transition = is_transition;
        curves[property.index()] = Some(play);
    }
    Ok(curves)
}

fn properties(list: &JsValue) -> PropertyMask {
    if list.is_null_or_undefined() {
        return [true; PROPERTY_COUNT];
    }
    let mut result = [false; PROPERTY_COUNT];
    for key in Array::from(list).iter() {
        if key.as_string().as_deref() == Some("scale") {
            result[Property::ScaleY.index()] = true;
        }
        if let Some(property) = property(&key) {
            result[property.index()] = true;
        }
    }
    result
}

fn property(key: &JsValue) -> Option<Property> {
    let key = key.as_string()?;
    if key == "scale" {
        return Some(Property::ScaleX);
    }
    NAMES
        .iter()
        .position(|name| *name == key)
        .map(|idx| Property::ALL[idx])
}

fn values(source: &JsValue) -> PartialValues {
    let scale = number(source, "scale");
    NAMES.map(|name| {
        let value = number(source, name);
        if value.is_finite() {
            Some(value)
        } else if matches!(name, "scaleX" | "scaleY") && scale.is_finite() {
            Some(scale)
        } else {
            None
        }
    })
}

fn options(source: &JsValue) -> CallOptions {
    CallOptions {
        at: time(source, "at"),
        is_additive: field(source, "additive").as_bool() == Some(true),
        is_touch_release: field(source, "touchRelease").as_bool() == Some(true),
        start: match field(source, "start").as_string().as_deref() {
            Some("commit") => StartMode::Commit,
            Some("next-frame") => StartMode::NextFrame,
            Some("presented") => StartMode::Presented,
            _ => StartMode::Automatic,
        },
        crossfade_as: match field(source, "crossfadeAs").as_string().as_deref() {
            Some("entrance") => Some(CrossfadeRole::Entrance),
            Some("exit") => Some(CrossfadeRole::Exit),
            _ => None,
        },
    }
}

fn promise_capability() -> (Promise, Function, Function) {
    let mut resolve = Function::default();
    let mut reject = Function::default();
    let promise = Promise::new(&mut |ok, err| {
        resolve = ok;
        reject = err;
    });
    (promise, resolve, reject)
}

fn custom_channel(source: &JsValue) -> Result<Option<CustomChannel>, JsValue> {
    if source.is_null_or_undefined() {
        return Ok(None);
    }
    let property = custom_property(source)?;
    let companion = field(source, "companion");
    let companion = if companion.is_null_or_undefined() {
        None
    } else {
        let property = custom_property(&companion)?;
        let map = field(&companion, "map").dyn_into::<Function>()?;
        Some(Companion {
            property,
            map: Box::new(move |value| {
                map.call1(&JsValue::UNDEFINED, &value.into())
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN)
            }),
        })
    };
    Ok(Some(CustomChannel {
        property,
        companion,
    }))
}

fn custom_property(source: &JsValue) -> Result<CustomProperty, JsValue> {
    let name = field(source, "name")
        .as_string()
        .ok_or_else(|| TypeError::new("animator: a custom property needs a name"))?;
    let syntax = match field(source, "syntax").as_string().as_deref() {
        Some("<number>") => CustomSyntax::Number,
        Some("<length>") => CustomSyntax::Length,
        _ => {
            return Err(TypeError::new(
                "animator: expected <number> or <length> custom property syntax",
            )
            .into());
        }
    };
    Ok(CustomProperty { name, syntax })
}

fn time(source: &JsValue, key: &str) -> Option<f64> {
    field(source, key)
        .as_f64()
        .filter(|time| time.is_finite())
        .map(|ms| ms / 1000.0)
}

fn number(source: &JsValue, key: &str) -> f64 {
    field(source, key).as_f64().unwrap_or(f64::NAN)
}

fn field(source: &JsValue, key: &str) -> JsValue {
    if source.is_object() {
        Reflect::get(source, &key.into()).unwrap_or(JsValue::UNDEFINED)
    } else {
        JsValue::UNDEFINED
    }
}

fn set(object: &Object, name: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(object, &name.into(), value).map(|_| ())
}
