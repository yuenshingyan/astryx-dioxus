const id = await dioxus.recv();
const menu = document.getElementById(id);
const rows = document.getElementById(`${id}-rows`);
const title = document.getElementById(`${id}-title`);
const handle = menu?.querySelector('.astryx-context-menu__handle');
if (!menu || !rows || !title || !handle || typeof menu.showPopover !== 'function') return;

const trigger = () => document.getElementById(`${id}-trigger`);
const selector = '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]';
const owns = node => node?.closest?.('[data-menu-list],.astryx-context-menu') === menu;
const isOpen = () => menu.matches(':popover-open');
const isDisabled = () => menu.dataset.menuDisabled === 'true';
const isSheet = () => menu.hasAttribute('data-menu-sheet');
const focus = node => node?.focus({preventScroll: true});
const listeners = new AbortController();
const listen = (node, event, callback, options) => node.addEventListener(event, callback, {...options, signal: listeners.signal});
const submenus = createSubMenus({surface: menu, root: () => rows, trigger: () => rows, isOpen, isSheet, listen});
const coarse = matchMedia('(pointer: coarse)');
const madeInert = [];
const holdTime = 500;
let press;
let suppressClickUntil = 0;
let returnFocus;
let cursor;

function focusEntry() {
  const first = [...rows.querySelectorAll(selector)].find(row => row.closest('[role="menu"]') === rows &&
    !row.closest('[hidden],[inert]') && row.getClientRects().length && getComputedStyle(row).visibility === 'visible');
  focus(first ?? rows);
}

function engageModal() {
  // Record only the siblings this sheet made inert.
  for (let node = menu; node.parentElement && node !== document.body; node = node.parentElement) {
    for (const peer of node.parentElement.children) {
      if (peer !== node && peer instanceof HTMLElement && !peer.inert) {
        peer.inert = true;
        madeInert.push(peer);
      }
    }
  }
}

function releaseModal() {
  for (const peer of madeInert.splice(0)) peer.inert = false;
}

function resolvesToSheet() {
  if (menu.dataset.menuPresentation === 'sheet') return true;
  if (menu.dataset.menuPresentation !== 'adaptive' || !coarse.matches) return false;
  const value = getComputedStyle(menu).getPropertyValue('--astryx-breakpoint-md').trim();
  const md = /^(?:\d*\.)?\d+px$/.test(value) && parseFloat(value) > 0 ? value : '768px';
  return matchMedia(`(width < ${md}), (height < 500px)`).matches;
}

function place() {
  const control = trigger();
  if (!cursor || !control || isSheet()) return;
  const bounds = control.getBoundingClientRect();
  const rect = menu.getBoundingClientRect();
  const viewport = document.documentElement;
  const x = bounds.left + cursor.x;
  const y = bounds.top + cursor.y;
  const left = x + rect.width > viewport.clientWidth ? x - rect.width : x;
  const top = y + rect.height > viewport.clientHeight ? y - rect.height : y;
  menu.style.left = `${Math.max(0, Math.min(left, viewport.clientWidth - rect.width))}px`;
  menu.style.top = `${Math.max(0, Math.min(top, viewport.clientHeight - rect.height))}px`;
}

function updateTitle() {
  if (!isSheet()) return;
  const view = submenus.activeList();
  const branch = document.getElementById(view.getAttribute('aria-labelledby'));
  const label = (branch?.querySelector('.astryx-item__label') ?? branch)?.textContent ?? rows.getAttribute('aria-label');
  if (title.textContent !== label) title.textContent = label;
}

