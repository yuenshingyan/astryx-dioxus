// Copyright (c) Meta Platforms, Inc. and affiliates.
// Source: Resizable/resizableModel.ts:339-362 and createResizable.ts:178-181,
// meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e.
// Only TypeScript annotations were removed. See source.json and THIRD_PARTY_NOTICES.md.
export function referenceMeasureContentBox(element, direction, entry) {
  const box = entry?.contentBoxSize?.[0];
  if (box) {
    return direction === 'vertical' ? box.blockSize : box.inlineSize;
  }
  const style = typeof window === 'undefined' ? null : window.getComputedStyle(element);
  if (style == null) return null;
  const size = direction === 'vertical'
    ? element.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
    : element.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  return Number.isFinite(size) ? size : null;
}

export function referenceViewportBasis() {
  return typeof window === 'undefined' ? 1200 : window.innerWidth;
}
