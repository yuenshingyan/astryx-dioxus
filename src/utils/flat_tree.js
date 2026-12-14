// Meta Astryx utils/flatTree.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md. Requires node_type.js.
function parentAcrossShadow(node) {
  const slot = node.assignedSlot;
  if (slot != null) return slot;
  if (node.parentNode != null) {
    return isShadowRoot(node.parentNode) ? node.parentNode.host : node.parentNode;
  }
  return null;
}

function containsAlongFlatTree(ancestor, node) {
  for (let at = node; at != null; at = parentAcrossShadow(at)) {
    if (at === ancestor) return true;
  }
  return false;
}
