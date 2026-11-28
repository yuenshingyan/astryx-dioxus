const owner = await dioxus.recv();
const input = document.querySelector(`[data-astryx-switch-owner="${CSS.escape(owner)}"]`);
if (!input) return;
const row = input.parentElement.parentElement;
const listeners = new AbortController();
const announcer = installAnnounce().createAnnouncer();
const isBusy = () => input.getAttribute('aria-busy') === 'true';
const canPress = () => !isBusy() && input.getAttribute('aria-disabled') !== 'true' && !input.matches(':disabled');

let press;
const endPress = () => {
  press?.abort();
  press = null;
  delete row.dataset.astryxPress;
};
const startPress = event => {
  if (press || !event.isPrimary || event.button !== 0 || !canPress()) return;
  const interactive = event.target.closest('button, a[href], input');
  if (interactive && interactive !== input) return;

  // Observe the pointer lifetime without capture or cancellation: native input
  // and label activation still decide whether a release toggles the checkbox.
  row.dataset.astryxPress = 'on';
  press = new AbortController();
  const options = {capture: true, passive: true, signal: press.signal};
  const id = event.pointerId;
  const finish = event => { if (event.pointerId === id) endPress(); };
  window.addEventListener('pointerup', finish, options);
  window.addEventListener('pointercancel', finish, options);
  window.addEventListener('lostpointercapture', finish, options);
  window.addEventListener('pointermove', event => {
    if (event.pointerId === id && event.pointerType !== 'touch' && !(event.buttons & 1)) endPress();
  }, options);
  window.addEventListener('blur', endPress, {signal: press.signal});
  document.addEventListener('visibilitychange', () => { if (document.hidden) endPress(); }, options);
};
row.addEventListener('pointerdown', startPress, {passive: true, signal: listeners.signal});

const sync = () => { input.checked = input.dataset.checked === 'true'; };
let pending;
const restore = () => {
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
const observer = new MutationObserver(records => {
  if (records.some(record => record.attributeName === 'data-checked')) sync();
  if (!canPress()) endPress();
  syncBusy();
});
observer.observe(input, {attributes: true, attributeFilter: ['data-checked', 'aria-disabled', 'aria-busy']});
input.addEventListener('change', restore, {signal: listeners.signal});
sync();
announcer.prepare(input);
syncBusy();
try { await dioxus.recv(); }
finally {
  clearTimeout(pending);
  observer.disconnect();
  listeners.abort();
  endPress();
  announcer.dispose();
}
