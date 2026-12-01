const id = await dioxus.recv();
const surface = document.getElementById(id);
if (!surface || typeof surface.showPopover !== 'function') return;

const doc = surface.ownerDocument;
const win = doc.defaultView;
const compact = win.matchMedia('(max-width: 639px) and (pointer: coarse)');
const trigger = () => doc.getElementById(`${id}-trigger`);
const root = () => doc.getElementById(surface.dataset.menuList);
const isOpen = () => surface.matches(':popover-open');
const isSheet = () => surface.hasAttribute('data-menu-sheet');
const isModal = () => surface.getAttribute('role') === 'dialog';
const rowSelector = '[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"]';
const branchSelector = '[data-dropdown-sub-menu-trigger]';
const disabled = node => !node || node.matches(':disabled,[aria-disabled="true"]');
const levelOf = node => node?.closest?.('[role="menu"]');
const rowOf = node => node?.closest?.('[data-menu-list],.astryx-context-menu') === surface ? node.closest(rowSelector) : null;
const visible = node => node.getClientRects().length && !node.closest('[hidden],[inert],[aria-hidden="true"]') && getComputedStyle(node).visibility === 'visible';
const rows = level => [...level.querySelectorAll(rowSelector)].filter(row => levelOf(row) === level && visible(row));
const focus = node => node?.focus({preventScroll: true});
const entry = (level, mode) => (mode === 'pointer' ? null : rows(level).filter(row => !disabled(row)).at(mode === 'last' ? -1 : 0)) ?? level;
const focusEntry = (level, mode) => focus(entry(level, mode));
const listeners = new AbortController();
const listen = (node, event, callback, options) => node.addEventListener(event, callback, {...options, signal: listeners.signal});
let pressed = null;
let heldRow = null;
let ignoreClickUntil = 0;
let pendingOpen;
let pendingFrame;
let requestedClose = false;
let initialized = false;
let lastSheet;
let lastPresentation;
let lastControlled;
let lastDiagnostic;
let anchor;
let anchorName;
const madeInert = [];

function clearPressed() {
  clearTimeout(pressed?.timer);
  pressed = null;
  lightRow(null);
}

function lightRow(row) {
  if (heldRow === row) return;
  heldRow?.removeAttribute('data-menu-held');
  heldRow = row;
  row?.setAttribute('data-menu-held', '');
}

function releaseModal() {
  for (const node of madeInert.splice(0)) node.inert = false;
}

function engageModal() {
  if (!isModal() || madeInert.length) return;
  for (let node = surface; node.parentElement && node !== doc.body; node = node.parentElement) {
    for (const sibling of node.parentElement.children) {
      if (sibling !== node && sibling instanceof HTMLElement && !sibling.inert) {
        sibling.inert = true;
        madeInert.push(sibling);
      }
    }
  }
}

let submenus;

function disclose() {
  const control = trigger();
  if (!control) return;
  control.setAttribute('aria-haspopup', isModal() ? 'dialog' : 'menu');
  control.setAttribute('aria-controls', isModal() ? id : root().id);
  control.setAttribute('aria-expanded', String(isOpen()));
}

function show(mode) {
  if (isOpen() || !trigger()) return;
  submenus.menuOpened();
  const active = doc.activeElement;
  surface.showPopover({source: trigger()});
  disclose();
  // A preview must preserve focus even if native showPopover honors an
  // autofocus control in a slot.
  if (mode === 'none') {
    if (doc.activeElement !== active) {
      releaseModal();
      if (active === doc.body) doc.activeElement.blur();
      else focus(active);
    }
    return;
  }
  focusEntry(root(), mode);
  engageModal();
}

function hide() {
  if (!isOpen()) return;
  const active = doc.activeElement;
  submenus.closeLevels();
  // A controlled close can commit before the mouse is released. Its pending
  // click still belongs to that close, not to the now-closed trigger.
  if (!pressed?.closing) clearPressed();
  releaseModal();
  surface.hidePopover();
  disclose();
  if (active === doc.body || surface.contains(active)) focus(trigger());
}

function request(next, mode = 'first') {
  if (next === isOpen()) return;
  if (surface.hasAttribute('data-menu-controlled')) {
    if (next) {
      pendingOpen = mode;
      // A refused trigger request must not affect a later prop-driven open.
      cancelAnimationFrame(pendingFrame);
      pendingFrame = requestAnimationFrame(() => {
        pendingFrame = requestAnimationFrame(() => { pendingOpen = undefined; });
      });
    } else requestedClose = true;
  } else if (next) show(mode);
  else hide();
  dioxus.send(['open', next]);
}

