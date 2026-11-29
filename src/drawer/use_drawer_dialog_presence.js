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
let beganOnScrim = false;
let endedOnScrim = false;
let lastPointer;
let mouseIsLive = false;
const heldPresses = new Set();

const moving = () => panel.getAnimations?.().filter(animation => animation.transitionProperty === 'transform') ?? [];
const afterMotion = (animations, done) => {
  const current = ++cycle;
  if (!animations.length) done();
  else Promise.allSettled(animations.map(animation => animation.finished)).then(() => {
    if (current === cycle) done();
  });
};

function show(settled) {
  if (phase === 'closed') {
    opener = document.activeElement;
    host = panel.dataset.hasScrim === 'true' ? 'modal'
      : typeof panel.showPopover === 'function' ? 'popover' : 'dialog';
    panel.setAttribute('data-drawer-present', '');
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
    if (!settled) getComputedStyle(panel).transform;
  }
  phase = 'opening';
  panel.setAttribute('data-drawer-entered', '');
  const animations = moving();
  if (animations.length && matchMedia('(pointer: coarse)').matches) {
    mouseIsLive = lastPointer === 'mouse';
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
  if (host === 'popover') {
    if (panel.matches(':popover-open')) panel.hidePopover();
    panel.removeAttribute('popover');
  } else if (panel.open) panel.close();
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
    beganOnScrim = endedOnScrim = false;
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
  beganOnScrim = event.button === 0 && onScrim(event);
  endedOnScrim = false;
}, {signal});
panel.addEventListener('pointerup', event => { endedOnScrim = onScrim(event); }, {signal});
panel.addEventListener('pointercancel', () => { beganOnScrim = endedOnScrim = false; }, {signal});
panel.addEventListener('click', event => {
  if (!event.defaultPrevented && beganOnScrim && endedOnScrim && onScrim(event) &&
      isTop() && requested() && panel.dataset.purpose === 'info') dioxus.send(true);
  beganOnScrim = endedOnScrim = false;
}, {signal});

// Track hardware rather than the media query's primary pointer alone. Do not
// use inert/pointer-events:none: keys and AT need to work during entry, and a
// blocked finger must not click through to the page under a non-modal panel.
const capture = {signal, capture: true, passive: false};
function consume(event) {
  event.preventDefault();
  event.stopImmediatePropagation();
}
window.addEventListener('pointerdown', event => {
  heldPresses.delete(event.pointerId);
  lastPointer = event.pointerType;
  if (lastPointer !== 'mouse') mouseIsLive = false;
  if (!panel.hasAttribute('data-drawer-hold') || !isTop() || !panel.contains(event.target)) return;
  if (lastPointer === 'mouse' && mouseIsLive) return;
  heldPresses.add(event.pointerId);
  consume(event);
}, capture);
window.addEventListener('pointermove', event => {
  if (event.pointerType !== 'mouse' || !event.buttons) {
    lastPointer = event.pointerType;
    mouseIsLive = lastPointer === 'mouse';
  }
  if (heldPresses.has(event.pointerId)) consume(event);
}, capture);
window.addEventListener('pointerup', event => {
  if (heldPresses.has(event.pointerId)) consume(event);
}, capture);
window.addEventListener('pointercancel', event => {
  if (heldPresses.delete(event.pointerId)) consume(event);
}, capture);
window.addEventListener('click', event => {
  if (event.detail === 0) return;
  if (heldPresses.delete(event.pointerId)) consume(event);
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