function sync() {
  if (isDisabled()) {
    clearPress();
    if (isOpen()) menu.hidePopover();
  }
  const sheet = resolvesToSheet();
  const changed = sheet !== isSheet();
  if (changed) {
    submenus.closeLevels();
    releaseModal();
    menu.style.removeProperty('left');
    menu.style.removeProperty('top');
    menu.toggleAttribute('data-menu-sheet', sheet);
    if (sheet) {
      menu.setAttribute('role', 'dialog');
      menu.setAttribute('aria-modal', 'true');
      menu.setAttribute('aria-labelledby', title.id);
    } else {
      menu.removeAttribute('role');
      menu.removeAttribute('aria-modal');
      menu.removeAttribute('aria-labelledby');
    }
    title.hidden = handle.hidden = !sheet;
  }
  updateTitle();
  const width = isSheet() ? null : menu.dataset.menuWidth;
  const isBoundedWidth = width && CSS.supports('min-inline-size', `min(${width}, 100dvi)`);
  if (isBoundedWidth) menu.style.setProperty('--_context-menu-width', width);
  else menu.style.removeProperty('--_context-menu-width');
  if (width && !isBoundedWidth && CSS.supports('min-inline-size', width)) {
    menu.style.minInlineSize = width;
  } else menu.style.removeProperty('min-inline-size');
  if (isOpen()) {
    place();
    if (changed) {
      focusEntry();
      if (sheet) engageModal();
    }
  }
}

function open(x, y, origin) {
  const control = trigger();
  if (!control || isDisabled()) return false;
  const rect = control.getBoundingClientRect();
  cursor = {x: x - rect.left, y: y - rect.top};
  sync();
  if (isOpen()) {
    submenus.closeLevels();
    focusEntry();
    return true;
  }
  returnFocus = origin instanceof HTMLElement ? origin : control;
  submenus.menuOpened();
  menu.showPopover({source: control});
  if (!isOpen()) return false;
  place();
  focusEntry();
  if (isSheet()) engageModal();
  dioxus.send(true);
  return true;
}

function context(event) {
  const control = trigger();
  if (!control?.contains(event.target) || event.defaultPrevented || isDisabled()) return;
  event.preventDefault();
  // The touch sequence, not the browser's compatibility event, owns invocation.
  if (event.pointerType === 'touch' || press || performance.now() < suppressClickUntil) return;
  const origin = control.contains(document.activeElement) ? document.activeElement : control;
  const rect = origin.getBoundingClientRect();
  const keyboard = !event.clientX && !event.clientY && !event.detail && !event.pointerType;
  open(keyboard ? rect.left : event.clientX, keyboard ? rect.bottom : event.clientY, origin);
}

function clearPress() {
  clearTimeout(press?.timer);
  press = undefined;
}

function fireHold() {
  if (press && !press.opened) press.opened = open(press.x, press.y, trigger());
}

function touchStart(event) {
  clearPress();
  if (isDisabled() || event.defaultPrevented || event.touches.length !== 1 || !trigger()?.contains(event.target)) return;
  const touch = event.touches[0];
  press = {id: touch.identifier, x: touch.clientX, y: touch.clientY, start: event.timeStamp, timer: setTimeout(fireHold, holdTime)};
}

function touchMove(event) {
  if (!press || press.opened) return;
  const touch = [...event.touches].find(touch => touch.identifier === press.id);
  if (!touch || Math.abs(touch.clientX - press.x) > 10 || Math.abs(touch.clientY - press.y) > 10) clearPress();
}

function touchEnd(event) {
  if (!press || ![...event.changedTouches].some(touch => touch.identifier === press.id)) return;
  if (event.type === 'touchend' && event.timeStamp - press.start >= holdTime) fireHold();
  if (press?.opened) {
    suppressClickUntil = performance.now() + holdTime;
    if (event.cancelable) event.preventDefault();
  }
  clearPress();
}

function beforeToggle(event) {
  if (event.newState !== 'closed') return;
  const shouldRestore = menu.contains(document.activeElement) || document.activeElement === document.body;
  submenus.closeLevels();
  releaseModal();
  if (shouldRestore) focus(returnFocus?.isConnected ? returnFocus : trigger());
  returnFocus = undefined;
  dioxus.send(false);
}

