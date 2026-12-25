//! Nested scroll-pane lookup; the document scroller is observed through its viewport.
//! Adapted from Astryx `utils/scrollingAncestor.ts`. See `THIRD_PARTY_NOTICES.md`.

use web_sys::Element;

pub(crate) fn scrolling_ancestor(
    element: &Element,
    document_scroller: &Element,
) -> Option<Element> {
    let view = element.owner_document()?.default_view()?;
    let mut current = element.parent_element();
    while let Some(node) = current {
        if node == *document_scroller {
            return None;
        }
        let overflow = view
            .get_computed_style(&node)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("overflow-y").ok());
        if overflow
            .is_some_and(|overflow| matches!(overflow.as_str(), "auto" | "scroll" | "overlay"))
            && node.scroll_height() > node.client_height()
        {
            return Some(node);
        }
        current = node.parent_element();
    }
    None
}
