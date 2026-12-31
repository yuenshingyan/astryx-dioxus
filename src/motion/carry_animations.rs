//! Adapted from Astryx `motion/carryAnimations.ts`, pin
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.
//!
//! Only the display-reset path is exposed; clone retargeting is not needed by Layer.

#![cfg(target_arch = "wasm32")]

use std::slice::from_ref;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Element;
use web_sys::js_sys::{Array, Function, JSON, Object, Reflect, global};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = String)]
    fn text(value: &JsValue) -> Result<String, JsValue>;

    #[wasm_bindgen(catch, js_name = Number)]
    fn number(value: &JsValue) -> Result<f64, JsValue>;
}

const ORDERED: [&str; 7] = [
    "effect",
    "timeline",
    "rangeStart",
    "rangeEnd",
    "playbackRate",
    "startTime",
    "currentTime",
];

type Values = Vec<(String, JsValue)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimationPlayState {
    Idle,
    Running,
    Paused,
    Finished,
}

impl AnimationPlayState {
    fn read(animation: &JsValue) -> Result<Self, JsValue> {
        match get(animation, "playState")?.as_string().as_deref() {
            Some("idle") => Ok(Self::Idle),
            Some("running") => Ok(Self::Running),
            Some("paused") => Ok(Self::Paused),
            Some("finished") => Ok(Self::Finished),
            _ => Err(JsValue::from_str(
                "Cannot preserve animation: the browser returned an unknown play state",
            )),
        }
    }
}

/// State of one animation before a display reset. The original object retains
/// its own listeners and promises; only its state is given to a replacement.
pub(crate) struct SavedAnimation {
    animation: JsValue,
    name: String,
    target: JsValue,
    pseudo_element: JsValue,
    values: Values,
    effect_values: Values,
    timing: Option<JsValue>,
    keyframes: Option<JsValue>,
    play_state: AnimationPlayState,
    is_persisted: bool,
}

fn get(object: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &name.into())
}

fn write(object: &JsValue, name: &str, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(object, &name.into(), value)? {
        Ok(())
    } else {
        Err(JsValue::from_str(
            "Cannot restore a browser animation member",
        ))
    }
}

fn method(object: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let function = get(object, name)?.dyn_into::<Function>().map_err(|_| {
        JsValue::from_str("Cannot restore animation: required browser method is unavailable")
    })?;
    function.apply(object, &args.iter().cloned().collect::<Array>())
}

fn writable_accessors(object: &JsValue) -> Result<Vec<String>, JsValue> {
    let object_prototype = Object::get_prototype_of(Object::new().as_ref());
    let mut prototype = Object::get_prototype_of(object);
    let mut names = Vec::new();
    while !prototype.is_null() && prototype != object_prototype {
        for key in Object::get_own_property_names(&prototype).iter() {
            let descriptor = Object::get_own_property_descriptor(&prototype, &key);
            if !get(&descriptor, "set")?.is_null_or_undefined()
                && let Some(name) = key.as_string()
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
        prototype = Object::get_prototype_of(prototype.as_ref());
    }
    Ok(names)
}

fn read_values(object: &JsValue) -> Result<Values, JsValue> {
    writable_accessors(object)?
        .into_iter()
        .map(|name| {
            let saved_value = get(object, &name)?;
            Ok((name, saved_value))
        })
        .collect()
}

fn value<'a>(values: &'a Values, name: &str) -> Option<&'a JsValue> {
    values.iter().find(|(key, _)| key == name).map(|(_, v)| v)
}

fn is_instance(value: &JsValue, name: &str) -> Result<bool, JsValue> {
    if !value.is_object() {
        return Ok(false);
    }
    let constructor = get(&global(), name)?;
    if !constructor.is_function() {
        return Ok(false);
    }
    let expected = get(&constructor, "prototype")?;
    let mut prototype = Object::get_prototype_of(value);
    while !prototype.is_null() {
        let prototype_value: &JsValue = prototype.as_ref();
        if prototype_value == &expected {
            return Ok(true);
        }
        prototype = Object::get_prototype_of(prototype.as_ref());
    }
    Ok(false)
}

fn content_of(value: &JsValue) -> Result<Option<String>, JsValue> {
    if is_instance(value, "CSSNumericValue")? {
        return Ok(Some(text(value)?));
    }
    if value.is_object()
        && Object::get_prototype_of(value) == Object::get_prototype_of(Object::new().as_ref())
    {
        let mut entries = Vec::new();
        for entry in Object::entries(value.unchecked_ref::<Object>()).iter() {
            let entry = Array::from(&entry);
            let inner = entry.get(1);
            entries.push(format!(
                "{}:{}",
                text(&entry.get(0))?,
                match content_of(&inner)? {
                    Some(content) => content,
                    None => text(&inner)?,
                }
            ));
        }
        return Ok(Some(entries.join(";")));
    }
    Ok(None)
}

