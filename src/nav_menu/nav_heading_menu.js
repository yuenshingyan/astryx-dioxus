const owner = await dioxus.recv();
const root = document.querySelector(`[data-astryx-nav-menu-owner="${owner}"]`);
if (!root) return;
const doc = root.ownerDocument;
const view = doc.defaultView;
const lifecycle = new AbortController();
const {signal} = lifecycle;
const menuSelector = '[role="menu"]';
const rowSelector = '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]';
const navRowSelector = '.astryx-nav-heading-menu-item[role="menuitem"]';
const disabledSelector = ':disabled,[aria-disabled="true"]';
const rowsIn = menu => [...menu.querySelectorAll(rowSelector)].filter(row =>
  row.closest(menuSelector) === menu && !row.closest('[hidden],[inert]') && row.getClientRects().length && getComputedStyle(row).visibility === 'visible');
const captureCancelled = new WeakSet();
root.addEventListener('keydown', event => {
  // The caller's native capture handler has already run at this boundary.
  if (event.defaultPrevented) captureCancelled.add(event);
}, {capture: true, signal});
const onKey = event => {
  if (event.isComposing || event.ctrlKey || event.altKey || event.metaKey) return;
  if (event.target.closest?.(menuSelector) !== root) return;
  const wasPreventedByRow = event.astryxNavMenuPreventedBeforeBubble && event.target.matches(navRowSelector);
  if (captureCancelled.has(event) || (event.defaultPrevented && !wasPreventedByRow)) return;
  let rows = rowsIn(root);
  // Headings currently autofocus their own menu wrapper. Enter a supplied
  // NavHeadingMenu from that wrapper without merging the two navigation scopes.
  if (!rows.length && event.target === root && root.dataset.autofocus === 'true') {
    const supplied = [...root.children].find(child => child.matches('.astryx-nav-heading-menu[role="menu"]'));
    if (supplied) rows = rowsIn(supplied);
  }
  if (!rows.length) return;
  const index = rows.indexOf(event.target);
  if (index < 0 && event.target !== root) return;
  let next;
  switch (event.key) {
    case 'ArrowDown': next = (index + 1) % rows.length; break;
    case 'ArrowUp': next = index < 0 ? rows.length - 1 : (index + rows.length - 1) % rows.length; break;
    case 'Home': next = 0; break;
    case 'End': next = rows.length - 1; break;
    case 'Enter': case ' ':
      if (index < 0) return;
      // ContextMenu owns modifier-preserving activation for its action/link rows.
      if (root.matches('.astryx-context-menu') && rows[index].matches('.astryx-dropdown-menu-item--action[role="menuitem"]')) return;
      event.preventDefault();
      if (!rows[index].matches(disabledSelector)) rows[index].click();
      return;
    default: {
      if ([...event.key].length !== 1) return;
      const key = event.key.toLocaleLowerCase();
      for (let offset = 1; offset <= rows.length; offset++) {
        const candidate = (index + offset) % rows.length;
        const label = rows[candidate].getAttribute('aria-label') ?? rows[candidate].textContent;
        if (label.trim().toLocaleLowerCase().startsWith(key)) { next = candidate; break; }
      }
      if (next === undefined) return;
    }
  }
  event.preventDefault();
  rows[next].focus();
};
// Run after the renderer's delegated handlers so caller cancellation wins.
doc.addEventListener('keydown', onKey, {signal});

const enabledRow = target => {
  const row = target?.closest?.(navRowSelector);
  return row?.closest(menuSelector) === root && !row.matches(disabledSelector) ? row : null;
};
const hit = event => enabledRow(doc.elementFromPoint(event.clientX, event.clientY));
let held;
let clickFromRelease;
const paint = row => {
  held.row?.removeAttribute('data-astryx-nav-menu-highlight');
  held.row = row;
  if (row) {
    row.setAttribute('data-astryx-nav-menu-highlight', '');
    row.focus({preventScroll: true});
  }
};
const clear = () => {
  if (!held) return;
  paint(null);
  held = undefined;
  root.removeAttribute('data-astryx-nav-menu-held');
};
// A fresh press must not inherit the previous release's click guard.
view.addEventListener('pointerdown', event => {
  clickFromRelease = undefined;
  if (held && event.pointerId !== held.id) clear();
}, {capture: true, signal});
doc.addEventListener('pointerdown', event => {
  if (event.defaultPrevented || !event.isPrimary || event.button !== 0) return;
  const row = enabledRow(event.target);
  if (!row) return;
  held = {id: event.pointerId, row: null};
  root.setAttribute('data-astryx-nav-menu-held', '');
  paint(row);
}, {signal});
view.addEventListener('pointermove', event => {
  if (held?.id !== event.pointerId) return;
  const row = hit(event);
  if (row !== held.row) paint(row);
}, {capture: true, signal});
view.addEventListener('pointerup', event => {
  if (held?.id !== event.pointerId) return;
  const row = event.button === 0 ? hit(event) : null;
  clear();
  clickFromRelease = {id: event.pointerId, until: view.performance.now() + 500};
  if (!row) {
    if (enabledRow(doc.activeElement)) doc.activeElement.blur();
    return;
  }
  row.focus({preventScroll: true});
  row.dispatchEvent(new MouseEvent('click', {
    bubbles: true, cancelable: true, composed: true,
    button: event.button, clientX: event.clientX, clientY: event.clientY,
    altKey: event.altKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey, shiftKey: event.shiftKey,
  }));
}, {capture: true, signal});
view.addEventListener('click', event => {
  if (!clickFromRelease || !event.isTrusted || event.detail === 0 ||
      view.performance.now() > clickFromRelease.until ||
      ('pointerId' in event && event.pointerId !== clickFromRelease.id)) return;
  clickFromRelease = undefined;
  event.preventDefault();
  event.stopImmediatePropagation();
}, {capture: true, signal});
view.addEventListener('pointercancel', event => {
  if (held?.id === event.pointerId) clear();
}, {capture: true, signal});
view.addEventListener('blur', clear, {signal});
try { await dioxus.recv(); }
finally {
  lifecycle.abort();
  clear();
}
