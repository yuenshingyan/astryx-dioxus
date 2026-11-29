const root = document.getElementById(await dioxus.recv());
if (!root) return;
const itemSelector = '[role="treeitem"]';
const owned = item => item?.closest('[role="tree"]') === root;
const visible = () => [...root.querySelectorAll(itemSelector)].filter(item =>
  owned(item) && !item.closest('[hidden],[inert]') && item.getClientRects().length);
// Seed Tab entry once; later selection changes must not reset the roving stop.
const initialItems = visible();
const enabled = item => item.getAttribute('aria-disabled') !== 'true';
const enabledItems = initialItems.filter(enabled);
const active = document.activeElement;
let current = enabledItems.includes(active) ? active :
  enabledItems.find(item => item.getAttribute('aria-selected') === 'true') ?? enabledItems[0] ?? initialItems[0];
const typeahead = createTreeTypeahead();
const noteFocus = item => {
  // Keep the keyed DOM identities, not labels or sibling indexes. The browser
  // may clear activeElement before the observer sees the hidden group.
  const branches = [];
  for (let group = item.parentElement; group?.matches('[role="group"]'); group = group.parentElement.parentElement) {
    branches.unshift({group, row: group.parentElement});
  }
  return {item, branches};
};
let focused = initialItems.includes(active) ? noteFocus(active) : null;
const sync = () => {
  const items = visible();
  const active = document.activeElement;
  if (focused) {
    const branch = (active === focused.item || active === document.body) &&
      focused.branches.find(({group, row}) =>
        items.includes(row) && (group.hidden || group.parentElement !== row));
    if (branch) {
      focused = null;
      if (enabled(branch.row)) current = branch.row;
      branch.row.focus({preventScroll: true});
    } else if (active !== focused.item) {
      focused = null;
    }
  }
  const firstEnabled = items.find(enabled);
  if (!items.includes(current) || (firstEnabled && !enabled(current))) current = firstEnabled ?? items[0];
  for (const item of root.querySelectorAll(itemSelector)) {
    if (!owned(item)) continue;
    const index = item === current ? 0 : -1;
    if (item.tabIndex !== index) item.tabIndex = index;
  }
};
const focus = event => {
  if (event.target.matches(itemSelector) && owned(event.target)) {
    focused = noteFocus(event.target);
    if (enabled(event.target)) current = event.target;
    sync();
  }
};
const blur = event => {
  const previous = focused;
  if (event.target !== previous?.item) return;
  if (event.relatedTarget) {
    focused = null;
    return;
  }
  // A hide or removal can blur to the body mid-commit. Check the completed
  // DOM before forgetting the row, but do not keep it after an ordinary blur.
  queueMicrotask(() => {
    if (focused !== previous || !root.isConnected) return;
    sync();
  });
};
const click = event => {
  const row = event.target.closest('.astryx-tree-list__row');
  const item = row?.parentElement;
  if (owned(item)) item.focus({preventScroll: true});
};
const key = event => {
  const item = event.target;
  if (event.defaultPrevented || event.isComposing || event.ctrlKey || event.altKey || event.metaKey ||
      !item.matches?.(itemSelector) || !owned(item)) return;
  const items = visible();
  const index = items.indexOf(item);
  const rtl = getComputedStyle(root).direction === 'rtl';
  const activate = () => item.querySelector(':scope > .astryx-tree-list__row')?.click();
  let next;
  switch (event.key) {
    case 'ArrowDown': next = items[index + 1]; break;
    case 'ArrowUp': next = items[index - 1]; break;
    case 'Home': next = items[0]; break;
    case 'End': next = items.at(-1); break;
    case rtl ? 'ArrowLeft' : 'ArrowRight':
      if (item.getAttribute('aria-expanded') === 'false') activate();
      else if (item.getAttribute('aria-expanded') === 'true') next = item.querySelector(':scope > [role="group"] > [role="treeitem"]');
      break;
    case rtl ? 'ArrowRight' : 'ArrowLeft':
      if (item.getAttribute('aria-expanded') === 'true') activate();
      else next = item.parentElement.closest(itemSelector);
      break;
    case 'Enter': case ' ': activate(); break;
    default:
      next = typeahead(event, items, index);
      if (!next) return;
  }
  event.preventDefault();
  if (owned(next)) next.focus();
};
const motion = createTreeTouchMotion(root, owned);
const observer = new MutationObserver(() => {
  motion.update();
  sync();
});
observer.observe(root, {childList: true, subtree: true, attributes: true, attributeFilter: ['hidden', 'tabindex', 'aria-disabled']});
root.addEventListener('focusin', focus);
root.addEventListener('focusout', blur);
root.addEventListener('click', click);
document.addEventListener('keydown', key);
try { sync(); await dioxus.recv(); }
finally {
  observer.disconnect();
  motion.dispose();
  focused = null;
  root.removeEventListener('focusin', focus);
  root.removeEventListener('focusout', blur);
  root.removeEventListener('click', click);
  document.removeEventListener('keydown', key);
}
