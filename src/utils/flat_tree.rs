//! Meta Astryx `utils/flatTree.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::Node;
use web_sys::js_sys::Reflect;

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

fn element_property(node: &Node, property: &str) -> Option<Node> {
    let value = Reflect::get(node.as_ref(), &JsValue::from_str(property)).ok()?;
    is_element(&value).then(|| value.unchecked_into())
}
