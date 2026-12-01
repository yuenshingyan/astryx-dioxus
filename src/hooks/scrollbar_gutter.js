// Adapted from Astryx scrollbarGutter. See docs/use-scroll-lock-port.md.
function prepareScrollbarGutter(doc) {
  const {documentElement: root, defaultView: view} = doc;
  const viewportWidth = root.clientWidth;
  if (!viewportWidth || view.innerWidth <= viewportWidth) return () => () => {};

  if (view.CSS?.supports('scrollbar-gutter', 'stable')) {
    // Preserve an existing gutter, including the author's both-edges choice.
    if (view.getComputedStyle(root).scrollbarGutter.includes('stable')) return () => () => {};
    return () => holdInlineStyle(root, {'scrollbar-gutter': 'stable'});
  }

  // Older engines can compensate the document content, but not fixed chrome.
  const widthBefore = root.getBoundingClientRect().width;
  const padding = Number.parseFloat(view.getComputedStyle(root).paddingRight) || 0;
  return () => {
    const gained = root.getBoundingClientRect().width - widthBefore;
    return gained > 0 ? holdInlineStyle(root, {'padding-right': `${padding + gained}px`}) : () => {};
  };
}
