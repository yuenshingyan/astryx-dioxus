//! Drawn translation offsets used by flat-tree hit testing.

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect, Set};
use web_sys::{Element, HtmlElement, Node};

use crate::utils::flat_tree::parent_across_shadow;
use crate::utils::shared_realm::{realm_value, shared_key};

const RESOLVE_PROPERTY: &str = "--astryx-presented";

struct Registry {
    object: Object,
    sources: Map,
    watchers: Set,
}

impl Registry {
    fn new() -> Self {
        let object = realm_value(
            &shared_key("motion/presentation", 1),
            || {
                let object = Object::new();
                put(&object, "sources", &Map::new());
                put(&object, "watchers", &Set::new(&JsValue::UNDEFINED));
                object
            },
            |value| {
                let object = value.dyn_into::<Object>().ok()?;
                read(&object, "sources").dyn_into::<Map>().ok()?;
                read(&object, "watchers").dyn_into::<Set>().ok()?;
                Some(object)
            },
        );
        Self {
            sources: read(&object, "sources").unchecked_into(),
            watchers: read(&object, "watchers").unchecked_into(),
            object,
        }
    }

    fn batch_depth(&self) -> f64 {
        read(&self.object, "batchDepth")
            .as_f64()
            .unwrap_or_default()
    }

    fn notify(&self) {
        if self.batch_depth() > 0.0 {
            put(&self.object, "isChanged", &JsValue::TRUE);
            return;
        }
        let watchers = Array::from(self.watchers.as_ref());
        for watcher in watchers.iter().map(JsCast::unchecked_into::<Function>) {
            if let Err(error) = watcher.call0(&JsValue::UNDEFINED) {
                if let Some(window) = web_sys::window() {
                    let throw = Closure::once_into_js(move || Err::<(), _>(error));
                    window.queue_microtask(throw.unchecked_ref());
                }
            }
        }
    }
}

struct Batch(Registry);

impl Drop for Batch {
    fn drop(&mut self) {
        let depth = self.0.batch_depth() - 1.0;
        put(&self.0.object, "batchDepth", &depth.into());
        if depth == 0.0 && read(&self.0.object, "isChanged").is_truthy() {
            put(&self.0.object, "isChanged", &JsValue::FALSE);
            self.0.notify();
        }
    }
}

pub(crate) fn batch_presented<T>(apply: impl FnOnce() -> T) -> T {
    let registry = Registry::new();
    put(
        &registry.object,
        "batchDepth",
        &(registry.batch_depth() + 1.0).into(),
    );
    let batch = Batch(registry);
    let result = apply();
    drop(batch);
    result
}

pub(crate) struct WatchPresented(Function);

impl Drop for WatchPresented {
    fn drop(&mut self) {
        Registry::new().watchers.delete(&self.0);
    }
}

pub(crate) fn watch_presented_elements(listener: Function) -> WatchPresented {
    Registry::new().watchers.add(&listener);
    WatchPresented(listener)
}

pub(crate) struct PresentedOffset {
    element: Element,
    source: Object,
}

impl Drop for PresentedOffset {
    fn drop(&mut self) {
        let registry = Registry::new();
        if Object::is(
            &registry.sources.get(self.element.as_ref()),
            self.source.as_ref(),
        ) {
            registry.sources.delete(self.element.as_ref());
            registry.notify();
        }
    }
}

pub(crate) fn register_presented_offset(
    element: Element,
    offset: impl FnMut(JsValue) -> Array + 'static,
    resolve: impl FnMut() + 'static,
) -> PresentedOffset {
    let registry = Registry::new();
    let source = Object::new();
    put(
        &source,
        "offset",
        &Closure::<dyn FnMut(JsValue) -> Array>::own_aborting(offset).into_js_value(),
    );
    put(
        &source,
        "resolve",
        &Closure::<dyn FnMut()>::own_aborting(resolve).into_js_value(),
    );
    registry.sources.set(element.as_ref(), source.as_ref());
    registry.notify();
    PresentedOffset { element, source }
}

pub(crate) fn presented_elements() -> Array {
    Array::from(Registry::new().sources.keys().as_ref())
}

pub(crate) fn presented_offset_of(element: &Node, time: Option<f64>) -> (f64, f64) {
    let registry = Registry::new();
    let mut offset = (0.0, 0.0);
    if registry.sources.size() == 0 {
        return offset;
    }
    let time = time.map_or(JsValue::UNDEFINED, JsValue::from_f64);
    let mut current = Some(element.clone());
    while let Some(node) = current {
        let source = registry.sources.get(node.as_ref());
        if let Some(parts) =
            invoke(&source, "offset", Some(&time)).and_then(|value| value.dyn_into::<Array>().ok())
        {
            offset.0 += parts.get(0).as_f64().unwrap_or_default();
            offset.1 += parts.get(1).as_f64().unwrap_or_default();
        }
        current = parent_across_shadow(&node);
    }
    offset
}

pub(crate) fn resolve_presented(elements: &Array) {
    let registry = Registry::new();
    for element in elements.iter() {
        let source = registry.sources.get(&element);
        invoke(&source, "resolve", None);
    }
}

pub(crate) fn write_presented_resolve(element: &HtmlElement) {
    let style = element.style();
    let count = style
        .get_property_value(RESOLVE_PROPERTY)
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok());
    let count = count.filter(|value| !value.is_nan()).unwrap_or(0.0) + 1.0;
    let _ = style.set_property(RESOLVE_PROPERTY, &count.to_string());
}

pub(crate) fn clear_presented_resolve(element: &HtmlElement) {
    let _ = element.style().remove_property(RESOLVE_PROPERTY);
}

fn read(object: &Object, name: &str) -> JsValue {
    Reflect::get(object, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn put(object: &Object, name: &str, value: &JsValue) {
    let _ = Reflect::set(object, &name.into(), value);
}

fn invoke(source: &JsValue, name: &str, arg: Option<&JsValue>) -> Option<JsValue> {
    if source.is_undefined() {
        return None;
    }
    let function = Reflect::get(source, &name.into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    match arg {
        Some(arg) => function.call1(source, arg),
        None => function.call0(source),
    }
    .ok()
}
