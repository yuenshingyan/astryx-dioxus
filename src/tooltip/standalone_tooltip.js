// Adapted from Astryx Tooltip/useTooltip. See THIRD_PARTY_NOTICES.md.
// One lifetime per renderer-owned surface. The anchor can already have its own press record.
const id = await dioxus.recv();
const tip = document.getElementById(id);
if (!tip || typeof tip.showPopover !== 'function') return;
const data = tip.dataset;
delete data.tooltipHeldVisible;
const lifetime = new AbortController();
const listen = (node, type, fn, options = {}) => node.addEventListener(type, fn, {
  ...options, signal: lifetime.signal,
});
const capture = { capture: true };
const anchorName = `--${id}`;
let nativePosition = CSS.supports('position-area: self-inline-start') && CSS.supports('position-anchor: --probe');
const canReveal = () => data.tooltipEnabled === 'true' && !!anchor?.isConnected;
const isControlled = () => data.tooltipOpen !== undefined;
const isOpen = () => tip.matches(':popover-open');
const isTapPointer = event => ['touch', 'pen'].includes(event.pointerType);
const isInside = target => anchor?.contains(target) || tip.contains(target);
const startsOpen = data.tooltipDefaultOpen === 'true';
let initial = true;
let reportedHold = false;
let isDisposing = false;
let anchor, timer, isTapOpen, isHeld, isTouchInteraction, ownsDescription, countedFocus;
let ownedIndication = false;
let previousIntentConfig;
markLayerRoot(tip);
if (nativePosition) {
  tip.dataset.tooltipNativePosition = '';
  tip.style.positionAnchor = anchorName;
}

function anchorNames(add) {
  if (!nativePosition || !anchor) return;
  const name = 'anchor-name';
  const names = anchor.style.getPropertyValue(name).split(',').map(part => part.trim())
    .filter(part => part && part !== 'none' && part !== anchorName);
  if (add) names.push(anchorName);
  if (names.length) anchor.style.setProperty(name, names.join(', '));
  else if (anchor.style.getPropertyValue(name).includes(anchorName)) anchor.style.removeProperty(name);
}

function position() {
  if (!anchor?.isConnected || !isOpen()) return;
  if (nativePosition) {
    const trigger = anchor.getBoundingClientRect();
    const surface = tip.getBoundingClientRect();
    const overlapsTrigger = surface.left < trigger.right && surface.right > trigger.left
      && surface.top < trigger.bottom && surface.bottom > trigger.top;
    if (overlapsTrigger) {
      // Native slide fallback can cover the trigger and intercept its next tap.
      // Reuse the existing viewport-aware fallback instead of bypassing input.
      anchorNames(false);
      nativePosition = false;
      delete tip.dataset.tooltipNativePosition;
      tip.dataset.tooltipPositionFallback = 'trigger-overlap';
      tip.style.positionAnchor = 'auto';
      tip.style.positionArea = 'none';
      tip.style.positionTryFallbacks = 'none';
      tip.style.placeSelf = 'auto';
      tip.style.margin = '0';
      if (typeof ResizeObserver === 'function') {
        sizeObserver = new ResizeObserver(position);
        sizeObserver.observe(anchor);
        sizeObserver.observe(tip);
      }
    }
  }
  if (!nativePosition) {
    const gap = parseFloat(getComputedStyle(tip).paddingBlockStart) || 0;
    positionTooltipFallback(anchor, tip, data.placement, data.alignment, gap);
  }
}

function updateTheme() {
  const css = getComputedStyle(anchor);
  tip.style.direction = css.direction;
  tip.style.colorScheme = css.colorScheme;
  for (const prop of ['--color-background-inverted', '--color-background-surface', '--radius-container',
    '--font-family-body', '--text-body-size', '--text-body-leading', '--spacing-1', '--spacing-2']) {
    tip.style.setProperty(prop, css.getPropertyValue(prop));
  }
}

function reportHold() {
  const next = !!isHeld && canReveal() && isOpen();
  if (isDisposing || next === reportedHold) return;
  reportedHold = next;
  // Keep visibility callbacks boolean. The owner observes this separate state
  // to activate its existing rendered-text announcer without another service.
  data.tooltipHeldVisible = next.toString();
}

