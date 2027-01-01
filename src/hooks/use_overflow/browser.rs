use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, parse_float};
use web_sys::{CssStyleDeclaration, Element, Window};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &LayoutElement) -> LayoutRect;

    #[wasm_bindgen(js_name = DOMRect)]
    type LayoutRect;

    #[wasm_bindgen(method, getter, structural)]
    fn width(this: &LayoutRect) -> f64;
}

pub(super) struct MutationObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl MutationObservation {
    pub(super) fn new(view: &Window, callback: impl Fn() + 'static) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let args = Array::of1(callback.as_js_value());
        let observer = Reflect::construct(&constructor, &args)
            .ok()?
            .unchecked_into();
        Some(Self {
            observer,
            _callback: callback,
        })
    }

    pub(super) fn observe_children(&self, target: &Element) {
        let options = Object::new();
        let _ = Reflect::set(&options, &"childList".into(), &JsValue::TRUE);
        let _ = self.observer.observe(target, &options);
    }

    pub(super) fn observe_attributes(&self, target: &Element, names: &[&str]) {
        let options = Object::new();
        let filter = names
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect::<Array>();
        let _ = Reflect::set(&options, &"attributes".into(), &JsValue::TRUE);
        let _ = Reflect::set(&options, &"attributeFilter".into(), &filter);
        let _ = self.observer.observe(target, &options);
    }

    pub(super) fn disconnect(&self) {
        self.observer.disconnect();
    }
}

impl Drop for MutationObservation {
    fn drop(&mut self) {
        self.disconnect();
    }
}

pub(super) fn children(element: &Element) -> impl Iterator<Item = Element> + use<> {
    std::iter::successors(element.first_element_child(), Element::next_element_sibling)
}

pub(super) fn rect_width(element: &Element) -> f64 {
    element.unchecked_ref::<LayoutElement>().rect().width()
}

pub(super) fn css_px(style: &CssStyleDeclaration, property: &str) -> f64 {
    let width = parse_float(&style.get_property_value(property).unwrap_or_default());
    if width.is_nan() { 0.0 } else { width }
}
