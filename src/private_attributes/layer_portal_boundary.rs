// Adapted from Astryx privateAttributes/layerPortalBoundary.stylex.ts.
use web_sys::Element;

pub(crate) fn is_renderer_managed_root(element: &Element) -> bool {
    element
        .get_attribute("data-astryx-layer-portal-boundary")
        .as_deref()
        == Some("external")
}
