// The document scroller is observed through the viewport, not as a nested pane.
function scrollingAncestor(element, documentScroller) {
  for (let node = element.parentElement; node && node !== documentScroller; node = node.parentElement) {
    if (['auto', 'scroll', 'overlay'].includes(getComputedStyle(node).overflowY) &&
        node.scrollHeight > node.clientHeight) return node;
  }
  return null;
}