function key(event) {
  if (event.defaultPrevented || event.isComposing) return;
  const control = trigger();
  if (!isDisabled() && control?.contains(event.target) &&
      (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))) {
    event.preventDefault();
    if (event.repeat) return;
    const rect = event.target.getBoundingClientRect();
    open(rect.left, rect.bottom, event.target);
  } else if (isOpen() && owns(event.target)) {
    if (submenus.handleKey(event)) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      menu.hidePopover();
    } else if (event.key === 'Tab') {
      if (isSheet()) event.preventDefault();
      else menu.hidePopover();
    }
  }
}

// Run before the shared navigation listener on document. Leave submenu keys
// to the shared submenu controller, including its capture-phase branch keys.
function rowActivation(event) {
  if (!isOpen() || !owns(event.target) || !isActivationKey(event) || event.defaultPrevented || event.isComposing) return;
  const row = event.target.closest?.(selector);
  if (!row || row.closest('[role="menu"]') !== rows) return;
  if (event.repeat) event.preventDefault();
  else if (row.matches(actionRowSelector)) activateActionRow(row, event);
}

function select(event) {
  if (!isOpen() || !owns(event.target)) return;
  const row = event.target.closest?.(selector);
  if (!row || row.hasAttribute('data-dropdown-sub-menu-trigger') || submenus.handleBack(row)) return;
  const isAction = row.matches(actionRowSelector);
  if (event.type === 'auxclick') {
    if (!isAction || event.button !== 1 || !row.matches('a[href]')) return;
  } else if (event.button !== 0 || (!isAction && event.defaultPrevented)) return;
  if (!row.matches('[aria-disabled="true"],:disabled,[data-astryx-menu-keep-open]')) menu.hidePopover();
}

function pointerDown(event) {
  suppressClickUntil = 0;
  if (!isOpen() || press?.opened) return;
  if (!isSheet() && event.button === 2 && trigger()?.contains(event.target)) return;
  const rect = menu.getBoundingClientRect();
  const backdrop = isSheet() && event.target === menu &&
    (event.clientX < rect.left || event.clientX >= rect.right || event.clientY < rect.top || event.clientY >= rect.bottom);
  if (backdrop || !menu.contains(event.target)) menu.hidePopover();
}

const observer = new MutationObserver(sync);
observer.observe(menu, {attributes: true, attributeFilter: ['data-menu-disabled', 'data-menu-presentation', 'data-menu-width']});
observer.observe(rows, {attributes: true, attributeFilter: ['aria-label']});
listen(coarse, 'change', sync);
listen(window, 'resize', sync);
listen(document, 'scroll', () => { if (isOpen()) place(); }, {capture: true, passive: true});
listen(document, 'contextmenu', context);
listen(document, 'touchstart', touchStart, {passive: true});
listen(document, 'touchmove', touchMove, {passive: true});
listen(document, 'touchend', touchEnd, {passive: false});
listen(document, 'touchcancel', touchEnd);
listen(document, 'pointerdown', pointerDown, {capture: true});
listen(document, 'click', event => {
  if (event.detail && (press?.opened || performance.now() < suppressClickUntil)) {
    event.preventDefault();
    event.stopImmediatePropagation();
  }
}, {capture: true});
listen(menu, 'contextmenu', event => event.preventDefault());
listen(menu, 'keydown', rowActivation);
listen(menu, 'beforetoggle', beforeToggle);
listen(menu, 'astryx-sub-menu-visibility', updateTitle, {capture: true});
listen(document, 'keydown', key);
listen(document, 'click', select);
listen(document, 'auxclick', select);
listen(menu, 'pointermove', event => {
  const row = event.target.closest?.(actionRowSelector);
  if (!isSheet() && isOpen() && row && owns(row)) focusActionRowOnHover(row, event);
}, {capture: true});
try {
  sync();
  await dioxus.recv();
} finally {
  listeners.abort();
  observer.disconnect();
  clearPress();
  submenus.destroy();
  releaseModal();
  if (isOpen()) menu.hidePopover();
}
