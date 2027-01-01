use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::futures::spawn_local;
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Event, EventTarget};

pub(super) fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn set(target: &JsValue, key: &str, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(target, &key.into(), value)? {
        Ok(())
    } else {
        Err(JsValue::UNDEFINED)
    }
}

pub(super) fn call(target: &JsValue, key: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let method: Function = get(target, key).dyn_into()?;
    method.apply(target, &args.iter().collect::<Array>())
}

pub(super) fn construct(constructor: &Function, args: &[JsValue]) -> Result<JsValue, JsValue> {
    Reflect::construct(constructor, &args.iter().collect::<Array>())
}

// Browser-originated notifications should reach callers after native event dispatch.
pub(super) fn after_event(task: impl FnOnce() + 'static) {
    spawn_local(async move { task() });
}

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn new(
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Result<Self, JsValue> {
        let callback: Closure<dyn Fn(Event)> = Closure::own_aborting(callback);
        let options = Object::new();
        set(options.as_ref(), "passive", &is_passive.into())?;
        call(
            target.as_ref(),
            "addEventListener",
            &[name.into(), callback.as_js_value().clone(), options.into()],
        )?;
        Ok(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.name, self.callback.as_ref().unchecked_ref());
    }
}
