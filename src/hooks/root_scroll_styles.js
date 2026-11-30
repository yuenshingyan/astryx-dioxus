// Adapted from Astryx rootScrollStyles. See docs/use-scroll-lock-port.md.
function holdInlineStyle(element, declarations) {
  const {style} = element;
  const saved = Object.keys(declarations).map(name => [
    name, style.getPropertyValue(name), style.getPropertyPriority(name),
  ]);
  for (const [name, value] of Object.entries(declarations)) {
    style.setProperty(name, value, 'important');
  }
  return () => {
    for (const [name, value, priority] of saved) {
      // Do not undo an unrelated write made while the page was locked.
      if (style.getPropertyValue(name) === declarations[name] &&
          style.getPropertyPriority(name) === 'important') {
        style.setProperty(name, value, priority);
      }
    }
  };
}

function holdRootScrollStyles(doc) {
  const {documentElement: root, body, defaultView: view} = doc;
  const isVisible = element => {
    const {overflowX, overflowY} = view.getComputedStyle(element);
    return overflowX === 'visible' && overflowY === 'visible';
  };
  // Overriding the root would stop body overflow from propagating, turning
  // the body into a separate scroller at the wrong offset.
  const target = body && isVisible(root) && !isVisible(body) ? body : root;
  const releaseOverflow = holdInlineStyle(target, {'overflow-x': 'hidden', 'overflow-y': 'hidden'});
  const releaseRoot = holdInlineStyle(root, {'overscroll-behavior-y': 'none'});
  const releaseBody = body && holdInlineStyle(body, {'overscroll-behavior-y': 'none'});
  return () => {
    releaseOverflow();
    releaseRoot();
    releaseBody?.();
  };
}
