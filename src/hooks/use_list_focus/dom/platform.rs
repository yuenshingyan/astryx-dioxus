use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, HtmlElement};

// These browser APIs are not exposed by the project's current web-sys features.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type ListElement;

    #[wasm_bindgen(method, structural, catch, js_name = querySelectorAll)]
    fn query_all(this: &ListElement, selector: &str) -> Result<MatchedElements, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn focus(this: &ListElement) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &ListElement) -> RectList;

    type RectList;

    #[wasm_bindgen(method, getter, structural, js_name = length)]
    fn rect_count(this: &RectList) -> u32;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &ListElement) -> ItemRect;

    #[wasm_bindgen(method, getter, structural, js_name = scrollTop)]
    fn scroll_top(this: &ListElement) -> f64;

    #[wasm_bindgen(method, structural, catch, js_name = scrollTo)]
    fn scroll_to(this: &ListElement, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(js_name = NodeList)]
    type MatchedElements;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &MatchedElements) -> u32;

    #[wasm_bindgen(method, structural)]
    fn item(this: &MatchedElements, index: u32) -> Option<Element>;

    #[wasm_bindgen(js_name = DOMRect)]
    pub(super) type ItemRect;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn top(this: &ItemRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn bottom(this: &ItemRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn height(this: &ItemRect) -> f64;

    #[wasm_bindgen(extends = HtmlElement, js_name = HTMLTextAreaElement)]
    pub(super) type TextArea;

    #[wasm_bindgen(method, getter, structural, js_name = selectionStart)]
    pub(super) fn selection_start(this: &TextArea) -> u32;

    #[wasm_bindgen(method, getter, structural, js_name = selectionEnd)]
    pub(super) fn selection_end(this: &TextArea) -> u32;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn value(this: &TextArea) -> String;

    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(method, js_name = takeRecords)]
    fn take_records(this: &MutationObserver) -> Array;
}

pub(super) fn query_items(root: &Element, selector: &str) -> Option<Vec<HtmlElement>> {
    let root_binding: &ListElement = root.unchecked_ref();
    let nodes = root_binding.query_all(selector).ok()?;
    let window = root.owner_document()?.default_view()?;
    let constructor = Reflect::get(window.as_ref(), &JsValue::from_str("HTMLElement")).ok()?;
    let prototype = Reflect::get(&constructor, &JsValue::from_str("prototype"))
        .ok()?
        .dyn_into::<Object>()
        .ok()?;
    // Test against the root's realm, not the global window's HTMLElement constructor.
    Some(
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter(|item| prototype.is_prototype_of(item.as_ref()))
            .map(JsCast::unchecked_into)
            .collect(),
    )
}

pub(super) fn focus_target(element: &Element) {
    let _ = element.unchecked_ref::<ListElement>().focus();
}

pub(super) fn has_client_rects(element: &Element) -> bool {
    element
        .unchecked_ref::<ListElement>()
        .client_rects()
        .rect_count()
        > 0
}

pub(super) fn rect(element: &Element) -> ItemRect {
    element.unchecked_ref::<ListElement>().rect()
}

pub(super) fn scroll_by_page(element: &Element, offset: f64) {
    let element: &ListElement = element.unchecked_ref();
    if let Some(options) = dictionary([
        ("top", JsValue::from_f64(element.scroll_top() + offset)),
        ("behavior", JsValue::from_str("instant")),
    ]) {
        let _ = element.scroll_to(&options);
    }
}

fn dictionary<const N: usize>(entries: [(&str, JsValue); N]) -> Option<Object> {
    let options = Object::new();
    for (key, value) in entries {
        if !Reflect::set(&options, &JsValue::from_str(key), &value).ok()? {
            return None;
        }
    }
    Some(options)
}

pub(super) struct Observation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observation {
    pub(super) fn new(root: &Element, callback: impl Fn() + 'static) -> Option<Self> {
        Self::observe(root, None, callback)
    }

    pub(super) fn observe(
        root: &Element,
        attributes: Option<&[&str]>,
        callback: impl Fn() + 'static,
    ) -> Option<Self> {
        let options = dictionary([
            ("childList", JsValue::TRUE),
            ("subtree", JsValue::TRUE),
            ("attributes", JsValue::TRUE),
        ])?;
        if let Some(attributes) = attributes {
            let filter: Array = attributes
                .iter()
                .map(|name| JsValue::from_str(name))
                .collect();
            Reflect::set(&options, &"attributeFilter".into(), filter.as_ref()).ok()?;
        }
        let view = root.owner_document()?.default_view()?;
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
                .ok()?
                .unchecked_into();
        observer.observe(root, &options).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }

    pub(super) fn discard_records(&self) {
        self.observer.take_records();
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
