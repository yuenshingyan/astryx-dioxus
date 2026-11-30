const id = await dioxus.recv();
const panel = document.querySelector(`[data-astryx-drawer-owner="${CSS.escape(id)}"]`);
if (!panel) return;

const lifetime = new AbortController();
const {signal} = lifetime;
const requested = () => panel.dataset.open === 'true';
const presented = () => document.querySelectorAll('.astryx-drawer[data-drawer-order]');
const lastOrder = () => Math.max(0, ...Array.from(presented(), node => Number(node.dataset.drawerOrder)));
const isTop = () => panel.hasAttribute('data-drawer-order') && Number(panel.dataset.drawerOrder) === lastOrder();
let host;
let opener;
let phase = 'closed';
let cycle = 0;
let scrimPress;
let lastPointer;
const heldPresses = new Set();
const heldTouches = new Set();
let heldRelease;
const compatibilityClickMs = 800;

const moving = () => panel.getAnimations?.().filter(animation => animation.transitionProperty === 'transform') ?? [];
const afterMotion = (animations, done) => {
  const current = ++cycle;
  if (!animations.length) done();
  else Promise.allSettled(animations.map(animation => animation.finished)).then(() => {
    if (current === cycle) done();
  });
};

function presentHost() {
  if (host === 'modal') {
    panel.showModal();
    panel.setAttribute('aria-modal', 'true');
    panel.setAttribute('data-drawer-modal', '');
  } else if (host === 'popover') {
    panel.setAttribute('popover', 'manual');
    panel.showPopover();
  } else panel.show();
  panel.dataset.drawerOrder = String(lastOrder() + 1);
  const target = Array.from(panel.querySelectorAll('[data-autofocus]'))
    .find(node => node.closest('dialog') === panel);
  // The wrapper is also the native dialog fallback; manual popovers may
  // leave focus on the trigger if not explicitly directed inside.
  panel.querySelector('.astryx-drawer__content')?.focus({preventScroll: true});
  target?.focus({preventScroll: true});
}

function releaseHost() {
  if (host === 'popover') {
    if (panel.matches(':popover-open')) panel.hidePopover();
    panel.removeAttribute('popover');
  } else if (panel.open) panel.close();
}

function show(settled) {
  if (phase === 'closed') {
    opener = document.activeElement;
    host = panel.dataset.hasScrim === 'true' ? 'modal'
      : typeof panel.showPopover === 'function' ? 'popover' : 'dialog';
    panel.setAttribute('data-drawer-present', '');
    presentHost();
    if (!settled) getComputedStyle(panel).transform;
  } else if (!isTop()) {
    // Reversing an exit beneath a newer drawer must also renew native paint
    // order. A stack counter alone would send Escape to a covered panel.
    releaseHost();
    presentHost();
  }
  phase = 'opening';
  panel.setAttribute('data-drawer-entered', '');
  const animations = moving();
  if (animations.length && matchMedia('(pointer: coarse)').matches) {
    panel.setAttribute('data-drawer-hold', '');
  }
  afterMotion(animations, () => {
    phase = 'open';
    panel.removeAttribute('data-drawer-hold');
  });
}

function hide() {
  ++cycle;
  const active = document.activeElement;
  const restore = isTop() || !panel.isConnected;
  // Hide before returning to the ordinary containing block, not a frame later.
  for (const name of ['present', 'entered', 'hold', 'modal', 'order']) {
    panel.removeAttribute(`data-drawer-${name}`);
  }
  panel.removeAttribute('aria-modal');
  releaseHost();
  phase = 'closed';
  host = undefined;
  if (restore && opener?.isConnected && (panel.isConnected ||
      active === document.body || !active?.isConnected)) opener.focus({preventScroll: true});
  opener = undefined;
}

function sync(settled = false) {
  if (!panel.isConnected) return;
  if (requested()) {
    if (phase === 'closed' || phase === 'closing') show(settled);
  } else if (phase === 'opening' || phase === 'open') {
    phase = 'closing';
    panel.removeAttribute('data-drawer-hold');
    panel.removeAttribute('data-drawer-entered');
    scrimPress = undefined;
    afterMotion(moving(), hide);
  }
}

function requestClose() {
  if (requested() && panel.dataset.purpose !== 'required') dioxus.send(true);
}

window.addEventListener('keydown', event => {
  if (event.key !== 'Escape' || event.isComposing || event.defaultPrevented || !isTop()) return;
  event.preventDefault();
  if (!event.repeat) requestClose();
}, {signal});
panel.addEventListener('cancel', event => {
  if (event.target !== panel) return;
  event.preventDefault();
  if (isTop()) requestClose();
}, {signal});

