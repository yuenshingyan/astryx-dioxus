const id = await dioxus.recv();
const input = document.querySelector(`[data-astryx-checkbox-owner="${CSS.escape(id)}"]`);
if (!input) return;
const row = input.closest('.astryx-checkbox-input__row');
const listeners = new AbortController();
const {signal} = listeners;
const announcer = installAnnounce().createAnnouncer();
const coarse = matchMedia('(pointer: coarse)');
const isBusy = () => input.getAttribute('aria-busy') === 'true';
const canActivate = () => !isBusy() && !input.hasAttribute('aria-disabled') && !input.readOnly;
const sync = () => {
  input.checked = input.dataset.checked === 'true';
  input.indeterminate = input.dataset.mixed === 'true';
};
// A native change can mutate the control even if the caller keeps its old value.
let pending;
const restore = () => {
  clearTimeout(pending);
  pending = setTimeout(sync, 0);
};
// A pointer can land on the CSS band even when its click is retargeted
// onto the row's edge. Do not route ordinary row or synthetic clicks.
let press;
row.addEventListener('pointerdown', event => {
  press = event.target === row && event.isPrimary && event.button === 0 && coarse.matches
    ? {x: event.clientX, y: event.clientY} : null;
}, {signal});
row.addEventListener('pointercancel', () => { press = null; }, {signal});
row.addEventListener('click', event => {
  const start = press;
  press = null;
  if (!canActivate() || !start || event.target !== row || !event.detail || !row.hasAttribute('data-hit-area') || !coarse.matches) return;
  const rect = row.getBoundingClientRect();
  if (start.x < rect.left || start.x > rect.right || start.y < rect.top || start.y > rect.bottom) input.click();
}, {signal});
input.addEventListener('click', event => {
  if (!canActivate()) event.preventDefault();
}, {capture: true, signal});
input.addEventListener('change', restore, {signal});

let releaseHitArea, reasonTip, previousReason, wasBusy = false;
const syncInteraction = () => {
  if (row.hasAttribute('data-hit-area')) releaseHitArea ??= holdTouchHitArea(row);
  else { releaseHitArea?.(); releaseHitArea = null; }

  const busy = isBusy();
  if (busy !== wasBusy) {
    wasBusy = busy;
    if (busy) announcer.announce(input, input.dataset.astryxCheckboxLoadingMessage, () => input.isConnected && isBusy());
    else announcer.withdrawPending();
  }

  const reason = input.dataset.astryxCheckboxDisabledMessage;
  if (reason === previousReason) return;
  previousReason = reason;
  reasonTip?.dispose();
  reasonTip = null;
  if (reason) {
    installPressFeedback();
    reasonTip = document[runtimeKey].attach(row, {id, tooltip: reason, focusTriggerAlways: true});
    if (document.activeElement === input) reasonTip.preview();
  }
};
const observer = new MutationObserver(records => {
  if (records.some(record => record.attributeName === 'data-checked' || record.attributeName === 'data-mixed')) sync();
  syncInteraction();
});
observer.observe(input, {attributes: true, attributeFilter: ['data-checked', 'data-mixed', 'aria-busy', 'data-astryx-checkbox-disabled-message']});
observer.observe(row, {attributes: true, attributeFilter: ['data-hit-area']});
sync();
announcer.prepare(input);
syncInteraction();
try { await dioxus.recv(); }
finally {
  clearTimeout(pending);
  observer.disconnect();
  listeners.abort();
  releaseHitArea?.();
  reasonTip?.dispose();
  announcer.dispose();
}