fn differs(a: &JsValue, b: &JsValue) -> Result<bool, JsValue> {
    if a == b {
        return Ok(false);
    }
    let content = content_of(a)?;
    Ok(content.is_none() || content != content_of(b)?)
}

fn name(animation: &JsValue) -> Result<String, JsValue> {
    Ok(get(animation, "animationName")?
        .as_string()
        .unwrap_or_default())
}

fn effect_identity(animation: &JsValue) -> Result<(JsValue, JsValue), JsValue> {
    let effect = get(animation, "effect")?;
    if effect.is_null_or_undefined() {
        return Ok((JsValue::NULL, JsValue::NULL));
    }
    let nullable = |value: JsValue| {
        if value.is_null_or_undefined() {
            JsValue::NULL
        } else {
            value
        }
    };
    Ok((
        nullable(get(&effect, "target")?),
        nullable(get(&effect, "pseudoElement")?),
    ))
}

/// Read every writable accessor, effect timing, and keyframe of an animation.
pub(crate) fn save_animation(animation: &JsValue) -> Result<SavedAnimation, JsValue> {
    let effect = get(animation, "effect")?;
    let has_effect = !effect.is_null_or_undefined();
    let (target, pseudo_element) = effect_identity(animation)?;
    Ok(SavedAnimation {
        animation: animation.clone(),
        name: name(animation)?,
        target,
        pseudo_element,
        values: read_values(animation)?,
        effect_values: if has_effect {
            read_values(&effect)?
        } else {
            Vec::new()
        },
        timing: if has_effect {
            Some(method(&effect, "getTiming", &[])?)
        } else {
            None
        },
        keyframes: if has_effect {
            Some(method(&effect, "getKeyframes", &[])?)
        } else {
            None
        },
        play_state: AnimationPlayState::read(animation)?,
        is_persisted: get(animation, "replaceState")? == JsValue::from_str("persisted"),
    })
}

fn restore_effect(next: &JsValue, saved: &SavedAnimation) -> Result<(), JsValue> {
    for name in writable_accessors(next)? {
        if let Some(saved_value) = value(&saved.effect_values, &name)
            && differs(saved_value, &get(next, &name)?)?
        {
            write(next, &name, saved_value)?;
        }
    }
    if let Some(saved_timing) = &saved.timing {
        let timing = method(next, "getTiming", &[])?;
        let changed = Object::new();
        for entry in Object::entries(saved_timing.unchecked_ref::<Object>()).iter() {
            let entry = Array::from(&entry);
            let key = entry.get(0);
            let saved_value = entry.get(1);
            if differs(&saved_value, &Reflect::get(&timing, &key)?)? {
                Reflect::set(&changed, &key, &saved_value)?;
            }
        }
        if Object::keys(&changed).length() > 0 {
            method(next, "updateTiming", &[changed.into()])?;
        }
    }
    if let Some(keyframes) = &saved.keyframes
        && JSON::stringify(keyframes)? != JSON::stringify(&method(next, "getKeyframes", &[])?)?
    {
        method(next, "setKeyframes", from_ref(keyframes))?;
    }
    Ok(())
}

fn take_start(next: &JsValue, original: &JsValue) -> Result<(), JsValue> {
    let start = get(original, "startTime")?;
    if !start.is_null_or_undefined() && AnimationPlayState::read(next)? != AnimationPlayState::Idle
    {
        write(next, "startTime", &start)?;
    }
    Ok(())
}

fn follow_start(next: &JsValue, original: &JsValue) -> Result<(), JsValue> {
    if !get(original, "startTime")?.is_null_or_undefined() {
        return take_start(next, original);
    }
    let ready = get(original, "ready")?;
    let next = next.clone();
    let original = original.clone();
    // Both promise branches are observed. No timer or mounted component is
    // retained: the callback follows the original animation's pending play.
    let take: Closure<dyn FnMut() -> Result<(), JsValue>> =
        Closure::once(move || take_start(&next, &original));
    let ignore: Closure<dyn FnMut()> = Closure::once(|| {});
    method(
        &ready,
        "then",
        &[take.into_js_value(), ignore.into_js_value()],
    )?;
    Ok(())
}