function sync() {
  const control = trigger();
  if (anchor !== control) {
    restoreAnchor();
    anchor = control;
    anchorName = anchor?.style.getPropertyValue('anchor-name');
    anchor?.style.setProperty('anchor-name', `--${id}`);
  }
  const data = surface.dataset;
  if (data.menuDiagnostic && data.menuDiagnostic !== lastDiagnostic) {
    console.warn(`DropdownMenu: ${data.menuDiagnostic}`);
  }
  lastDiagnostic = data.menuDiagnostic;
  const sheet = data.menuPresentation === 'sheet' || (data.menuPresentation === 'adaptive' && compact.matches);
  const modal = sheet || data.menuRegions === 'true';
  const wasModal = isModal();
  const changedSurface = lastSheet !== undefined && lastSheet !== sheet;
  if (changedSurface) submenus.closeLevels();
  surface.toggleAttribute('data-menu-sheet', sheet);
  surface.setAttribute('role', modal ? 'dialog' : root() === surface ? 'menu' : 'none');
  if (modal) surface.setAttribute('aria-modal', 'true');
  else surface.removeAttribute('aria-modal');
  if (wasModal && !modal) releaseModal();
  if ((changedSurface || wasModal !== modal) && isOpen() && surface.contains(doc.activeElement)) {
    if (changedSurface) focusEntry(root(), 'first');
    engageModal();
  }
  if (data.menuPresentation === 'adaptive' && (lastSheet !== sheet || lastPresentation !== 'adaptive')) {
    dioxus.send(['sheet', sheet]);
  }
  lastSheet = sheet;
  lastPresentation = data.menuPresentation;
  const width = data.menuWidth?.trim();
  surface.style.removeProperty('inline-size');
  surface.style.removeProperty('--_menu-width');
  if (!sheet && width && CSS.supports('inline-size', width)) {
    if (CSS.supports('min-inline-size', `min(${width}, 100dvi)`)) {
      surface.style.setProperty('--_menu-width', width);
    } else {
      surface.style.setProperty('inline-size', width);
      surface.style.setProperty('--_menu-width', '0px');
    }
  }
  surface.style.setProperty('--_menu-max-height', data.menuMaxHeight ?? '300px');
  if (lastControlled !== data.menuControlled) {
    const wasControlled = lastControlled;
    lastControlled = data.menuControlled;
    if (lastControlled === 'true') show(initialized ? pendingOpen ?? 'first' : 'none');
    if (lastControlled === 'false') {
      const notify = isOpen() && wasControlled === 'true' && !requestedClose;
      hide();
      if (notify) dioxus.send(['open', false]);
    }
    pendingOpen = undefined;
    requestedClose = false;
  }
  initialized = true;
  disclose();
}

function restoreAnchor() {
  if (!anchor || anchor.style.getPropertyValue('anchor-name') !== `--${id}`) return;
  if (anchorName) anchor.style.setProperty('anchor-name', anchorName);
  else anchor.style.removeProperty('anchor-name');
}

function pointWithin(node, event) {
  if (!node) return false;
  const rect = node.getBoundingClientRect();
  return event.clientX >= rect.left && event.clientX < rect.right &&
    event.clientY >= rect.top && event.clientY < rect.bottom;
}

function inside(node, event) {
  return surface.contains(node) && (node !== surface || !isModal() || pointWithin(surface, event));
}

function onClickCapture(event) {
  if (event.detail <= 0 || performance.now() > ignoreClickUntil) return;
  // After a drag that dismissed the menu, the browser can retarget the click
  // to content beneath it. The next pointerdown disarms this guard.
  ignoreClickUntil = 0;
  event.preventDefault();
  event.stopImmediatePropagation();
}

function onClick(event) {
  if (event.button !== 0) return;
  const control = trigger();
  if (control?.contains(event.target)) {
    if (event.defaultPrevented || disabled(control)) return;
    request(!isOpen(), event.detail === 0 ? 'first' : 'pointer');
    return;
  }
  if (!isOpen() || !inside(event.target, event)) return;
  const row = rowOf(event.target);
  if (disabled(row) || (event.defaultPrevented && !row.matches(actionRowSelector))) return;
  if (row.matches(branchSelector) || submenus.handleBack(row)) return;
  if (!row.hasAttribute('data-astryx-menu-keep-open')) {
    // Do not replace or prevent the anchor's default navigation.
    request(false);
  }
}

function onAuxClick(event) {
  if (!isOpen() || event.button !== 1 || !inside(event.target, event)) return;
  const row = rowOf(event.target);
  if (!disabled(row) && row.matches(actionRowSelector) && row.matches('a[href]:not([data-astryx-menu-keep-open])')) request(false);
}

