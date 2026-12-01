const id = await dioxus.recv();
const panel = document.getElementById(id);
if (!panel) return;
const doc = panel.ownerDocument;
const view = doc.defaultView;
const lifecycle = new AbortController();
const options = {signal: lifecycle.signal};
const data = panel.dataset;
const isRequested = () => data.open === 'true';
const buttonSelector = 'button,[role="button"]';
const controlSelector = 'a[href],button,input:not([type="hidden"]),select,textarea,summary,iframe,audio[controls],video[controls],[tabindex],[contenteditable]:not([contenteditable="false"])';
let anchor, button, opener, releaseTrigger;
let closing = false;
let generation = 0;

function controls() {
  return [...panel.querySelectorAll(controlSelector)].filter(node =>
    node.closest('.astryx-popover--component') === panel &&
    !node.closest('[inert], [aria-hidden="true"]') &&
    !node.matches(':disabled') && node.getClientRects().length &&
    view.getComputedStyle(node).visibility === 'visible');
}

function tabStops(candidates) {
  // Positive tabindex stops come first in the browser's sequential order.
  return candidates.filter(node => node.tabIndex >= 0)
    .sort((a, b) => (a.tabIndex || Infinity) - (b.tabIndex || Infinity));
}

function focusContent() {
  const candidates = controls().filter(node =>
    !node.classList.contains('astryx-popover__close') && !node.closest('[aria-disabled="true"]'));
  // An explicit programmatic focus target can have tabindex=-1.
  const preferred = candidates.filter(node => node.matches('[data-autofocus], [autofocus]'));
  for (const node of new Set([...preferred, ...tabStops(candidates), ...candidates])) {
    node.focus({preventScroll: !data.popoverFocusReturn});
    if (doc.activeElement === node) return;
  }
  if (isDialog()) panel.focus({preventScroll: true});
}

function syncDirection() {
  // An external anchor can be in a different direction subtree.
  const direction = anchor ? view.getComputedStyle(anchor).direction : '';
  if (panel.dir !== direction) panel.dir = direction;
}

function setTriggerAria() {
  if (!button || data.popoverTriggerMode === 'explicit') return;
  if (panel.getAttribute('role') === 'dialog') button.setAttribute('aria-haspopup', 'dialog');
  else button.removeAttribute('aria-haspopup');
  button.setAttribute('aria-expanded', String(isRequested()));
  button.setAttribute('aria-controls', id);
}

function attachTrigger() {
  const nextAnchor = doc.getElementById(data.popoverAnchor);
  const nextButton = nextAnchor?.matches(buttonSelector) ? nextAnchor : nextAnchor?.querySelector(buttonSelector);
  const mode = data.popoverTriggerMode;
  if (nextAnchor === anchor && nextButton === button && mode === attachTrigger.mode) return;
  releaseTrigger?.();
  anchor = nextAnchor;
  button = nextButton;
  attachTrigger.mode = mode;
  if (!anchor) return;
  const positionAnchor = anchor;
  const name = anchor.style.getPropertyValue('anchor-name');
  const priority = anchor.style.getPropertyPriority('anchor-name');
  anchor.style.setProperty('anchor-name', `--${id}`);
  releaseTrigger = () => positionAnchor.style.setProperty('anchor-name', name, priority);
  if (!button || mode === 'explicit') return;
  const target = button;
  const attrs = ['aria-haspopup', 'aria-expanded', 'aria-controls'];
  const previous = attrs.map(attr => target.getAttribute(attr));
  const activate = event => {
    if (event.defaultPrevented || data.popoverEnabled !== 'true' ||
        target.matches(':disabled, [aria-disabled="true"]')) return;
    dioxus.send(!isRequested());
  };
  const key = event => {
    if (event.defaultPrevented || !target.contains(event.target) || target.tagName === 'BUTTON' ||
        !['Enter', ' '].includes(event.key)) return;
    if (!event.repeat) activate(event);
    event.preventDefault();
  };
  // Observe default prevention after the caller's delegated click listener.
  doc.addEventListener('click', onTriggerClick);
  function onTriggerClick(event) {
    if (target.contains(event.target)) activate(event);
  }
  doc.addEventListener('keydown', key);
  const restoreAnchor = releaseTrigger;
  releaseTrigger = () => {
    doc.removeEventListener('click', onTriggerClick);
    doc.removeEventListener('keydown', key);
    attrs.forEach((attr, index) => {
      if (previous[index] == null) target.removeAttribute(attr);
      else target.setAttribute(attr, previous[index]);
    });
    restoreAnchor();
  };
}

const isDialog = () => panel.getAttribute('role') === 'dialog';
const isShown = () => panel.matches(':popover-open');
if (typeof panel.showPopover !== 'function') return;

