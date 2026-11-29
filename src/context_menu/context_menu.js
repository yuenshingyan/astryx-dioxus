const id = await dioxus.recv();
const menu = document.getElementById(id);
const trigger = document.getElementById(`${id}-trigger`);
if (!menu || !trigger || typeof menu.showPopover !== 'function') return;

const selector = '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]';
const isOpen = () => menu.matches(':popover-open');
const isDisabled = () => trigger.dataset.contextMenuDisabled === 'true';
const listeners = new AbortController();
const listen = (node, event, callback, options) => node.addEventListener(event, callback, {...options, signal: listeners.signal});
const submenus = createSubMenus({surface: menu, root: () => menu, trigger: () => menu, isOpen, listen});
let returnFocus;
const open = (x, y, origin) => {
  returnFocus = origin instanceof HTMLElement ? origin : trigger;
  menu.style.left = `${x}px`;
  menu.style.top = `${y}px`;
  if (!isOpen()) {
    submenus.menuOpened();
    menu.showPopover({source: trigger});
  }
  const rect = menu.getBoundingClientRect();
  menu.style.left = `${Math.max(0, Math.min(x, document.documentElement.clientWidth - rect.width))}px`;
  menu.style.top = `${Math.max(0, Math.min(y, document.documentElement.clientHeight - rect.height))}px`;
  const first = [...menu.querySelectorAll(selector)].find(row =>
    row.closest('[role="menu"]') === menu && !row.closest('[hidden],[inert]') && row.getClientRects().length);
  (first ?? menu).focus({preventScroll: true});
};
const context = event => {
  if (event.defaultPrevented || isDisabled() || event.pointerType === 'touch') return;
  event.preventDefault();
  const origin = trigger.contains(document.activeElement) ? document.activeElement : trigger;
  open(event.clientX, event.clientY, origin);
};
const key = event => {
  if (event.defaultPrevented || event.isComposing) return;
  if (!isDisabled() && trigger.contains(event.target) &&
      (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))) {
    event.preventDefault();
    const rect = event.target.getBoundingClientRect();
    open(rect.left, rect.bottom, event.target);
  } else if (isOpen() && event.target.closest?.('.astryx-context-menu') === menu) {
    if (submenus.handleKey(event)) return;
    if (event.key === 'Tab') {
      returnFocus?.focus({preventScroll: true});
      menu.hidePopover();
    } else if (isActivationKey(event) && event.target.closest('[role="menu"]') === menu && event.target.matches(actionRowSelector)) {
      activateActionRow(event.target, event);
    }
  }
};
// Consume held activation keys before the shared menu's document listener.
const preventRepeatActivation = event => {
  if (isOpen() && event.repeat && (event.key === 'Enter' || event.key === ' ') &&
      event.target.matches?.(selector) && event.target.closest('[role="menu"]') === menu) {
    event.preventDefault();
  }
};
const select = event => {
  if (!isOpen()) return;
  const row = event.target.closest?.(selector);
  if (!row || row.closest('[data-menu-list],.astryx-context-menu') !== menu ||
      row.hasAttribute('data-dropdown-sub-menu-trigger') || submenus.handleBack(row)) return;
  const isAction = row.matches(actionRowSelector);
  if (event.type === 'auxclick') {
    if (!isAction || event.button !== 1 || !row.matches('a[href]')) return;
  } else if (event.button !== 0 || (!isAction && event.defaultPrevented)) return;
  if (!row.matches('[aria-disabled="true"],:disabled,[data-astryx-menu-keep-open]')) {
    returnFocus?.focus({preventScroll: true});
    menu.hidePopover();
  }
};
const hover = event => {
  const row = event.target.closest?.(actionRowSelector);
  if (isOpen() && row?.closest('[data-menu-list],.astryx-context-menu') === menu) focusActionRowOnHover(row, event);
};
const beforeToggle = event => {
  if (event.newState !== 'closed') return;
  const restoreFocus = menu.contains(document.activeElement);
  submenus.closeLevels();
  if (restoreFocus) returnFocus?.focus({preventScroll: true});
};
const toggle = event => dioxus.send(event.newState === 'open');
const observer = new MutationObserver(() => { if (isDisabled() && isOpen()) menu.hidePopover(); });
observer.observe(trigger, {attributes: true, attributeFilter: ['data-context-menu-disabled']});
trigger.addEventListener('contextmenu', context);
menu.addEventListener('keydown', preventRepeatActivation);
menu.addEventListener('beforetoggle', beforeToggle);
menu.addEventListener('toggle', toggle);
document.addEventListener('keydown', key);
document.addEventListener('click', select);
document.addEventListener('auxclick', select);
menu.addEventListener('pointermove', hover, true);
try { await dioxus.recv(); }
finally {
  observer.disconnect();
  listeners.abort();
  submenus.destroy();
  trigger.removeEventListener('contextmenu', context);
  menu.removeEventListener('keydown', preventRepeatActivation);
  menu.removeEventListener('beforetoggle', beforeToggle);
  menu.removeEventListener('toggle', toggle);
  document.removeEventListener('keydown', key);
  document.removeEventListener('click', select);
  document.removeEventListener('auxclick', select);
  menu.removeEventListener('pointermove', hover, true);
  if (isOpen()) menu.hidePopover();
}
