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
let pickTimer;
let lastRelease;
let isHoverOpen = false;
let suppressHoverUntil = 0;
const clearHoverTimer = () => clearTimeout(hoverTimer);
const onBeforeToggle = event => {
  if (event.newState !== 'closed') return;
  // Closing an overlapping panel can expose the trigger under a stationary mouse.
  suppressHoverUntil = performance.now() + 300;
  isHoverOpen = false;
  clearHoverTimer();
  clearTimeout(pickTimer);
  lastRelease = undefined;
};
const onToggle = () => {
  if (!menu.matches(':popover-open')) return;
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
  if (event.currentTarget !== trigger || menu.dataset.open === 'true' ||
      performance.now() < suppressHoverUntil) return;
  hoverTimer = setTimeout(() => {
    isHoverOpen = true;
    dioxus.send(true);
  }, 150);
};
const onLeave = event => {
  if (event.pointerType !== 'mouse') return;
  if (event.currentTarget === trigger) suppressHoverUntil = 0;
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
const getRow = event => event.target.closest?.('[role="menuitem"]');
const onPointerUp = event => {
  lastRelease = {row: getRow(event), pointerType: event.pointerType};
};
const onPick = event => {
  const row = getRow(event);
  // Older browsers expose a MouseEvent for click; a zero-detail click is
  // keyboard or programmatic activation, not the previous pointer release.
  const pointerType = event.pointerType || (event.detail > 0 && (
    (lastRelease && lastRelease.row === row && lastRelease.pointerType) ||
    (event.sourceCapabilities?.firesTouchEvents ? 'touch' : 'mouse')
  ));
  lastRelease = undefined;
  if (pointerType === 'mouse' || row?.closest('[role="menu"]') !== menu ||
      row.matches('[aria-disabled="true"], [data-top-nav-keep-open="true"]')) return;
  // Let the row handle activation first. Preventing navigation does not cancel
  // dismissal; a result-reporting action opts out through should_keep_open.
  clearTimeout(pickTimer);
  pickTimer = setTimeout(() => {
    if (!trigger.isConnected || !menu.matches(':popover-open')) return;
    trigger.focus({preventScroll: true});
    dioxus.send(false);
  }, 0);
};
const onTab = event => {
  if (event.defaultPrevented || event.key !== 'Tab' || !menu.contains(event.target)) return;
  trigger.focus({preventScroll: true});
  dioxus.send(true);
};
menu.addEventListener('beforetoggle', onBeforeToggle);
menu.addEventListener('toggle', onToggle);
menu.addEventListener('pointerup', onPointerUp, true);
menu.addEventListener('click', onPick, true);
document.addEventListener('keydown', onTab);
nav?.addEventListener(peerEvent, onPeerOpen);
trigger.addEventListener('click', onActivate, true);
for (const node of [trigger, menu]) {
  node.addEventListener('pointerenter', onEnter);
  node.addEventListener('pointerleave', onLeave);
}
try { await dioxus.recv(); }
finally {
  clearHoverTimer();
  clearTimeout(pickTimer);
  nav?.removeEventListener(peerEvent, onPeerOpen);
  trigger.removeEventListener('click', onActivate, true);
  for (const node of [trigger, menu]) {
    node.removeEventListener('pointerenter', onEnter);
    node.removeEventListener('pointerleave', onLeave);
  }
  menu.removeEventListener('beforetoggle', onBeforeToggle);
  menu.removeEventListener('toggle', onToggle);
  menu.removeEventListener('pointerup', onPointerUp, true);
  menu.removeEventListener('click', onPick, true);
  document.removeEventListener('keydown', onTab);
}
