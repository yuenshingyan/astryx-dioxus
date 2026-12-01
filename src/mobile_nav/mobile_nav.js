const id = await dioxus.recv();
const dialog = document.querySelector(`[data-astryx-mobile-nav-owner="${CSS.escape(id)}"]`);
if (!dialog) return;
const ownerDocument = dialog.ownerDocument;
const view = ownerDocument.defaultView;
const listeners = new AbortController();
const capture = {capture: true, signal: listeners.signal};
const maxEntranceMs = 550;
let opener = null;
let entranceTimer;
let beganOutside = false;
const blockedPointers = new Set();
let blockedRelease;

function resolveSide() {
  if (dialog.dataset.side !== 'auto' || !view) return;
  // Some touch browsers do not focus buttons. An aria-controls reference can
  // still identify a trigger for placement without stealing focus on close.
  const trigger = (opener?.isConnected && opener) ||
    Array.from(ownerDocument.querySelectorAll('[aria-controls]')).find(element =>
      !dialog.contains(element) && dialog.id && element.getAttribute('aria-controls').split(/\s+/).includes(dialog.id));
  let isStart = false;
  if (trigger) {
    const {left, width} = trigger.getBoundingClientRect();
    const center = left + width / 2;
    const half = view.innerWidth / 2;
    isStart = view.getComputedStyle(trigger).direction === 'rtl' ? center > half : center < half;
  }
  dialog.dataset.resolvedSide = isStart ? 'start' : 'end';
}

function releaseEntrance() {
  if (entranceTimer !== undefined) view.clearTimeout(entranceTimer);
  entranceTimer = undefined;
  delete dialog.dataset.entering;
}

function holdEntrance() {
  if (!view?.matchMedia('(pointer: coarse)').matches) return;
  const slide = dialog.firstElementChild?.getAnimations?.().find(animation =>
    animation.animationName === 'astryx-mobile-nav-slide-in' && animation.playState === 'running');
  if (!slide) return;
  // A transparent pointer shield blocks hit testing (including a scroll that
  // would start inside the moving drawer), without hiding or disabling content.
  dialog.dataset.entering = '';
  const timer = view.setTimeout(releaseEntrance, maxEntranceMs);
  entranceTimer = timer;
  const settled = () => { if (entranceTimer === timer) releaseEntrance(); };
  slide.finished.then(settled, settled);
}

const closeAndRestoreFocus = () => {
  const target = opener;
  opener = null;
  releaseEntrance();
  beganOutside = false;
  blockedPointers.clear();
  blockedRelease = undefined;
  // The opener is inert until close(), and the native restore can miss it.
  dialog.close();
  if (target?.isConnected && target !== ownerDocument.activeElement) target.focus?.();
};
const sync = () => {
  if (dialog.dataset.open === 'true' && dialog.isConnected) {
    if (dialog.open) {
      if (dialog.dataset.side === 'auto' && !dialog.dataset.resolvedSide) resolveSide();
      if (dialog.dataset.side !== 'auto') delete dialog.dataset.resolvedSide;
      return;
    }
    const active = ownerDocument.activeElement;
    opener = active && active !== ownerDocument.body && !dialog.contains(active) ? active : null;
    resolveSide();
    dialog.showModal();
    holdEntrance();
  } else if (dialog.open) closeAndRestoreFocus();
};
const onCancel = event => {
  // A descendant can cancel its own picker without dismissing navigation.
  if (event.target !== dialog) return;
  event.preventDefault();
  if (dialog.open && dialog.dataset.open === 'true') dioxus.send(true);
};
const swallow = event => {
  event.preventDefault();
  event.stopPropagation();
};
const onDown = event => {
  blockedRelease = undefined;
  blockedPointers.delete(event.pointerId);
  beganOutside = false;
  if (dialog.dataset.entering !== undefined) {
    blockedPointers.add(event.pointerId);
    swallow(event);
  } else {
    beganOutside = event.button === 0 && event.target === dialog;
  }
};
const onMove = event => {
  if (blockedPointers.has(event.pointerId)) swallow(event);
};
const onUp = event => {
  // Do not let a press started on the shield click through after it disappears.
  blockedRelease = blockedPointers.delete(event.pointerId) ? event.pointerId : undefined;
  if (blockedRelease !== undefined) swallow(event);
};
const onPointerCancel = event => {
  blockedPointers.delete(event.pointerId);
  beganOutside = false;
};
const onClick = event => {
  if (event.detail > 0 && (dialog.dataset.entering !== undefined ||
      (blockedRelease !== undefined && (event.pointerId === undefined || event.pointerId === blockedRelease)))) {
    swallow(event);
  } else if (beganOutside && event.target === dialog && dialog.open && dialog.dataset.open === 'true') {
    dioxus.send(true);
  }
  beganOutside = false;
  blockedRelease = undefined;
};
const observer = new MutationObserver(sync);
observer.observe(dialog, {attributes: true, attributeFilter: ['data-open', 'data-side']});
dialog.addEventListener('cancel', onCancel, {signal: listeners.signal});
dialog.addEventListener('pointerdown', onDown, capture);
dialog.addEventListener('pointermove', onMove, capture);
dialog.addEventListener('pointerup', onUp, capture);
dialog.addEventListener('pointercancel', onPointerCancel, capture);
dialog.addEventListener('click', onClick, capture);
try {
  sync();
  await dioxus.recv();
} finally {
  observer.disconnect();
  listeners.abort();
  if (dialog.open) closeAndRestoreFocus();
  else releaseEntrance();
}
