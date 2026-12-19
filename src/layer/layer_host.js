// Adapted from Meta Astryx Layer/layerHost.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. Requires the private attribute readers.
const UNSAFE_LAYER_HOSTS = new Set([
  'p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'dt', 'pre', 'legend', 'data', 'dfn',
  'meter', 'output', 'progress', 'option', 'optgroup',
  'table', 'thead', 'tbody', 'tfoot', 'tr', 'colgroup', 'ul', 'ol', 'menu', 'dl',
  'select', 'datalist', 'picture', 'hgroup', 'ruby', 'rt', 'rp',
  'a', 'button', 'label', 'summary',
  'span', 'em', 'strong', 'b', 'i', 'u', 's', 'small', 'mark', 'code', 'kbd', 'samp',
  'var', 'sub', 'sup', 'abbr', 'cite', 'q', 'time', 'bdi', 'bdo', 'ins', 'del',
]);

// null means inline. Resolve from the intended marker parent, not its trigger
// or document.body. Escape every unsafe ancestor but never the nearest dialog.
// A layer-owned root protects corrective hosts from an outer managed renderer;
// an unsafe ancestor above that layer ends the protection, as in the source.
function resolveLayerPortalTarget(inlineParent) {
  if (!inlineParent) return null;
  let outermostUnsafe = null;
  let isTargetLayerOwned = false;
  for (let node = inlineParent; node; node = node.parentElement) {
    const tagName = node.tagName.toLowerCase();
    if (tagName === 'dialog') break;
    if (isLayerRoot(node)) isTargetLayerOwned = true;
    if (UNSAFE_LAYER_HOSTS.has(tagName)) {
      outermostUnsafe = node;
      isTargetLayerOwned = false;
    } else if (outermostUnsafe !== null && isRendererManagedRoot(node) && !isTargetLayerOwned) {
      outermostUnsafe = node;
    }
  }
  return outermostUnsafe?.parentElement ?? null;
}
