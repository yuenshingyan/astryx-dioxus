use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::Element;

// Bind only the browser APIs that aren't available through the existing web-sys features.
#[wasm_bindgen]
extern "C" {
    pub(super) type ScrollWindow;
    pub(super) type ScrollElement;
    pub(super) type CssDeclaration;
    pub(super) type BoundingRect;

    #[wasm_bindgen(method, structural, catch, js_name = getComputedStyle)]
    pub(super) fn computed_style(
        this: &ScrollWindow,
        element: &Element,
    ) -> Result<Option<CssDeclaration>, JsValue>;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn style(this: &ScrollElement) -> Option<CssDeclaration>;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    pub(super) fn bounding_rect(this: &ScrollElement) -> BoundingRect;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn width(this: &BoundingRect) -> f64;

    #[wasm_bindgen(method, structural, catch, js_name = getPropertyValue)]
    fn property_value(this: &CssDeclaration, name: &str) -> Result<String, JsValue>;

    #[wasm_bindgen(method, structural, js_name = getPropertyPriority)]
    pub(super) fn priority(this: &CssDeclaration, name: &str) -> String;

    #[wasm_bindgen(method, structural, catch, js_name = setProperty)]
    pub(super) fn set_property(
        this: &CssDeclaration,
        name: &str,
        value: &str,
        priority: &str,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = CSS, js_name = supports)]
    pub(super) fn supports_property(name: &str, value: &str) -> Result<bool, JsValue>;

    #[wasm_bindgen(catch, js_namespace = CSS, js_name = supports)]
    pub(super) fn supports_condition(condition: &str) -> Result<bool, JsValue>;
}

impl CssDeclaration {
    pub(super) fn value(&self, name: &str) -> String {
        self.property_value(name).unwrap_or_default()
    }
}
