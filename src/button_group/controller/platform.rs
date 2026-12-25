use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, NodeList, Window};

use crate::utils::node_type::is_element;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &LayoutElement) -> ClientRects;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> Bounds;

    #[wasm_bindgen(method, structural, catch, js_name = focus)]
    fn focus_native(this: &LayoutElement) -> Result<(), JsValue>;

    type ClientRects;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &ClientRects) -> u32;

    pub(super) type Bounds;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn left(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn right(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn top(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn bottom(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn width(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn height(this: &Bounds) -> f64;

    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, root: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn rect(element: &Element) -> Bounds {
    element.unchecked_ref::<LayoutElement>().bounds()
}

pub(super) fn focus(element: &Element) {
    let _ = element.unchecked_ref::<LayoutElement>().focus_native();
}

pub(super) fn select(nodes: Result<NodeList, JsValue>) -> impl Iterator<Item = Element> {
    nodes.into_iter().flat_map(|nodes| {
        (0..nodes.length()).filter_map(move |index| {
            let node = nodes.item(index)?;
            is_element(node.as_ref()).then(|| node.unchecked_into())
        })
    })
}

pub(super) fn closest(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).ok().flatten()
}

pub(super) fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

pub(super) fn has_attribute(element: &Element, name: &str, value: &str) -> bool {
    element.get_attribute(name).as_deref() == Some(value)
}

pub(super) fn stamp(element: &Element, name: &str, value: Option<&str>) {
    if element.get_attribute(name).as_deref() == value {
        return;
    }
    match value {
        Some(value) => {
            let _ = element.set_attribute(name, value);
        }
        None => {
            let _ = element.remove_attribute(name);
        }
    }
}

pub(super) fn is_visible(view: &Window, element: &Element) -> bool {
    element.is_connected()
        && closest(element, "[hidden],[inert]").is_none()
        && view
            .get_computed_style(element)
            .ok()
            .flatten()
            .is_some_and(|style| {
                style
                    .get_property_value("visibility")
                    .is_ok_and(|value| value == "visible")
                    && style
                        .get_property_value("display")
                        .is_ok_and(|value| value != "none")
            })
        && element
            .unchecked_ref::<LayoutElement>()
            .client_rects()
            .length()
            > 0
}

pub(super) struct MutationObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl MutationObservation {
    pub(super) fn new(
        element: &Element,
        attributes: &[&str],
        callback: impl Fn() + 'static,
    ) -> Option<Self> {
        let view = element.owner_document()?.default_view()?;
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
                .ok()?
                .unchecked_into();
        let options = Object::new();
        for name in ["childList", "subtree", "attributes"] {
            Reflect::set(options.as_ref(), &name.into(), &JsValue::TRUE).ok()?;
        }
        let filter: Array = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect();
        Reflect::set(options.as_ref(), &"attributeFilter".into(), filter.as_ref()).ok()?;
        observer.observe(element, &options).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for MutationObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
