// Adapted from Astryx privateAttributes/layerRoot.stylex.ts.
// See THIRD_PARTY_NOTICES.md. Unmarked native dialogs/popovers are not layers.
use wasm_bindgen::JsValue;
use web_sys::Element;

const LAYER_ROOT_ATTRIBUTE: &str = "data-astryx-layer-root";
const LAYER_ROOT_SELECTOR: &str = "[data-astryx-layer-root]";

/// Marks an element as the visible boundary of an Astryx layer.
pub(crate) fn mark_layer_root(element: &Element) -> Result<(), JsValue> {
    element.set_attribute(LAYER_ROOT_ATTRIBUTE, "")
}

/// Tests for the Astryx marker rather than a native popover or dialog role.
pub(crate) fn is_layer_root(element: &Element) -> bool {
    element.has_attribute(LAYER_ROOT_ATTRIBUTE)
}

/// Returns the innermost marked layer enclosing the target, including itself.
pub(crate) fn closest_layer_root(target: &Element) -> Option<Element> {
    target.closest(LAYER_ROOT_SELECTOR).ok().flatten()
}
