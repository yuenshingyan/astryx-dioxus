// Adapted from Meta Astryx Resizable/resizableModel.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.
const measureContentBox = (element, isVertical, entry) => {
  const box = entry?.contentBoxSize?.[0];
  if (box) return isVertical ? box.blockSize : box.inlineSize;
  const style = typeof window === 'undefined' ? null : window.getComputedStyle(element);
  if (style == null) return null;
  // Preserve the pinned registration fallback: physical client dimensions
  // minus padding. Native observer entries supply the logical dimensions.
  const size = isVertical
    ? element.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
    : element.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  return Number.isFinite(size) ? size : null;
};