fn restore(next: &JsValue, saved: &SavedAnimation) -> Result<(), JsValue> {
    let effect = get(next, "effect")?;
    if !effect.is_null_or_undefined() {
        restore_effect(&effect, saved)?;
    }
    for name in ["timeline", "rangeStart", "rangeEnd"] {
        if let Some(saved_value) = value(&saved.values, name)
            && differs(saved_value, &get(next, name)?)?
        {
            write(next, name, saved_value)?;
        }
    }
    for name in writable_accessors(next)? {
        if !ORDERED.contains(&name.as_str())
            && let Some(saved_value) = value(&saved.values, &name)
            && differs(saved_value, &get(next, &name)?)?
        {
            write(next, &name, saved_value)?;
        }
    }
    if saved.is_persisted && get(next, "replaceState")? != JsValue::from_str("persisted") {
        method(next, "persist", &[])?;
    }
    if let Some(rate) = value(&saved.values, "playbackRate")
        && rate.as_f64().is_some()
        && *rate != get(next, "playbackRate")?
    {
        write(next, "playbackRate", rate)?;
    }
    let is_paused = saved.play_state == AnimationPlayState::Paused;
    let is_next_paused = AnimationPlayState::read(next)? == AnimationPlayState::Paused;
    if is_paused && !is_next_paused {
        method(next, "pause", &[])?;
    } else if !is_paused && is_next_paused {
        method(next, "play", &[])?;
    }
    if saved.play_state == AnimationPlayState::Finished {
        method(next, "finish", &[])?;
    } else if let Some(start) =
        value(&saved.values, "startTime").filter(|v| !v.is_null_or_undefined())
    {
        write(next, "startTime", start)?;
    } else if let Some(time) =
        value(&saved.values, "currentTime").filter(|v| !v.is_null_or_undefined())
    {
        write(next, "currentTime", time)?;
        if saved.play_state == AnimationPlayState::Running {
            follow_start(next, &saved.animation)?;
        }
    }
    Ok(())
}

fn resume_transition(saved: &SavedAnimation) -> Result<(), JsValue> {
    if saved.target.is_null_or_undefined() {
        return Ok(());
    }
    let Some(keyframes) = &saved.keyframes else {
        return Ok(());
    };
    let options = Object::new();
    if !saved.pseudo_element.is_null_or_undefined() {
        write(options.as_ref(), "pseudoElement", &saved.pseudo_element)?;
    }
    let replacement = method(
        &saved.target,
        "animate",
        &[keyframes.clone(), options.into()],
    )?;
    restore(&replacement, saved)
}

fn finish_if_it_ends(animation: &JsValue) -> Result<(), JsValue> {
    let effect = get(animation, "effect")?;
    if effect.is_null_or_undefined() {
        return Ok(());
    }
    let end = get(&method(&effect, "getComputedTiming", &[])?, "endTime")?;
    if !end.is_null_or_undefined()
        && number(&end)?.is_finite()
        && get(animation, "playbackRate")?.as_f64() != Some(0.0)
    {
        method(animation, "finish", &[])?;
    }
    Ok(())
}

/// Read subtree animations, or `None` when the browser has no animation API.
pub(crate) fn subtree_animations(root: &Element) -> Result<Option<Vec<JsValue>>, JsValue> {
    if !get(root.as_ref(), "getAnimations")?.is_function() {
        return Ok(None);
    }
    let options = Object::new();
    write(options.as_ref(), "subtree", &JsValue::TRUE)?;
    Ok(Some(
        Array::from(&method(root.as_ref(), "getAnimations", &[options.into()])?)
            .iter()
            .collect(),
    ))
}

/// Restore recreated CSS animations by target, pseudo-element and name, then
/// name alone. Resume cancelled transitions as script animations. Survivors
/// and script animations are untouched; unmatched finite entrances finish.
pub(crate) fn restore_animations(
    root: &Element,
    saved: &[SavedAnimation],
    survivors: &[JsValue],
) -> Result<(), JsValue> {
    let Some(after) = subtree_animations(root)? else {
        return Ok(());
    };
    let mut cancelled = Vec::new();
    for state in saved {
        if after.contains(&state.animation) {
            continue;
        }
        if is_instance(&state.animation, "CSSTransition")? {
            resume_transition(state)?;
        } else {
            cancelled.push(state);
        }
    }
    let mut unmatched = Vec::new();
    for animation in after {
        if survivors.contains(&animation)
            || !(is_instance(&animation, "CSSAnimation")?
                || is_instance(&animation, "CSSTransition")?)
        {
            continue;
        }
        let animation_name = name(&animation)?;
        let (target, pseudo) = effect_identity(&animation)?;
        if let Some(index) = cancelled.iter().position(|state| {
            state.name == animation_name && state.target == target && state.pseudo_element == pseudo
        }) {
            restore(&animation, cancelled.remove(index))?;
        } else {
            unmatched.push(animation);
        }
    }
    for animation in unmatched {
        let animation_name = name(&animation)?;
        if let Some(index) = cancelled
            .iter()
            .position(|state| state.name == animation_name)
        {
            restore(&animation, cancelled.remove(index))?;
        } else {
            finish_if_it_ends(&animation)?;
        }
    }
    Ok(())
}
