//! Meta Astryx `utils/inputStream.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

mod adapter;
mod channel;
mod native;
mod policy;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Map, Object, Reflect, WeakMap, global};
use web_sys::{Event, Window};

use super::shared_realm::{realm_value, shared_key};

pub(crate) use self::adapter::{InputListenerOptions, listen_input};
pub(crate) use self::channel::{InputSubscriptionOptions, subscribe_input};
pub(crate) use self::native::InputAbortSignal;
pub(crate) use self::policy::{InputClaim, InputPoint};
use self::policy::{PressUpdate, press_update};

type WindowValues = WeakMap<Window, JsValue>;

struct Registry {
    object: Object,
    streams: WindowValues,
    last_pointer_types: WindowValues,
    last_mouse_points: WindowValues,
    down_presses: WindowValues,
}

impl Registry {
    fn new() -> Self {
        let streams = WeakMap::new_typed();
        let last_pointer_types = WeakMap::new_typed();
        let last_mouse_points = WeakMap::new_typed();
        let down_presses = WeakMap::new_typed();
        Self {
            object: record([
                ("streams", streams.as_ref()),
                ("lastPointerTypes", last_pointer_types.as_ref()),
                ("lastMousePoints", last_mouse_points.as_ref()),
                ("downPresses", down_presses.as_ref()),
            ]),
            streams,
            last_pointer_types,
            last_mouse_points,
            down_presses,
        }
    }

    fn parse(value: JsValue) -> Option<Self> {
        if !value.is_object() {
            return None;
        }
        let table = |name| property(&value, name).dyn_into::<WindowValues>().ok();
        Some(Self {
            streams: table("streams")?,
            last_pointer_types: table("lastPointerTypes")?,
            last_mouse_points: table("lastMousePoints")?,
            down_presses: table("downPresses")?,
            object: value.unchecked_into(),
        })
    }

    fn presses(&self, view: &Window) -> Option<Map> {
        self.down_presses.get_checked(view)?.dyn_into().ok()
    }

    fn record_event(&self, view: &Window, event: &Event) {
        let pointer_type = property(event.as_ref(), "pointerType");
        let Some(name) = pointer_type.as_string().filter(|name| !name.is_empty()) else {
            return;
        };
        self.last_pointer_types.set(view, &pointer_type);
        if name == "mouse" {
            if let Some(point) = point_from_event(event) {
                self.last_mouse_points
                    .set(view, point_value(point).as_ref());
            }
            return;
        }
        let id = property(event.as_ref(), "pointerId");
        if id.as_f64().is_none() {
            return;
        }
        let presses = self.presses(view);
        let is_down = presses.as_ref().is_some_and(|map| map.has(&id));
        match press_update(&name, &event.type_(), point_from_event(event), is_down) {
            PressUpdate::Keep => {}
            PressUpdate::Remove => {
                if let Some(presses) = presses {
                    presses.delete(&id);
                }
            }
            PressUpdate::Set(point) => {
                let presses = presses.unwrap_or_else(|| {
                    let presses = Map::new();
                    self.down_presses.set(view, presses.as_ref());
                    presses
                });
                presses.set(&id, point_value(point).as_ref());
            }
        }
    }
}

impl AsRef<JsValue> for Registry {
    fn as_ref(&self) -> &JsValue {
        self.object.as_ref()
    }
}

thread_local! {
    static REGISTRY: Registry = realm_value(
        &shared_key("input-stream", 1), Registry::new, Registry::parse,
    );
}

/// Last nonempty pointer type on a delivered event. Reads never install listeners.
pub(crate) fn get_last_pointer_type(view: &Window) -> Option<String> {
    REGISTRY.with(|registry| registry.last_pointer_types.get_checked(view)?.as_string())
}

/// Last delivered mouse coordinates, unchanged by touch, pen, or keyboard input.
pub(crate) fn get_last_mouse_point(view: &Window) -> Option<InputPoint> {
    REGISTRY.with(|registry| point_from_value(&registry.last_mouse_points.get_checked(view)?))
}

/// Snapshot of recorded touch/pen presses in insertion order, keyed by pointer ID.
pub(crate) fn get_down_presses(view: &Window) -> Vec<(f64, InputPoint)> {
    REGISTRY.with(|registry| {
        let mut result = Vec::new();
        if let Some(presses) = registry.presses(view) {
            presses.for_each(&mut |point, id: JsValue| {
                if let (Some(id), Some(point)) = (id.as_f64(), point_from_value(&point)) {
                    result.push((id, point));
                }
            });
        }
        result
    })
}

/// An input subscription removed on drop, or earlier by calling `unsubscribe`.
#[must_use = "dropping the subscription removes its listeners"]
pub(crate) struct InputSubscription(Option<Box<dyn FnOnce()>>);

impl InputSubscription {
    fn new(stop: impl FnOnce() + 'static) -> Self {
        Self(Some(Box::new(stop)))
    }

    pub(crate) fn unsubscribe(&mut self) {
        if let Some(stop) = self.0.take() {
            stop();
        }
    }
}

impl Drop for InputSubscription {
    fn drop(&mut self) {
        self.unsubscribe();
    }
}

fn point_from_event(event: &Event) -> Option<InputPoint> {
    Some(InputPoint {
        x: property(event.as_ref(), "clientX").as_f64()?,
        y: property(event.as_ref(), "clientY").as_f64()?,
    })
}

fn point_from_value(value: &JsValue) -> Option<InputPoint> {
    Some(InputPoint {
        x: property(value, "x").as_f64()?,
        y: property(value, "y").as_f64()?,
    })
}

fn point_value(point: InputPoint) -> Object {
    record([("x", &point.x.into()), ("y", &point.y.into())])
}

fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn set_property(value: &JsValue, name: &str, field: &JsValue) {
    let _ = Reflect::set(value, &name.into(), field);
}

fn record<'a>(fields: impl IntoIterator<Item = (&'a str, &'a JsValue)>) -> Object {
    let object = Object::new();
    for (name, field) in fields {
        set_property(object.as_ref(), name, field);
    }
    object
}

fn report_input_error(error: JsValue) {
    let realm = global();
    if let Ok(report) = property(realm.as_ref(), "reportError").dyn_into::<Function>() {
        let _ = report.call1(realm.as_ref(), &error);
    } else if let Ok(queue) = property(realm.as_ref(), "queueMicrotask").dyn_into::<Function>() {
        let task = wasm_bindgen::closure::Closure::once_into_js(move || Err::<(), _>(error));
        let _ = queue.call1(realm.as_ref(), &task);
    }
}
