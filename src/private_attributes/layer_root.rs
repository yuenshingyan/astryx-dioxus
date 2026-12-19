// Adapted from Astryx privateAttributes/layerRoot.stylex.ts.
// See THIRD_PARTY_NOTICES.md. Unmarked native dialogs/popovers are not layers.
use dioxus::prelude::Attribute;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

#[cfg(target_arch = "wasm32")]
const LAYER_ROOT_SELECTOR: &str = "[data-astryx-layer-root]";

pub(crate) fn layer_root_props() -> Vec<Attribute> {
    vec![Attribute::new("data-astryx-layer-root", "", None, false)]
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn closest_layer_root(target: &Element) -> Option<Element> {
    target.closest(LAYER_ROOT_SELECTOR).ok().flatten()
}