function animate(phase) {
  delete data.popoverMotion;
  if (!view.matchMedia('(pointer: coarse)').matches || !anchor?.isConnected) return [];
  panel.style.removeProperty('--_popover-collapsed');
  if (!view.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const from = anchor.getBoundingClientRect();
    const to = panel.getBoundingClientRect();
    if (to.width && to.height) {
      panel.style.setProperty('--_popover-collapsed', `translate(${from.left - to.left}px, ${from.top - to.top}px) scale(${from.width / to.width}, ${from.height / to.height})`);
    }
  }
  data.popoverMotion = phase;
  return panel.getAnimations().filter(animation => animation.animationName?.startsWith('astryx-popover-'));
}

function finishClose(restore) {
  const focusReturn = data.popoverFocusReturn && doc.getElementById(data.popoverFocusReturn);
  const target = focusReturn || (opener?.isConnected && opener !== doc.body ? opener : button);
  if (isShown()) panel.hidePopover();
  if (restore && (data.popoverRestoreAlways === 'true' ||
      doc.activeElement === doc.body || panel.contains(doc.activeElement))) {
    target?.focus({preventScroll: true});
  }
  closing = false;
  panel.inert = false;
  delete data.popoverMotion;
}

function sync() {
  attachTrigger();
  if (!panel.isConnected) return;
  if (isRequested() && (!isShown() || closing)) {
    if (closing) generation++;
    else opener = doc.activeElement;
    closing = false;
    panel.inert = false;
    syncDirection();
    if (!isShown()) panel.showPopover();
    if (data.popoverAutofocus === 'true') focusContent();
    else if (panel.contains(doc.activeElement)) opener?.focus({preventScroll: true});
    animate('enter');
  } else if (!isRequested() && isShown() && !closing) {
    closing = true;
    const restore = data.popoverRestoreAlways === 'true' || panel.contains(doc.activeElement) ||
      (data.popoverFocusReturn && doc.activeElement === doc.body);
    const animations = animate('exit');
    if (animations.length) {
      const current = ++generation;
      panel.inert = true;
      Promise.allSettled(animations.map(animation => animation.finished)).then(() => {
        if (current === generation) finishClose(restore);
      });
    } else finishClose(restore);
  }
  setTriggerAria();
}

function onKey(event) {
  if (!isShown() || closing || !isRequested() || event.defaultPrevented || event.isComposing) return;
  const isInside = panel.contains(event.target);
  const ownsFocus = isInside || anchor?.contains(event.target);
  if (event.key === 'Escape') {
    const otherSurface = event.target.closest?.(':popover-open, dialog[open]');
    const lightDismiss = data.popoverLightDismiss === 'true' && (!otherSurface || ownsFocus);
    if (lightDismiss || (ownsFocus && data.popoverEscapeDismiss === 'true')) {
      event.preventDefault();
      dioxus.send(false);
    }
  } else if (event.key === 'Tab' && ownsFocus && isDialog()) {
    const stops = tabStops(controls());
    const candidate = event.shiftKey ? stops.at(-1) : stops[0];
    const boundary = event.shiftKey ? stops[0] : stops.at(-1);
    if (!isInside || event.target === panel || !candidate || event.target === boundary) {
      event.preventDefault();
      (candidate ?? panel).focus({preventScroll: true});
    }
  }
}

// Manual top-layer mode turns browser dismissal gestures into requests: a
// controlled owner may decline them without the panel flashing closed first.
let beganOutside = false;
const outsidePanel = event => !panel.contains(event.target) && !anchor?.contains(event.target);
doc.addEventListener('pointerdown', event => {
  beganOutside = event.button === 0 && outsidePanel(event);
}, options);
doc.addEventListener('pointercancel', () => { beganOutside = false; }, options);
doc.addEventListener('click', event => {
  const wasOutside = beganOutside;
  beganOutside = false;
  if (isShown() && !closing && isRequested() && !event.defaultPrevented &&
      data.popoverLightDismiss === 'true' && outsidePanel(event) && (wasOutside || event.detail === 0)) {
    dioxus.send(false);
  }
}, options);
doc.addEventListener('keydown', onKey, options);
const observer = new MutationObserver(sync);
observer.observe(panel, {attributes: true, attributeFilter: ['data-open', 'role',
  'data-popover-anchor', 'data-popover-trigger-mode']});
// A conditional trigger can be replaced without remounting its popover.
const triggerObserver = new MutationObserver(records => {
  const previousAnchor = anchor;
  if (records.some(record => record.type === 'childList')) {
    attachTrigger();
    setTriggerAria();
  }
  if (isShown() && (anchor !== previousAnchor ||
      records.some(record => record.attributeName === 'dir' && record.target.contains(anchor)))) {
    syncDirection();
  }
});
triggerObserver.observe(doc.documentElement, {childList: true, subtree: true, attributes: true,
  attributeFilter: ['dir']});
try {
  sync();
  await dioxus.recv();
} finally {
  generation++;
  lifecycle.abort();
  observer.disconnect();
  triggerObserver.disconnect();
  releaseTrigger?.();
  finishClose(false);
}
