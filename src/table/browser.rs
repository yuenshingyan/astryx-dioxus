use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{CssStyleDeclaration, Element, Event, EventTarget, HtmlElement, Window};

#[wasm_bindgen]
extern "C" {
    pub(super) type MutationRecord;

    #[wasm_bindgen(method, getter, structural, js_name = target)]
    pub(super) fn mutation_target(this: &MutationRecord) -> web_sys::Node;

    type MutationObserver;

    #[wasm_bindgen(method, structural, catch, js_name = observe)]
    fn observe_mutations(
        this: &MutationObserver,
        target: &Element,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, js_name = disconnect)]
    fn disconnect_mutations(this: &MutationObserver);

    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &LayoutElement) -> LayoutRect;

    type LayoutRect;

    #[wasm_bindgen(method, getter, structural)]
    fn width(this: &LayoutRect) -> f64;
}

pub(super) fn construct_observer<T: JsCast>(view: &Window, name: &str, args: &Array) -> Option<T> {
    let constructor: Function = Reflect::get(view.as_ref(), &name.into())
        .ok()?
        .dyn_into()
        .ok()?;
    Some(
        Reflect::construct(&constructor, args)
            .ok()?
            .unchecked_into(),
    )
}

pub(super) struct MutationObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl MutationObservation {
    pub(super) fn new(view: &Window, callback: impl Fn(Array) + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        let observer =
            construct_observer(view, "MutationObserver", &Array::of1(callback.as_ref()))?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }

    pub(super) fn observe(&self, element: &Element, flags: &[&str], attributes: &[&str]) {
        let options = Object::new();
        for flag in flags {
            let _ = Reflect::set(&options, &(*flag).into(), &JsValue::TRUE);
        }
        if !attributes.is_empty() {
            let filter: Array = attributes
                .iter()
                .map(|name| JsValue::from_str(name))
                .collect();
            let _ = Reflect::set(&options, &"attributeFilter".into(), &filter);
        }
        let _ = self.observer.observe_mutations(element, &options);
    }
}

impl Drop for MutationObservation {
    fn drop(&mut self) {
        self.observer.disconnect_mutations();
    }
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
        callback: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        target
            .add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())
            .ok()?;
        Some(Self {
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

pub(super) fn element_property(element: &Element, name: &str) -> Option<Element> {
    let value = Reflect::get(element.as_ref(), &name.into()).ok()?;
    (!value.is_null_or_undefined()).then(|| value.unchecked_into())
}

pub(super) fn collection(element: &Element, name: &str) -> Vec<Element> {
    Reflect::get(element.as_ref(), &name.into())
        .ok()
        .filter(|value| !value.is_null_or_undefined())
        .map(|value| {
            Array::from(&value)
                .iter()
                .map(JsCast::unchecked_into)
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn query(element: &Element, selector: &str) -> Option<Element> {
    element.query_selector(selector).ok().flatten()
}

pub(super) fn style(element: &Element) -> CssStyleDeclaration {
    // These callers own native HTML table cells, tables, or their HTML handles.
    element.unchecked_ref::<HtmlElement>().style()
}

pub(super) fn rect_width(element: &Element) -> f64 {
    element.unchecked_ref::<LayoutElement>().rect().width()
}
