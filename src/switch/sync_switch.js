const owner = await dioxus.recv();
const input = document.querySelector(`[data-astryx-switch-owner="${CSS.escape(owner)}"]`);
if (!input) return;
const control = input.parentElement;
const row = control.parentElement;
const track = input.nextElementSibling;
const thumb = track.firstElementChild;
const listeners = new AbortController();
const {signal} = listeners;
const announcer = installAnnounce().createAnnouncer();
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const isBusy = () => input.getAttribute('aria-busy') === 'true';
const isDisabled = () => input.getAttribute('aria-disabled') === 'true' || input.matches(':disabled');
const canPress = () => !isBusy() && !isDisabled();

let press, suppressed, fade, ghost;
let visual = input.checked;
const paint = () => {
  const next = input.dataset.switchPreview === undefined ? input.checked : input.dataset.switchPreview === 'on';
  if (next === visual) return;
  const previous = visual;
  visual = next;
  fade?.cancel();
  ghost?.remove();
  if (!reduced.matches || row.dataset.astryxSwitchPointer !== 'touch' || matchMedia('(forced-colors: active)').matches) return;
  const outgoing = document.createElement('span');
  outgoing.className = 'astryx-switch-thumb astryx-switch-thumb--outgoing';
  outgoing.dataset.on = String(previous);
  track.append(outgoing);
  ghost = outgoing;
  const duration = 150;
  fade = thumb.animate([{opacity: 0}, {opacity: 1}], {duration});
  outgoing.animate([{opacity: 1}, {opacity: 0}], {duration}).onfinish = () => outgoing.remove();
};
const setModality = pointerType => {
  if (pointerType === 'touch') row.dataset.astryxSwitchPointer = 'touch';
  else {
    delete row.dataset.astryxSwitchPointer;
    fade?.cancel();
    ghost?.remove();
  }
};
const clearPress = () => {
  press?.listeners.abort();
  press = null;
  delete row.dataset.astryxPress;
  delete input.dataset.switchPreview;
  control.style.removeProperty('--_switch-drag-x');
};
const cancelPress = () => { clearPress(); paint(); };
const startPress = event => {
  if (press || !event.isPrimary || event.button !== 0 || !canPress()) return;
  const interactive = event.target.closest('button, a[href], input');
  if (interactive && interactive !== input) return;
  suppressed = null;
  setModality(event.pointerType);
  row.dataset.astryxPress = 'on';
  const id = event.pointerId;
  const from = input.checked;
  const dir = getComputedStyle(track).direction === 'rtl' ? -1 : 1;
  const flipDistance = track.offsetWidth - thumb.offsetWidth;
  const travel = track.clientWidth - thumb.offsetWidth - 2 * parseFloat(getComputedStyle(thumb).insetInlineStart);
  const isTouchTrack = event.pointerType === 'touch' && control.contains(event.target);
  const startX = event.clientX, startY = event.clientY;
  let isDragging = false, to = from;
  press = {listeners: new AbortController()};
  const options = {capture: true, passive: true, signal: press.listeners.signal};
  const move = event => {
    if (event.pointerId !== id) return;
    if (!canPress() || (event.pointerType !== 'touch' && !(event.buttons & 1))) { cancelPress(); return; }
    if (!isTouchTrack) return;
    const dx = (event.clientX - startX) * dir;
    const dy = event.clientY - startY;
    if (!isDragging) {
      if (Math.abs(dy) > 6 && Math.abs(dy) > Math.abs(dx)) { cancelPress(); return; }
      if (Math.abs(dx) < 6 || Math.abs(dx) < Math.abs(dy)) return;
      isDragging = true;
    }
    const x = Math.max(0, Math.min(travel, (from ? travel : 0) + dx));
    const towardOtherEnd = from ? -dx : dx;
    // Once across, stay flipped until the finger returns past its origin.
    if (to === from && towardOtherEnd >= flipDistance) to = !from;
    else if (to !== from && towardOtherEnd < 0) to = from;
    input.dataset.switchPreview = to ? 'on' : 'off';
    if (!reduced.matches) control.style.setProperty('--_switch-drag-x', `${x * dir}px`);
    paint();
  };
  window.addEventListener('pointermove', move, options);
  window.addEventListener('pointerup', event => {
    if (event.pointerId !== id) return;
    if (isTouchTrack && isDragging) move(event);
    if (!press) return;
    clearPress();
    if (isDragging) {
      // Only a drag owns the release. A tap still follows the native click
      // path, including taps delegated by the label or enlarged hit band.
      suppressed = {id, until: performance.now() + 500};
      if (to !== input.checked && canPress()) input.click();
    }
    paint();
  }, options);
  const cancel = event => { if (event.pointerId === id) cancelPress(); };
  window.addEventListener('pointercancel', cancel, options);
  window.addEventListener('lostpointercapture', cancel, options);
  // A label press can blur its input without leaving the window. Capturing
  // that descendant blur would clear the held press before native release.
  window.addEventListener('blur', cancelPress, {signal: press.listeners.signal});
  document.addEventListener('visibilitychange', () => { if (document.hidden) cancelPress(); }, options);
};
row.addEventListener('pointerdown', startPress, {passive: true, signal});
row.addEventListener('keydown', () => setModality('keyboard'), {signal});
row.addEventListener('click', event => {
  if (suppressed && performance.now() < suppressed.until && event.isTrusted && event.detail > 0 &&
      (event.pointerId === suppressed.id || event.sourceCapabilities?.firesTouchEvents || !('pointerId' in event))) {
    event.preventDefault();
    event.stopImmediatePropagation();
    suppressed = null;
  } else if (event.target === input && !canPress()) {
    event.preventDefault();
  }
}, {capture: true, signal});

