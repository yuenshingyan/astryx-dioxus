// Adapted from Astryx scrollLockTouchGuard. See docs/use-scroll-lock-port.md.
function takesScrollLockPan(element, style, vertical, delta) {
  const overflow = vertical ? style.overflowY : style.overflowX;
  if (!['auto', 'scroll', 'overlay'].includes(overflow)) return false;

  const extent = vertical ? element.scrollHeight - element.clientHeight :
    element.scrollWidth - element.clientWidth;
  if (extent <= 1) return false;

  const rtl = !vertical && style.direction === 'rtl';
  const offset = vertical ? element.scrollTop : element.scrollLeft;
  const min = rtl ? -extent : 0;
  const max = rtl ? 0 : extent;
  // A finger moving toward the end pulls content toward the start.
  if (delta > 0 ? offset > min + 0.5 : offset < max - 0.5) return true;
  const behavior = vertical ? style.overscrollBehaviorY : style.overscrollBehaviorX;
  return behavior === 'contain' || behavior === 'none';
}

function scrollLockFlatParent(node) {
  const parent = node.parentNode;
  return node.assignedSlot ?? (parent instanceof ShadowRoot ? parent.host : parent);
}

function isPanAbsorbedBeforePage(doc, origin, dx, dy) {
  const view = doc.defaultView;
  const vertical = Math.abs(dy) >= Math.abs(dx);
  for (let node = origin; node instanceof Node; node = scrollLockFlatParent(node)) {
    if (!(node instanceof Element)) continue;
    if (node.matches('input[type="range"]:not(:disabled)')) return true;
    if (node === doc.documentElement || node === doc.body || node === doc.scrollingElement) break;

    const style = view.getComputedStyle(node);
    if (takesScrollLockPan(node, style, vertical, vertical ? dy : dx)) return true;
    // A modal, popover or fixed element chains to the viewport instead of
    // to an unrelated scroll container in its DOM ancestry.
    if (style.position === 'fixed' || [':modal', ':popover-open'].some(selector =>
      view.CSS?.supports(`selector(${selector})`) && node.matches(selector))) break;
  }
  return false;
}