function setVisible(next, notify = true) {
  if (!next) {
    isTapOpen = isHeld = false;
    openTooltipStack.delete(tip);
    layerSurfaceOwners.delete(tip);
    anchorNames(false);
  }
  if (next === isOpen() || (next && !anchor?.isConnected)) { reportHold(); return; }
  if (next) {
    updateTheme();
    anchorNames(true);
    tip.showPopover();
    if (!isOpen()) { anchorNames(false); return; }
    // This node is itself the layer; a surrounding Popover keeps its own owner.
    layerSurfaceRegistry.add(tip);
    layerSurfaceOwners.set(tip, anchor);
    openTooltipStack.add(tip);
    position();
  } else {
    tip.hidePopover();
  }
  if (notify) dioxus.send(next);
  reportHold();
}

function request(next, reportWhileControlled = false) {
  clearTimeout(timer);
  if (next && !canReveal()) return;
  if (!next) isTapOpen = isHeld = false;
  if (!isControlled()) setVisible(next);
  else if (reportWhileControlled) dioxus.send(next);
  reportHold();
}

function removeDescription() {
  if (!anchor || !ownsDescription) return;
  const ids = (anchor.getAttribute('aria-describedby') || '').split(/\s+/).filter(token => token && token !== id);
  if (ids.length) anchor.setAttribute('aria-describedby', ids.join(' '));
  else anchor.removeAttribute('aria-describedby');
  ownsDescription = false;
}

function syncDescription() {
  if (!canReveal() && data.tooltipOpen !== 'true') { removeDescription(); return; }
  const existing = anchor.getAttribute('aria-describedby') || '';
  if (existing.split(/\s+/).includes(id)) return;
  anchor.setAttribute('aria-describedby', [existing.trim(), id].filter(Boolean).join(' '));
  ownsDescription = true;
}

function syncIndication() {
  const attribute = 'data-astryx-tooltip-indication';
  if (data.tooltipIndication !== undefined && !anchor.hasAttribute(attribute)) {
    anchor.setAttribute(attribute, '');
    ownedIndication = true;
  } else if (data.tooltipIndication === undefined && ownedIndication) {
    anchor.removeAttribute(attribute);
    ownedIndication = false;
  }
}

function scheduleHide(relatedTarget, isFocus = false) {
  if (isControlled() || isTapOpen || isHeld || isInside(relatedTarget)) return;
  clearTimeout(timer);
  if (!isOpen()) return;
  // Zero gives immediate keyboard exit, but a hoverable surface needs time to cross the gap.
  timer = setTimeout(() => request(false), Number(data.tooltipHideDelay) || (isFocus ? 0 : 100));
}

function focusCounts(target) {
  return data.tooltipFocus !== 'never' && (data.tooltipFocus === 'always' || isFocusOnTrigger(target, anchor));
}

function isWorkingControlTap(target) {
  const controls = 'button,a[href],area[href],input,select,textarea,summary,label,[role],[contenteditable],[aria-disabled]';
  for (let node = target.closest?.(controls); node; node = node.parentElement?.closest(controls)) {
    if (node.matches(':disabled,[aria-disabled="true"]') ||
        (node.tagName === 'LABEL' && node.control?.matches(':disabled,[aria-disabled="true"]'))) return false;
    if (isActionTrigger(node)) return true;
  }
  return false;
}

const tap = createTruncationTapRecognizer({ listen, onTap: (_, event) => {
  if (!canReveal() || isControlled() || isHeld || data.tooltipTouch === 'none') return;
  if (data.tooltipTouch === 'auto' && isWorkingControlTap(event.target)) return;
  request(!isTapOpen);
  isTapOpen = isOpen();
}});

function detachAnchor() {
  clearTimeout(timer);
  tap.forget();
  countedFocus = null;
  setVisible(false, false);
  removeDescription();
  if (ownedIndication) anchor?.removeAttribute('data-astryx-tooltip-indication');
  ownedIndication = false;
  sizeObserver?.disconnect();
}

function sync() {
  const host = document.getElementById(data.tooltipAnchor ?? `${id}-host`);
  const next = data.tooltipWrapsElement !== undefined ? host?.firstElementChild : host;
  if (next !== anchor) {
    detachAnchor();
    anchor = next;
    if (anchor && sizeObserver) { sizeObserver.observe(anchor); sizeObserver.observe(tip); }
  }
  if (!anchor) return;
  const config = [data.tooltipEnabled, data.tooltipOpen, data.tooltipFocus, data.tooltipTouch,
    data.tooltipDelay, data.tooltipHideDelay].join(':');
  if (config !== previousIntentConfig) { clearTimeout(timer); tap.forget(); previousIntentConfig = config; }
  syncDescription();
  syncIndication();
  if (isControlled()) {
    const next = data.tooltipOpen === 'true';
    // Repeated closed props must not erase a pending imperative hold request.
    if (next !== isOpen()) setVisible(next);
    else reportHold();
  } else if (!canReveal()) setVisible(false);
  else if (initial && startsOpen) setVisible(true);
  if (isOpen()) { updateTheme(); position(); }
  initial = false;
}

