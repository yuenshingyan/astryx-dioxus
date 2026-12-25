//! Meta Astryx `utils/flatTree.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Document, Element, Node};

use super::node_type::{is_element, is_shadow_root};

/// Prefer the assigned slot, otherwise return the parent, skipping a shadow
/// parent in favor of its host. A shadow root itself has no parent node.
pub(crate) fn parent_across_shadow(node: &Node) -> Option<Node> {
    // Both Text and Element can be slotted; their accessors aren't shared on Node.
    if let Some(slot) = element_property(node, "assignedSlot") {
        return Some(slot);
    }
    let parent = node.parent_node()?;
    if is_shadow_root(parent.as_ref()) {
        return element_property(&parent, "host");
    }
    Some(parent)
}

/// Test inclusive containment along slot and shadow-host ancestry.
pub(crate) fn contains_along_flat_tree(ancestor: &Node, node: &Node) -> bool {
    let mut current = Some(node.clone());
    while let Some(node) = current {
        if ancestor == &node {
            return true;
        }
        current = parent_across_shadow(&node);
    }
    false
}

/// Read focus through open shadow roots without using realm-local constructors.
pub(crate) fn deep_active_element(document: Option<&Document>) -> Option<Element> {
    let mut active = document.and_then(Document::active_element)?;
    loop {
        let next = Reflect::get(active.as_ref(), &"shadowRoot".into())
            .ok()
            .filter(|root| !root.is_null_or_undefined())
            .and_then(|root| Reflect::get(&root, &"activeElement".into()).ok())
            .filter(is_element);
        match next {
            Some(next) => active = next.unchecked_into(),
            None => return Some(active),
        }
    }
}

/// Read an open or closed shadow root's host, including foreign-realm roots.
pub(crate) fn shadow_host_of(node: &Node) -> Option<Element> {
    if !is_shadow_root(node.as_ref()) {
        return None;
    }
    element_property(node, "host").map(JsCast::unchecked_into)
}

pub(crate) struct ShadowBoundary {
    pub(crate) root: Node,
    pub(crate) host: Element,
}

/// List containing shadow roots from the innermost root outward.
/// An ordinary node does not contribute its containing root implicitly.
pub(crate) fn shadow_roots_outward(node: &Node) -> Vec<ShadowBoundary> {
    let mut roots = Vec::new();
    let mut root = node.clone();
    while let Some(host) = shadow_host_of(&root) {
        let next = host.get_root_node();
        roots.push(ShadowBoundary { root, host });
        root = next;
    }
    roots
}

fn element_property(node: &Node, property: &str) -> Option<Node> {
    let value = Reflect::get(node.as_ref(), &JsValue::from_str(property)).ok()?;
    is_element(&value).then(|| value.unchecked_into())
}
