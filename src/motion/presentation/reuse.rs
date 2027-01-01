//! Task-local curve samples and parsed keyframes, never animation clocks.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::HtmlElement;
use web_sys::js_sys::{Array, Function, Object, Reflect, Symbol, global};

use super::{Model, PaintChannel, Track, field, method};
use crate::motion::animator::SharedCurve;

thread_local! {
    static TASK_BAKES: RefCell<Option<Rc<RefCell<TaskBakes>>>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct TaskBakes {
    times: Vec<(Vec<KeyPart>, Vec<f64>)>,
    frames: Vec<BakedFrames>,
}

#[derive(Clone)]
enum KeyPart {
    Number(f64),
    Curve(SharedCurve),
}

impl PartialEq for KeyPart {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => {
                a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
            }
            (Self::Curve(a), Self::Curve(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

fn bakes_of_task() -> Option<Rc<RefCell<TaskBakes>>> {
    TASK_BAKES.with_borrow_mut(|slot| {
        if let Some(bakes) = slot {
            return Some(bakes.clone());
        }
        let bakes = Rc::new(RefCell::new(TaskBakes::default()));
        let pending = bakes.clone();
        let clear = Closure::once(move || {
            TASK_BAKES.with_borrow_mut(|slot| {
                if slot
                    .as_ref()
                    .is_some_and(|active| Rc::ptr_eq(active, &pending))
                {
                    *slot = None;
                }
            });
        });
        let realm = global();
        // If scheduling is unavailable, do not retain a cache past this task.
        method(&realm, "queueMicrotask")
            .and_then(|queue| queue.call1(&realm, clear.as_ref()))
            .ok()?;
        let _ = clear.into_js_value();
        *slot = Some(bakes.clone());
        Some(bakes)
    })
}

pub(super) struct BakeKey(Vec<KeyPart>);

pub(super) fn task_bake_key(
    channel: PaintChannel,
    model: &Model,
    from: f64,
    end: f64,
    dpr: f64,
) -> Option<BakeKey> {
    let mut key = vec![
        KeyPart::Number(channel as u8 as f64),
        KeyPart::Number(end - from),
        KeyPart::Number(1.0 / dpr),
    ];
    for &property in channel.properties() {
        key.push(KeyPart::Number(property.index() as f64));
        match model.tracks[property.index()].as_ref() {
            Some(track) if track.is_jump() => return None,
            Some(track) if track.end() > from => {
                key.push(KeyPart::Curve(track.shared_curve()?));
                key.push(KeyPart::Number(track.origin() - from));
                key.push(KeyPart::Number(track.duration()));
            }
            _ => key.push(KeyPart::Number(model.presented_value(property, from))),
        }
    }
    Some(BakeKey(key))
}

pub(super) fn shared_sample_times(
    track: &Track,
    from: f64,
    end: f64,
    tolerance: f64,
    sample: impl FnOnce() -> Vec<f64>,
) -> Vec<f64> {
    let Some(curve) = track.shared_curve() else {
        return sample();
    };
    let Some(bakes) = bakes_of_task() else {
        return sample();
    };
    let key = vec![
        KeyPart::Curve(curve),
        KeyPart::Number(track.origin() - from),
        KeyPart::Number(track.duration()),
        KeyPart::Number(end - from),
        KeyPart::Number(tolerance),
    ];
    if let Some((_, times)) = bakes.borrow().times.iter().find(|(known, _)| *known == key) {
        return times.iter().map(|time| time + from).collect();
    }
    let times = sample();
    bakes
        .borrow_mut()
        .times
        .push((key, times.iter().map(|time| time - from).collect()));
    times
}

#[derive(Clone)]
pub(super) struct BakedFrames {
    key: Vec<KeyPart>,
    pub(super) frames: Array,
    effect: JsValue,
}

pub(super) fn baked_frames(key: &BakeKey) -> Option<BakedFrames> {
    bakes_of_task()?
        .borrow()
        .frames
        .iter()
        .find(|bake| bake.key == key.0)
        .cloned()
}

pub(super) fn remember_frames(key: BakeKey, frames: Array, animation: &JsValue) {
    if let Some(bakes) = bakes_of_task() {
        let effect = Reflect::get(animation, &"effect".into()).unwrap_or(JsValue::UNDEFINED);
        bakes.borrow_mut().frames.push(BakedFrames {
            key: key.0,
            frames,
            effect,
        });
    }
}

impl BakedFrames {
    pub(super) fn copy_animation(&self, element: &HtmlElement) -> Result<Option<JsValue>, JsValue> {
        let realm = global();
        let constructor = |name: &str| {
            Reflect::get(&realm, &name.into())
                .ok()?
                .dyn_into::<Function>()
                .ok()
        };
        let (Some(effect_constructor), Some(animation_constructor)) =
            (constructor("KeyframeEffect"), constructor("Animation"))
        else {
            return Ok(None);
        };
        let is_instance = Reflect::get(&effect_constructor, &Symbol::has_instance())?
            .dyn_into::<Function>()?
            .call1(&effect_constructor, &self.effect)?
            .as_bool()
            .unwrap_or(false);
        if !is_instance {
            return Ok(None);
        }
        let args = Array::new();
        args.push(&self.effect);
        let copy = Reflect::construct(&effect_constructor, &args)?;
        field(&Object::from(copy.clone()), "target", element)?;
        let args = Array::new();
        args.push(&copy);
        let document = element
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Cannot copy animation without an owner document"))?;
        args.push(&Reflect::get(&document, &"timeline".into())?);
        let animation = Reflect::construct(&animation_constructor, &args)?;
        method(&animation, "play")?.call0(&animation)?;
        Ok(Some(animation))
    }
}