listen(document, 'pointerover', event => {
  if (!anchor?.contains(event.target) || anchor.contains(event.relatedTarget) || isTapPointer(event)) return;
  clearTimeout(timer);
  if (canReveal() && !isControlled() && !isOpen()) timer = setTimeout(() => request(true), Number(data.tooltipDelay));
}, capture);
listen(document, 'pointerout', event => {
  if (anchor?.contains(event.target) && !isTapPointer(event)) scheduleHide(event.relatedTarget);
}, capture);
listen(tip, 'pointerenter', event => { if (!isTapPointer(event)) clearTimeout(timer); });
listen(tip, 'pointerleave', event => { if (!isTapPointer(event)) scheduleHide(event.relatedTarget); });
listen(tip, 'click', event => { event.preventDefault(); event.stopPropagation(); });
listen(document, 'focusin', event => {
  if (!anchor?.contains(event.target) || !focusCounts(event.target) || !canReveal()) return;
  if (isTouchInteraction || !event.target.matches(':focus-visible')) return;
  countedFocus = event.target;
  if (!isControlled() || !isOpen()) request(true, true);
}, capture);
listen(document, 'focusout', event => {
  if (!anchor?.contains(event.target)) return;
  const wasCounted = countedFocus === event.target;
  if (wasCounted) countedFocus = null;
  if (isInside(event.relatedTarget)) return;
  if (isHeld && event.relatedTarget) request(false, true);
  else if (wasCounted) scheduleHide(event.relatedTarget, true);
}, capture);
listen(document, 'pointerdown', event => {
  isTouchInteraction = isTapPointer(event);
  if (!event.isPrimary || event.button !== 0) return;
  if (!anchor?.contains(event.target)) return;
  clearTimeout(timer);
  if (isTouchInteraction) tap.press(event, { element: anchor });
  else if (!isHeld && !isControlled()) request(false);
}, { ...capture, passive: true });
listen(document, 'pointerup', event => {
  if (event.isPrimary && event.button === 0 && !isInside(event.target) && (isTapOpen || isHeld)) request(false, isHeld);
}, { ...capture, passive: true });
listen(window, 'keydown', event => {
  isTouchInteraction = false;
  if (event.key !== 'Escape' || event.isComposing || event.defaultPrevented || topOpenTooltip() !== tip) return;
  isHeld = isTapOpen = false;
  request(false, true);
  event.preventDefault();
  event.stopPropagation();
}, capture);
listen(document, 'scroll', event => {
  if ((isTapOpen || isHeld) && !isInside(event.target)) request(false, isHeld);
  else position();
}, { ...capture, passive: true });
listen(window, 'resize', position, { passive: true });
if (window.visualViewport) {
  listen(window.visualViewport, 'resize', position, { passive: true });
  listen(window.visualViewport, 'scroll', position, { passive: true });
}
let sizeObserver = !nativePosition && typeof ResizeObserver === 'function' ? new ResizeObserver(position) : null;
const configObserver = new MutationObserver(sync);
configObserver.observe(tip, { attributes: true, attributeFilter: [
  'data-tooltip-anchor', 'data-tooltip-wraps-element', 'data-tooltip-indication', 'data-tooltip-enabled',
  'data-tooltip-open', 'data-tooltip-focus', 'data-tooltip-touch', 'data-tooltip-delay',
  'data-tooltip-hide-delay', 'data-placement', 'data-alignment',
] });
let finish;
const removed = new Promise(resolve => { finish = resolve; });
const anchors = new MutationObserver(() => {
  if (!tip.isConnected) { finish('dispose'); return; }
  sync();
});
anchors.observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['id', 'dir', 'aria-describedby'] });
try {
  sync();
  while (true) {
    const command = await Promise.race([dioxus.recv(), removed]);
    if (command === 'show' && canReveal()) {
      isHeld = true;
      request(true, true);
    } else if (command === 'hide') request(false, true);
    else if (command === 'dispose' || command == null) break;
  }
} finally {
  isDisposing = true;
  configObserver.disconnect();
  anchors.disconnect();
  lifetime.abort();
  detachAnchor();
}
