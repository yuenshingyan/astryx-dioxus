const id = await dioxus.recv();
const marker = document.getElementById(`${id}-host`);
const card = marker?.firstElementChild ?? marker?.content.firstElementChild;
if (!card || typeof card.showPopover !== 'function') return;
const doc = marker.ownerDocument;
const view = doc.defaultView;
const data = card.dataset;
const lifecycle = new AbortController();
const listen = (node, type, callback, options) =>
  node.addEventListener(type, callback, { ...options, signal: lifecycle.signal });
const capture = { capture: true };
const isOpen = () => card.matches(':popover-open');
const isControlled = () => data.hoverControlled === 'true';
const canReveal = () => !isControlled() && data.hoverEnabled === 'true';
const isTapPointer = event => event.pointerType === 'touch' || event.pointerType === 'pen';

let trigger, releaseTrigger, lastFocused, timer;
let isHoveringTrigger = false;
let isHoveringCard = false;
let isFocusCounted = false;
let isRestoringFocus = false;
let isTapOpen = false;
let isTouchInteraction = false;
const contains = node => card.contains(node) || !!trigger?.contains(node);

function request(open) {
  clearTimeout(timer);
  if (!open) isTapOpen = false;
  dioxus.send(open);
}

function schedule(open) {
  clearTimeout(timer);
  if (open ? !canReveal() : isControlled() || isTapOpen) return;
  timer = setTimeout(() => {
    if (open ? canReveal() && isHoveringTrigger
      : !isControlled() && !isTapOpen && !isHoveringTrigger && !isHoveringCard && !card.contains(doc.activeElement)) {
      request(open);
    }
  }, Number(open ? data.hoverDelay : data.hideDelay));
}

// A card inside phrasing content must not insert its rich HTML there. Move
// after the outermost invalid ancestor instead of leaving the renderer root
// (which owns event delegation and inherited theme scopes).
function mountSurface() {
  let after;
  const forbidden = 'p,h1,h2,h3,h4,h5,h6,a,button,label,span,em,strong,small,b,i,u,code';
  for (let parent = marker.parentElement; parent; parent = parent.parentElement) {
    if (parent.matches(forbidden)) after = parent;
  }
  if (after) after.after(card);
  else marker.before(card);
}

function closeSurface() {
  clearTimeout(timer);
  isTapOpen = isHoveringTrigger = isHoveringCard = false;
  const shouldRestore = card.contains(doc.activeElement);
  isRestoringFocus = true;
  card.hidePopover();
  if (shouldRestore) {
    const fallback = trigger?.contains(lastFocused) ? lastFocused : null;
    trigger?.focus?.({ preventScroll: true });
    if (doc.activeElement !== trigger) fallback?.focus?.({ preventScroll: true });
  }
  isRestoringFocus = false;
}

function syncDirection() {
  if (!trigger) return;
  const direction = view.getComputedStyle(trigger).direction;
  if (card.dir !== direction) card.dir = direction;
}

function sync() {
  const shouldShow = data.open === 'true' && !!trigger;
  if (shouldShow && !isOpen()) {
    syncDirection();
    card.showPopover();
  } else if (!shouldShow && isOpen()) {
    closeSurface();
  }
}

function isWorkingControlTap(target) {
  // Neutral decoration must not mask the enclosing control. A disabled
  // control (including one reached through its label) can show its reason.
  const controls = 'button,a[href],area[href],input,select,textarea,summary,label,[role],[contenteditable],[aria-disabled]';
  for (let node = target.closest?.(controls); node; node = node.parentElement?.closest(controls)) {
    if (node.matches(':disabled,[aria-disabled="true"]') ||
        node.tagName === 'LABEL' && node.control?.matches(':disabled,[aria-disabled="true"]')) return false;
    if (isActionTrigger(node)) return true;
  }
  return false;
}

const tap = createTruncationTapRecognizer({ listen, onTap: (_, event) => {
  if (!canReveal() || data.hoverTouch === 'none') return;
  if (data.hoverTouch === 'auto' && isWorkingControlTap(event.target)) return;
  const show = !isOpen() && !isTapOpen;
  isTapOpen = show;
  request(show);
} });

