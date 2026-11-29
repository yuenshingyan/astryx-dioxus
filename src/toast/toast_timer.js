const [id, interactive] = await dioxus.recv();
const toast = document.getElementById(id);
if (!toast) return;
const controller = new AbortController();
const on = (target, name, fn) => target.addEventListener(name, fn, {signal: controller.signal});
let timer;
let started;
let remaining;
let didDismiss = false;
let hovered = toast.matches(':hover');
let isGesturing = false;
const stop = () => {
  if (timer === undefined) return;
  clearTimeout(timer);
  timer = undefined;
  remaining = Math.max(1000, remaining - (performance.now() - started));
};
const dismiss = isAuto => {
  if (didDismiss || toast.hasAttribute('data-dismissed')) return;
  didDismiss = true;
  stop();
  dioxus.send(isAuto);
};
const sync = () => {
  if (hovered || isGesturing || !document.hasFocus() || toast.contains(document.activeElement)) {
    stop();
  } else if (remaining !== undefined && timer === undefined && !didDismiss) {
    started = performance.now();
    timer = setTimeout(() => dismiss(true), remaining);
  }
};
const reset = () => {
  stop();
  remaining = toast.hasAttribute('data-duration') ? Number(toast.dataset.duration) : undefined;
  sync();
};
const resetSwipe = bindToastGesture(toast, interactive, controller.signal, {
  direction: () => 1,
  isEnabled: () => !didDismiss && !toast.hasAttribute('data-dismissed'),
  pause: () => { isGesturing = true; sync(); },
  resume: () => { isGesturing = false; sync(); },
  dismiss: () => dismiss(false),
});
const observer = new MutationObserver(reset);
observer.observe(toast, {attributes: true, attributeFilter: ['data-duration']});
on(toast, 'mouseenter', () => { hovered = true; sync(); });
on(toast, 'mouseleave', () => { hovered = false; sync(); });
on(toast, 'focusin', sync);
on(toast, 'focusout', () => queueMicrotask(() => { if (!controller.signal.aborted) sync(); }));
on(window, 'blur', sync);
on(window, 'focus', sync);
try { reset(); await dioxus.recv(); }
finally {
  observer.disconnect();
  controller.abort();
  stop();
  remaining = undefined;
  resetSwipe();
}
