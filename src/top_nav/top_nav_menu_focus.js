const id = await dioxus.recv();
const menu = document.getElementById(id);
const trigger = document.getElementById(`${id}-trigger`);
if (!menu || !trigger) return;
const nav = trigger.closest('.astryx-top-nav');
const peerEvent = 'astryx-top-nav-menu-open';
const focusFirst = () => {
  (menu.querySelector('[role="menuitem"]:not([aria-disabled="true"])') ?? menu).focus({preventScroll: true});
};
let hoverTimer;
let isHoverOpen = false;
const clearHoverTimer = () => clearTimeout(hoverTimer);
const onToggle = () => {
  if (!menu.matches(':popover-open')) {
    isHoverOpen = false;
    clearHoverTimer();
    return;
  }
  nav?.dispatchEvent(new CustomEvent(peerEvent, {detail: menu}));
  if (!isHoverOpen) focusFirst();
};
const onPeerOpen = event => {
  if (event.detail === menu) return;
  clearHoverTimer();
  if (menu.dataset.open === 'true') dioxus.send(false);
};
const onEnter = event => {
  if (event.pointerType !== 'mouse') return;
  clearHoverTimer();
  if (event.currentTarget !== trigger || menu.dataset.open === 'true') return;
  hoverTimer = setTimeout(() => {
    isHoverOpen = true;
    dioxus.send(true);
  }, 150);
};
const onLeave = event => {
  if (event.pointerType !== 'mouse') return;
  clearHoverTimer();
  if (isHoverOpen) hoverTimer = setTimeout(() => dioxus.send(false), 200);
};
const onActivate = event => {
  clearHoverTimer();
  if (!isHoverOpen || !menu.matches(':popover-open')) return;
  // A click on a hover preview makes it persistent and moves focus into it.
  event.stopPropagation();
  isHoverOpen = false;
  focusFirst();
};
const onTab = event => {
  if (event.defaultPrevented || event.key !== 'Tab' || !menu.contains(event.target)) return;
  trigger.focus({preventScroll: true});
  dioxus.send(true);
};
menu.addEventListener('toggle', onToggle);
document.addEventListener('keydown', onTab);
if (nav) {
  nav.addEventListener(peerEvent, onPeerOpen);
  trigger.addEventListener('click', onActivate, true);
  for (const node of [trigger, menu]) {
    node.addEventListener('pointerenter', onEnter);
    node.addEventListener('pointerleave', onLeave);
  }
}
try { await dioxus.recv(); }
finally {
  clearHoverTimer();
  nav?.removeEventListener(peerEvent, onPeerOpen);
  trigger.removeEventListener('click', onActivate, true);
  for (const node of [trigger, menu]) {
    node.removeEventListener('pointerenter', onEnter);
    node.removeEventListener('pointerleave', onLeave);
  }
  menu.removeEventListener('toggle', onToggle);
  document.removeEventListener('keydown', onTab);
}
