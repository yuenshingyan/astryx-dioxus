//! Meta Astryx `utils/nodeType.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Document, EventTarget, Node};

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

/// Recognize a Document even when it comes from a different browser realm.
pub(crate) fn as_document(target: &EventTarget) -> Option<&Document> {
    is_document(target.as_ref()).then(|| target.unchecked_ref())
}
