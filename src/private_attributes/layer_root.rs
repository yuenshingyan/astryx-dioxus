// Adapted from Astryx privateAttributes/layerRoot.stylex.ts.
// See THIRD_PARTY_NOTICES.md. Unmarked native dialogs/popovers are not layers.
use dioxus::prelude::Attribute;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

const LAYER_ROOT_ATTRIBUTE: &str = "data-astryx-layer-root";
#[cfg(target_arch = "wasm32")]
const LAYER_ROOT_SELECTOR: &str = "[data-astryx-layer-root]";

pub(crate) fn layer_root_props() -> Vec<Attribute> {
    vec![Attribute::new(LAYER_ROOT_ATTRIBUTE, "", None, false)]
}

/// Marks an element as the visible boundary of an Astryx layer.
#[cfg(target_arch = "wasm32")]
pub(crate) fn mark_layer_root(element: &Element) -> Result<(), JsValue> {
    element.set_attribute(LAYER_ROOT_ATTRIBUTE, "")
}

/// Tests for the Astryx marker rather than a native popover or dialog role.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_layer_root(element: &Element) -> bool {
    element.has_attribute(LAYER_ROOT_ATTRIBUTE)
}

/// Returns the innermost marked layer enclosing the target, including itself.
#[cfg(target_arch = "wasm32")]
pub(crate) fn closest_layer_root(target: &Element) -> Option<Element> {
    target.closest(LAYER_ROOT_SELECTOR).ok().flatten()
}
