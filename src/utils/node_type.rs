//! Meta Astryx `utils/nodeType.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::Reflect;
use web_sys::{Document, Element, EventTarget, Node};

#[wasm_bindgen]
extern "C" {
    type BoxElement;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &BoxElement) -> JsValue;
}

fn node_type(value: &JsValue) -> Option<f64> {
    if !value.is_object() {
        return None;
    }
    Reflect::get(value, &JsValue::from_str("nodeType"))
        .ok()?
        .as_f64()
}

/// Recognize a DOM node by shape, independent of its document's browser realm.
pub(crate) fn is_node(value: &JsValue) -> bool {
    node_type(value).is_some()
}

/// Recognize an Element without a realm-local constructor check.
pub(crate) fn is_element(value: &JsValue) -> bool {
    node_type(value) == Some(f64::from(Node::ELEMENT_NODE))
}

/// Recognize a Document without a realm-local constructor check.
pub(crate) fn is_document(value: &JsValue) -> bool {
    node_type(value) == Some(f64::from(Node::DOCUMENT_NODE))
}

/// Distinguish a ShadowRoot from an ordinary DocumentFragment across realms.
pub(crate) fn is_shadow_root(value: &JsValue) -> bool {
    node_type(value) == Some(f64::from(Node::DOCUMENT_FRAGMENT_NODE))
        && Reflect::has(value, &JsValue::from_str("host")).unwrap_or(false)
}

/// Recognize HTML elements by namespace rather than the current realm's class.
pub(crate) fn is_html_element(value: &JsValue) -> bool {
    is_element(value)
        && Reflect::get(value, &"namespaceURI".into())
            .ok()
            .and_then(|namespace| namespace.as_string())
            .as_deref()
            == Some("http://www.w3.org/1999/xhtml")
}

pub(crate) fn is_shown_as_popover(element: &Element) -> bool {
    element.matches(":popover-open").unwrap_or(false)
}

/// Non-modal Drawers use popover presentation without the dialog `open` flag.
pub(crate) fn is_dialog_shown(dialog: &Element) -> bool {
    Reflect::get(dialog.as_ref(), &"open".into()).is_ok_and(|value| value.is_truthy())
        || is_shown_as_popover(dialog)
}

pub(crate) fn is_displayed_while_closed(dialog: &Element) -> bool {
    if is_dialog_shown(dialog) {
        return false;
    }
    let rects = dialog.unchecked_ref::<BoxElement>().client_rects();
    Reflect::get(&rects, &"length".into())
        .ok()
        .and_then(|length| length.as_f64())
        .is_some_and(|length| length > 0.0)
}

/// Recognize a Document even when it comes from a different browser realm.
pub(crate) fn as_document(target: &EventTarget) -> Option<&Document> {
    is_document(target.as_ref()).then(|| target.unchecked_ref())
}