const sync = () => { input.checked = input.dataset.checked === 'true'; paint(); };
let pending;
const restore = () => {
  paint();
  clearTimeout(pending);
  pending = setTimeout(sync, 0);
};
let wasBusy = false;
const syncBusy = () => {
  const busy = isBusy();
  if (busy === wasBusy) return;
  wasBusy = busy;
  if (busy) {
    announcer.announce(input, input.dataset.astryxSwitchLoadingMessage, () => input.isConnected && isBusy());
  } else {
    announcer.withdrawPending();
  }
};
let releaseHitArea, reasonTip, previousReason;
const syncAvailability = () => {
  if (!canPress()) cancelPress();
  if (isDisabled()) { releaseHitArea?.(); releaseHitArea = null; }
  else releaseHitArea ??= holdTouchHitArea(control);
  const reason = input.dataset.astryxSwitchDisabledMessage;
  if (reason === previousReason) return;
  previousReason = reason;
  reasonTip?.dispose();
  reasonTip = null;
  if (reason) {
    installPressFeedback();
    reasonTip = document[runtimeKey].attach(row, {id: owner, tooltip: reason, focusTriggerAlways: true});
    if (document.activeElement === input) reasonTip.preview();
  }
};
const observer = new MutationObserver(records => {
  if (records.some(record => record.attributeName === 'data-checked')) {
    if (press) clearPress();
    sync();
  }
  syncAvailability();
  syncBusy();
});
observer.observe(input, {attributes: true, attributeFilter: ['data-checked', 'aria-disabled', 'aria-busy', 'data-astryx-switch-disabled-message']});
input.addEventListener('change', restore, {signal});
sync();
announcer.prepare(input);
syncAvailability();
syncBusy();
try { await dioxus.recv(); }
finally {
  clearTimeout(pending);
  observer.disconnect();
  listeners.abort();
  clearPress();
  fade?.cancel();
  ghost?.remove();
  reasonTip?.dispose();
  releaseHitArea?.();
  announcer.dispose();
}