function onRowHover(event) {
  const row = rowOf(event.target);
  if (!pressed && isOpen() && row?.matches(`${actionRowSelector},[role="menuitemcheckbox"],[role="menuitemradio"]`)) {
    focusActionRowOnHover(row, event);
  }
}

function isInScroller(node) {
  for (let parent = node.parentElement; parent; parent = parent.parentElement) {
    const style = getComputedStyle(parent);
    if ((/auto|scroll/.test(style.overflowY) && parent.scrollHeight > parent.clientHeight) ||
        (/auto|scroll/.test(style.overflowX) && parent.scrollWidth > parent.clientWidth)) return true;
  }
  return false;
}

function onDown(event) {
  if (!event.isPrimary) {
    if (pressed?.id !== event.pointerId) clearPressed();
    return;
  }
  if (event.button !== 0) return;
  clearPressed();
  pendingOpen = undefined;
  requestedClose = false;
  const control = trigger();
  const mouse = event.pointerType === 'mouse';
  const modified = event.shiftKey || event.ctrlKey || event.altKey || event.metaKey;
  if (!control?.contains(event.target)) {
    if (!isOpen()) return;
    if (!inside(event.target, event)) {
      request(false);
    } else if (!event.defaultPrevented && mouse && !modified && rowOf(event.target)) {
      const row = rowOf(event.target);
      pressed = {id: event.pointerId, mouse, opened: true, tracking: true, startRow: row};
      lightRow(disabled(row) ? null : row);
    }
    return;
  }
  if (event.defaultPrevented || disabled(control) || isSheet() || (mouse && modified)) return;
  if (isOpen()) {
    if (mouse) {
      request(false);
      pressed = {id: event.pointerId, closing: true};
      event.preventDefault();
    }
    return;
  }
  const pointerModel = surface.dataset.menuPresentation === 'popover';
  const press = pressed = {id: event.pointerId, x: event.clientX, y: event.clientY, mouse, pointerModel};
  const openFromPress = () => {
    press.opened = true;
    press.openedAt = performance.now();
    request(true, 'pointer');
  };
  const delay = mouse ? 0 : pointerModel ? 500 : isInScroller(control) ? 150 : 0;
  if (delay) press.timer = setTimeout(openFromPress, delay);
  else openFromPress();
  if (mouse) event.preventDefault();
}

const hit = event => doc.elementFromPoint(event.clientX, event.clientY);
const drift = event => Math.hypot(event.clientX - pressed.x, event.clientY - pressed.y);
const pickable = () => pressed.tracking || ((pressed.mouse || pressed.pointerModel) && performance.now() - pressed.openedAt >= 300);
function onMove(event) {
  if (pressed?.id !== event.pointerId || pressed.closing) return;
  if (!pressed.opened) {
    if (drift(event) > 13) clearPressed();
    return;
  }
  const node = hit(event);
  if (pressed.mouse || pressed.pointerModel) pressed.tracking ||= inside(node, event);
  else {
    // UIMenu measures from the first position delivered after the open.
    pressed.handoff ??= {x: event.clientX, y: event.clientY};
    pressed.tracking ||= Math.hypot(event.clientX - pressed.handoff.x, event.clientY - pressed.handoff.y) >= 10;
  }
  const row = rowOf(node);
  if (isOpen() && pressed.tracking) {
    const enabled = disabled(row) ? null : row;
    lightRow(enabled);
    focus(enabled ?? submenus.activeList());
  }
}

function endPress(event) {
  if (pressed?.id !== event.pointerId) return;
  if (pressed.closing && event.type === 'pointerup') ignoreClickUntil = performance.now() + 500;
  if (pressed.opened && event.type === 'pointerup') {
    const node = hit(event);
    const row = rowOf(node);
    if (pressed.startRow && row === pressed.startRow) {
      // Let a normal row click keep its browser activation and event data.
      clearPressed();
      return;
    }
    const outside = !inside(node, event) && !pointWithin(trigger(), event);
    const canPick = isOpen() && pickable();
    const mouse = pressed.mouse;
    clearPressed();
    ignoreClickUntil = performance.now() + 500;
    if (canPick && !disabled(row)) {
      const {button, clientX, clientY, screenX, screenY, ctrlKey, shiftKey, altKey, metaKey} = event;
      row.dispatchEvent(new MouseEvent('click', {
        bubbles: true, cancelable: true, composed: true,
        button, clientX, clientY, screenX, screenY, ctrlKey, shiftKey, altKey, metaKey,
      }));
    } else if (canPick && mouse && outside) request(false);
    return;
  }
  clearPressed();
}