function onScrim(event) {
  if (host !== 'modal' || event.target !== panel) return false;
  const {left, right, top, bottom} = panel.getBoundingClientRect();
  return event.clientX < left || event.clientX >= right || event.clientY < top || event.clientY >= bottom;
}
panel.addEventListener('pointerdown', event => {
  if (event.isPrimary) {
    scrimPress = event.button === 0 && onScrim(event) ? {id: event.pointerId, endedOnScrim: false} : undefined;
  }
}, {signal, capture: true});
panel.addEventListener('pointerup', event => {
  if (scrimPress?.id === event.pointerId) scrimPress.endedOnScrim = onScrim(event);
}, {signal, capture: true});
panel.addEventListener('pointercancel', event => {
  if (scrimPress?.id === event.pointerId) scrimPress = undefined;
}, {signal, capture: true});
panel.addEventListener('click', event => {
  if (!event.defaultPrevented && event.detail > 0 && scrimPress?.endedOnScrim &&
      (!event.pointerType || scrimPress.id === event.pointerId) && onScrim(event) &&
      isTop() && requested() && panel.dataset.purpose === 'info') dioxus.send(true);
  scrimPress = undefined;
}, {signal});

// Track hardware rather than the media query's primary pointer alone. Do not
// use inert/pointer-events:none: keys and AT need to work during entry, and a
// blocked finger must not click through to the page under a non-modal panel.
const capture = {signal, capture: true, passive: false};
function consume(event) {
  event.preventDefault();
  event.stopImmediatePropagation();
}
const holdsAt = target => panel.hasAttribute('data-drawer-hold') && isTop() &&
  (host === 'modal' || panel.contains(target));
window.addEventListener('pointerdown', event => {
  heldPresses.delete(event.pointerId);
  heldRelease = undefined;
  const isMouse = event.pointerType === 'mouse';
  if (!isMouse) lastPointer = event.pointerType;
  if (!holdsAt(event.target) || (isMouse && lastPointer === 'mouse')) {
    if (isMouse) lastPointer = 'mouse';
    return;
  }
  heldPresses.add(event.pointerId);
  scrimPress = undefined;
  consume(event);
}, capture);
window.addEventListener('pointermove', event => {
  if (event.pointerType !== 'mouse' || !event.buttons) lastPointer = event.pointerType;
  if (heldPresses.has(event.pointerId)) consume(event);
}, capture);
for (const type of ['pointerup', 'pointercancel']) {
  window.addEventListener(type, event => {
    if (!heldPresses.delete(event.pointerId)) return;
    heldRelease = {id: event.pointerId, until: performance.now() + compatibilityClickMs};
    consume(event);
  }, capture);
}
window.addEventListener('touchstart', event => {
  // A touch's original target remains stable even when the panel moves.
  // Keep tracking it after entrance finishes so lifting cannot activate it.
  let isHeld = false;
  for (const touch of event.changedTouches) {
    heldTouches.delete(touch.identifier);
    if (holdsAt(touch.target)) {
      heldTouches.add(touch.identifier);
      isHeld = true;
    }
  }
  if (isHeld) event.stopImmediatePropagation();
}, capture);
for (const type of ['touchmove', 'touchend', 'touchcancel']) {
  window.addEventListener(type, event => {
    if (!Array.from(event.changedTouches).some(touch => heldTouches.has(touch.identifier))) return;
    if (type !== 'touchmove') {
      for (const touch of event.changedTouches) heldTouches.delete(touch.identifier);
      heldRelease = {id: heldRelease?.id, until: performance.now() + compatibilityClickMs};
    }
    // Preserve pinch zoom; only suppress a single held finger's pan.
    if (type === 'touchend' || (type === 'touchmove' && event.touches.length === 1)) consume(event);
    else event.stopImmediatePropagation();
  }, capture);
}
window.addEventListener('click', event => {
  // Older engines deliver a touch click as MouseEvent without a pointer id.
  // Do not swallow a keyboard or assistive-technology click.
  if (event.detail === 0 || !heldRelease || performance.now() > heldRelease.until ||
      (event.pointerType && event.pointerId !== heldRelease.id)) return;
  heldRelease = undefined;
  consume(event);
}, capture);

const observer = new MutationObserver(() => sync());
observer.observe(panel, {attributes: true, attributeFilter: ['data-open']});
try {
  sync(true);
  await dioxus.recv();
} finally {
  observer.disconnect();
  lifetime.abort();
  if (phase !== 'closed') hide();
}
