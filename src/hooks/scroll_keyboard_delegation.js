// Native Tab entry can delegate to a plain first action without stealing focus
// from forms, composite widgets or nested scrollers.
const SCROLL_OVERFLOW_TOLERANCE = 1;
const isRegisteredScrollOwner = node => globalThis[Symbol.for('astryx.scroll-owners.v1')]?.has(node);

function attachScrollKeyboardDelegation(viewport, signal, content = viewport) {
  const document = viewport.ownerDocument;
  const window = document.defaultView;
  const passiveRoles = new Set('article banner complementary contentinfo definition directory document figure form generic group heading list listitem main navigation none note paragraph presentation region section status table term'.split(' '));
  const scrolls = (size, client, overflow) => /^(auto|scroll|overlay)$/.test(overflow) && size - client > SCROLL_OVERFLOW_TOLERANCE;
  const focusable = 'a[href], button, input, select, textarea, summary, iframe, area[href], audio[controls], video[controls], [tabindex], [contenteditable]';
  const isSequential = node => node.tabIndex >= 0 && !node.matches(':disabled')
    && !node.closest('[inert], [hidden]') && node.getClientRects().length > 0
    && !/^(hidden|collapse)$/.test(window.getComputedStyle(node).visibility);
  const firstAction = () => {
    let first = content !== viewport && content.matches(focusable) && isSequential(content) ? content : null;
    if (first?.tabIndex > 0) return null;
    for (const node of content.querySelectorAll(focusable)) {
      if ((first && node.tabIndex <= 0) || !isSequential(node)) continue;
      if (node.tabIndex > 0) return null;
      first ??= node;
    }
    if (!(first instanceof window.HTMLElement) || !first.matches('a[href], button') || first.closest('[aria-hidden="true"]') || first.matches('[aria-disabled="true"], [aria-haspopup]:not([aria-haspopup="false"])')) return null;
    for (let node = first; node && node !== viewport; node = node.parentElement) {
      const role = node.getAttribute('role')?.trim().toLowerCase();
      const expected = first.localName === 'a' ? 'link' : 'button';
      if (role && (node === first ? role !== expected : !passiveRoles.has(role))) return null;
      if (node.isContentEditable || node.matches('[contenteditable]:not([contenteditable="false"]), [aria-activedescendant], [data-astryx-scroll-viewport], [data-astryx-shell]') || isRegisteredScrollOwner(node)) return null;
      const style = window.getComputedStyle(node);
      if (scrolls(node.scrollWidth, node.clientWidth, style.overflowX) || scrolls(node.scrollHeight, node.clientHeight, style.overflowY)) return null;
    }
    return first;
  };
  let entry, timer, delegated, restore;
  const reset = () => {
    entry = undefined;
    window.clearTimeout(timer);
    if (restore && viewport.getAttribute('tabindex') === '-1'
      && (content !== viewport || viewport.matches('.astryx-layout-content--scrollable'))) viewport.tabIndex = 0;
    restore = false;
  };
  document.addEventListener('keydown', event => {
    reset();
    if (viewport.tabIndex !== 0 || event.key !== 'Tab' || event.ctrlKey || event.metaKey || event.altKey) return;
    entry = event;
    if (event.shiftKey && document.activeElement === delegated && viewport.contains(delegated)) {
      viewport.tabIndex = -1;
      restore = true;
    }
    timer = window.setTimeout(reset, 0);
  }, {capture: true, signal});
  document.addEventListener('focusin', event => {
    if (event.target !== viewport) {
      if (!viewport.contains(event.target)) delegated = undefined;
      return;
    }
    const tab = entry;
    reset();
    delegated = undefined;
    if (!tab || tab.defaultPrevented || tab.eventPhase !== 0 || (event.relatedTarget && event.relatedTarget !== tab.target)) return;
    if (!tab.shiftKey) {
      const action = firstAction();
      action?.focus();
      if (action && document.activeElement === action) {
        delegated = action;
        return;
      }
    }
    viewport.dataset.tabFocus = '';
  }, {capture: true, signal});
  viewport.addEventListener('blur', () => delete viewport.dataset.tabFocus, {signal});
  for (const event of ['keyup', 'pointerdown']) document.addEventListener(event, reset, {capture: true, signal});
  window.addEventListener('blur', reset, {signal});
  signal.addEventListener('abort', reset, {once: true});
}