function tabWithin(event) {
  const controls = region => [...surface.querySelectorAll(`[data-menu-region="${region}"] :is(button,input,select,textarea,a[href],[tabindex],[contenteditable="true"])`)]
    .filter(node => node.tabIndex >= 0 && !disabled(node) && visible(node));
  const stop = submenus.activeList();
  const all = [...controls('header'), stop, ...controls('footer')];
  const isFromMenu = root().contains(event.target);
  const active = isFromMenu ? stop : all.find(node => node.contains(event.target));
  const index = all.indexOf(active ?? stop);
  event.preventDefault();
  submenus.closeFlyouts();
  if (all.length === 1 && stop.contains(doc.activeElement)) return;
  const step = event.shiftKey ? -1 : 1;
  focus(all[(index + step + all.length) % all.length]);
  if (!surface.contains(doc.activeElement)) focus(stop);
}

function onKey(event) {
  if (event.defaultPrevented || event.isComposing) return;
  const {key, target} = event;
  const control = trigger();
  if (!control) return;
  if (control.contains(target)) {
    if (!disabled(control) && ['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(key)) {
      if (event.altKey || event.ctrlKey || event.metaKey) return;
      event.preventDefault();
      if (event.repeat) return;
      const arrow = key.startsWith('Arrow');
      const mode = key === 'ArrowUp' ? 'last' : 'first';
      if (isOpen() && arrow) focusEntry(submenus.activeList(), mode);
      else request(!isOpen(), mode);
      return;
    }
  }
  if (!isOpen() || (!surface.contains(target) && !control?.contains(target))) return;
  if (submenus.handleKey(event)) return;
  const level = levelOf(target);
  const row = rowOf(target);
  if (key === 'Escape') {
    event.preventDefault();
    request(false);
    return;
  }
  if (key === 'Tab') {
    if (isModal()) tabWithin(event);
    else request(false);
    return;
  }
  if (!level || level.closest('[data-menu-list],.astryx-context-menu') !== surface) return;
  if (isActivationKey(event)) {
    if (row?.matches(actionRowSelector)) {
      activateActionRow(row, event);
      return;
    }
    if (key === 'Enter' && !event.repeat && row?.matches('a[href]') && !disabled(row)) return;
    event.preventDefault();
    if (!event.repeat && !disabled(row)) row.click();
    return;
  }
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const items = rows(level);
  if (!items.length) return;
  const index = items.indexOf(row);
  let next;
  switch (key) {
    case 'ArrowDown': next = (index + 1) % items.length; break;
    case 'ArrowUp': next = index < 0 ? items.length - 1 : (index + items.length - 1) % items.length; break;
    case 'Home': next = 0; break;
    case 'End': next = items.length - 1; break;
    default: {
      if ([...key].length !== 1) return;
      const letter = key.toLocaleLowerCase();
      for (let offset = 1; offset <= items.length; offset++) {
        const candidate = (index + offset) % items.length;
        const name = items[candidate].getAttribute('aria-label') ?? items[candidate].textContent;
        if (name.trim().toLocaleLowerCase().startsWith(letter)) { next = candidate; break; }
      }
      if (next === undefined) return;
    }
  }
  event.preventDefault();
  focus(items[next]);
  items[next].scrollIntoView({block: 'nearest', inline: 'nearest'});
}

const observer = new MutationObserver(sync);
observer.observe(surface, {attributes: true, attributeFilter: ['data-menu-controlled', 'data-menu-list', 'data-menu-presentation', 'data-menu-regions', 'data-menu-width', 'data-menu-max-height', 'data-menu-diagnostic']});
listen(compact, 'change', sync);
listen(doc, 'click', onClickCapture, {capture: true});
submenus = createSubMenus({surface, root, trigger, isOpen, isSheet, listen});
listen(doc, 'click', onClick);
listen(doc, 'auxclick', onAuxClick);
listen(surface, 'pointermove', onRowHover, {capture: true});
listen(doc, 'keydown', onKey);
listen(doc, 'pointerdown', () => { ignoreClickUntil = 0; }, {capture: true});
listen(doc, 'pointerdown', onDown);
listen(doc, 'pointermove', onMove);
listen(doc, 'pointerup', endPress);
listen(doc, 'pointercancel', endPress);
listen(win, 'blur', clearPressed);
listen(doc, 'touchmove', event => {
  if (pressed?.opened && !pressed.mouse && isOpen() && event.cancelable) event.preventDefault();
}, {passive: false});
listen(doc, 'contextmenu', event => {
  if (pressed?.opened && trigger()?.contains(event.target)) event.preventDefault();
});
listen(surface, 'focusin', () => { if (isOpen()) engageModal(); });
try {
  sync();
  await dioxus.recv();
} finally {
  listeners.abort();
  observer.disconnect();
  cancelAnimationFrame(pendingFrame);
  clearPressed();
  submenus.destroy();
  releaseModal();
  restoreAnchor();
}
