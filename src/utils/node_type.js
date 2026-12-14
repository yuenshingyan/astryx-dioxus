// Meta Astryx utils/nodeType.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md. Node types work across windows and after adoption.
function isNode(value) {
  return typeof value === 'object' && value !== null && typeof value.nodeType === 'number';
}

function isElement(value) {
  return isNode(value) && value.nodeType === 1;
}

function isDocument(value) {
  return isNode(value) && value.nodeType === 9;
}

// Required by flat-tree traversal; no realm-local instanceof checks.
function isShadowRoot(value) {
  return isNode(value) && value.nodeType === 11 && 'host' in value;
}