function bindTrigger() {
  const anchor = doc.getElementById(marker.dataset.hoverAnchor);
  const next = marker.dataset.hoverWrapped && anchor?.dataset.hoverText !== 'true'
    ? anchor?.firstElementChild : anchor;
  if (next === trigger) return;
  releaseTrigger?.();
  releaseTrigger = undefined;
  tap.forget();
  clearTimeout(timer);
  isHoveringTrigger = isFocusCounted = false;
  trigger = next;
  lastFocused = undefined;
  if (!trigger) return;
  const element = trigger;
  const listeners = new AbortController();
  const on = (type, callback) => element.addEventListener(type, callback, { signal: listeners.signal });
  const name = element.style.getPropertyValue('anchor-name');
  const priority = element.style.getPropertyPriority('anchor-name');
  element.style.setProperty('anchor-name', [name === 'none' ? '' : name, `--${id}`].filter(Boolean).join(', '));
  // The corrective portal and direct hook can put the surface outside the
  // trigger's direction scope. Track inherited direction while it is open.
  const direction = new MutationObserver(() => { if (isOpen()) syncDirection(); });
  for (let node = element; node; node = node.parentElement) {
    direction.observe(node, { attributes: true, attributeFilter: ['dir', 'class', 'style'] });
  }
  releaseTrigger = () => {
    listeners.abort();
    direction.disconnect();
    element.style.setProperty('anchor-name', name, priority);
  };
  on('pointerenter', event => {
    if (event.pointerType === 'touch') return;
    isTouchInteraction = false;
    isHoveringTrigger = true;
    schedule(true);
  });
  on('pointerleave', event => {
    if (event.pointerType === 'touch') return;
    isHoveringTrigger = false;
    if (!contains(event.relatedTarget)) schedule(false);
  });
  on('focusin', event => {
    lastFocused = event.target;
    isFocusCounted = !isTouchInteraction && data.hoverFocus !== 'never' &&
      (data.hoverFocus === 'always' || isFocusOnTrigger(event.target, element));
    if (!isRestoringFocus && isFocusCounted && canReveal()) request(true);
  });
  on('focusout', event => {
    if (isFocusCounted && !contains(event.relatedTarget)) schedule(false);
    isFocusCounted = false;
  });
  if (isOpen()) syncDirection();
}

listen(doc, 'pointerdown', event => {
  isTouchInteraction = isTapPointer(event);
  tap.forget();
  if (!isTouchInteraction || !trigger?.contains(event.target)) return;
  clearTimeout(timer);
  isHoveringTrigger = false;
  if (canReveal()) tap.press(event, { element: trigger });
}, capture);
listen(doc, 'keydown', () => { isTouchInteraction = false; }, capture);
listen(doc, 'keydown', event => {
  if (event.key !== 'Escape' || event.isComposing || event.defaultPrevented || !contains(event.target) || !isOpen()) return;
  event.preventDefault();
  request(false);
});
function dismissOutsideTap(event) {
  if (isTapOpen && !card.contains(event.target) &&
      (event.type === 'pointercancel' || !trigger?.contains(event.target))) request(false);
}
listen(doc, 'pointerup', dismissOutsideTap, capture);
listen(doc, 'pointercancel', dismissOutsideTap, capture);
listen(doc, 'click', event => {
  // Preserve the original caller-controlled component's outside-click request.
  if (isControlled() && isOpen() && !contains(event.target)) request(false);
});
listen(card, 'pointerenter', event => {
  if (event.pointerType === 'touch') return;
  isHoveringCard = true;
  clearTimeout(timer);
});
listen(card, 'pointerleave', event => {
  if (event.pointerType === 'touch') return;
  isHoveringCard = false;
  if (!contains(event.relatedTarget)) schedule(false);
});
listen(card, 'focusin', () => clearTimeout(timer));
listen(card, 'focusout', event => {
  if (!contains(event.relatedTarget)) schedule(false);
});

const state = new MutationObserver(sync);
state.observe(card, { attributes: true, attributeFilter: ['data-open'] });
const triggers = new MutationObserver(() => { bindTrigger(); sync(); });
const anchor = doc.getElementById(marker.dataset.hoverAnchor);
if (marker.dataset.hoverWrapped && anchor) {
  triggers.observe(anchor, { childList: true, attributes: true, attributeFilter: ['data-hover-text'] });
} else if (anchor?.parentElement) {
  triggers.observe(anchor.parentElement, { childList: true });
}

try {
  mountSurface();
  bindTrigger();
  sync();
  await dioxus.recv();
} finally {
  clearTimeout(timer);
  lifecycle.abort();
  state.disconnect();
  triggers.disconnect();
  releaseTrigger?.();
  if (isOpen()) card.hidePopover();
  card.remove();
}
