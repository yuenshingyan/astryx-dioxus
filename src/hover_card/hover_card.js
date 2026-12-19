const id = await dioxus.recv();
const marker = document.getElementById(`${id}-host`);
const card = marker?.firstElementChild ?? marker?.content.firstElementChild;
if (!card || typeof card.showPopover !== 'function') return;
const doc = marker.ownerDocument;
const view = doc.defaultView;
const data = card.dataset;
const lifecycle = new AbortController();
const listen = (node, type, callback, options) =>
  listenInput(node, type, callback, { ...options, signal: lifecycle.signal });
const capture = { capture: true };
const isOpen = () => card.matches(':popover-open');
const isControlled = () => data.hoverControlled === 'true';
const canReveal = () => !isControlled() && data.hoverEnabled === 'true';
const isTapPointer = event => event.pointerType === 'touch' || event.pointerType === 'pen';

let trigger, position, releaseTrigger, releasePosition, lastFocused, timer;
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
  dioxus.send(open ? 'show' : 'hide');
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

// Layer owns safe-host selection. Keep the inert marker at the intended
// render position; the actual surface stays inline or enters its corrective host.
function mountSurface() {
  const target = resolveLayerPortalTarget(marker.parentElement);
  if (target) target.append(card);
  else marker.before(card);
}

function closeSurface() {
  clearTimeout(timer);
  isTapOpen = isHoveringTrigger = isHoveringCard = false;
  const shouldRestore = card.contains(doc.activeElement);
  isRestoringFocus = true;
  runPopoverOperation(doc, () => card.hidePopover());
  if (shouldRestore) {
    const fallback = trigger?.contains(lastFocused) ? lastFocused : null;
    trigger?.focus?.({ preventScroll: true });
    if (doc.activeElement !== trigger) fallback?.focus?.({ preventScroll: true });
  }
  isRestoringFocus = false;
  if (!isOpen()) dioxus.send('hidden');
}

function syncDirection() {
  const source = position ?? trigger;
  const direction = source ? view.getComputedStyle(source).direction : '';
  if (card.dir !== direction) card.dir = direction;
}

function sync() {
  const shouldShow = data.open === 'true' && !!(trigger || position);
  if (shouldShow && !isOpen()) {
    syncDirection();
    const source = position;
    const sourceView = source?.ownerDocument.defaultView;
    runPopoverOperation(doc, () => card.showPopover({
      source: sourceView && source instanceof sourceView.HTMLElement ? source : undefined,
    }));
    if (isOpen()) dioxus.send('shown');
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

function bindTrigger(next) {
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
  releaseTrigger = () => listeners.abort();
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
}

function bindPosition(next) {
  if (next === position) return;
  releasePosition?.();
  releasePosition = undefined;
  position = next;
  if (!position) return;
  const element = position;
  const name = element.style.getPropertyValue('anchor-name');
  const priority = element.style.getPropertyPriority('anchor-name');
  element.style.setProperty('anchor-name', [name === 'none' ? '' : name, `--${id}`].filter(Boolean).join(', '), priority);
  releasePosition = () => element.style.setProperty('anchor-name', name, priority);
}

// The corrective portal and split refs can put the card outside the anchor's
// direction scope. Use the positioning element even when interaction is elsewhere.
const direction = new MutationObserver(() => { if (isOpen()) syncDirection(); });
let directionSource;
function bindRefs() {
  const anchor = doc.getElementById(marker.dataset.hoverAnchor);
  const combined = marker.dataset.hoverWrapped && anchor?.dataset.hoverText !== 'true'
    ? anchor?.firstElementChild : anchor;
  bindTrigger(doc.getElementById(`${id}-interaction`) ?? combined);
  bindPosition(doc.getElementById(`${id}-position`) ?? combined);
  const source = position ?? trigger;
  if (source !== directionSource) {
    directionSource = source;
    direction.disconnect();
    for (let node = source; node; node = node.parentElement) {
      direction.observe(node, { attributes: true, attributeFilter: ['dir', 'class', 'style'] });
    }
    if (isOpen()) syncDirection();
  }
  sync();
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

// Match useLayer's logical-open distinction: an unrequested native/external
// hide is observed until toggle or the next task, not treated as our own hide.
card.addEventListener('beforetoggle', event => {
  if (event.newState === 'closed' && data.open === 'true') observeBrowserHide(card);
}, {signal: lifecycle.signal});

const state = new MutationObserver(sync);
state.observe(card, { attributes: true, attributeFilter: ['data-open'] });
const refs = new MutationObserver(bindRefs);
const wrapper = marker.dataset.hoverWrapped && doc.getElementById(marker.dataset.hoverAnchor);
if (wrapper) {
  refs.observe(wrapper, { childList: true, attributes: true, attributeFilter: ['data-hover-text'] });
} else {
  // Ref elements may be siblings in unrelated branches or mount after the card.
  refs.observe(doc, { childList: true, subtree: true, attributes: true, attributeFilter: ['id'] });
  refs.observe(marker, { attributes: true, attributeFilter: ['data-hover-anchor'] });
}

try {
  mountSurface();
  bindRefs();
  for (let command; (command = await dioxus.recv()) !== 'dispose';) {
    if (!isControlled() && (command === 'show' || command === 'hide')) request(command === 'show');
  }
} finally {
  clearTimeout(timer);
  lifecycle.abort();
  state.disconnect();
  refs.disconnect();
  direction.disconnect();
  releaseTrigger?.();
  releasePosition?.();
  if (isOpen()) runPopoverOperation(doc, () => card.hidePopover());
  card.remove();
}
