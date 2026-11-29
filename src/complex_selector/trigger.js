const [id, controlBoxId, text, isStatus] = await dioxus.recv();
const element = document.getElementById(id);
if (!element) return;

const lifetime = new AbortController();
const timers = new Set();
const listen = (target, type, handler, options) =>
  target.addEventListener(type, handler, { ...options, signal: lifetime.signal });
const later = (_record, handler, delay) => {
  const timer = setTimeout(() => { timers.delete(timer); handler(); }, delay);
  timers.add(timer);
  return timer;
};
const cancelTimer = (_record, timer) => { clearTimeout(timer); timers.delete(timer); };
const box = controlBoxId && document.getElementById(controlBoxId);
if (box) {
  listen(box, 'click', event => {
    if (event.target !== box || event.defaultPrevented) return;
    // Route border/padding presses through the same cancelable click as the
    // button. Don't forward presses on the separate status control.
    event.stopPropagation();
    if (element.getAttribute('aria-disabled') !== 'true') element.click();
  });
}

let disposeTip;
try {
  if (text && document.getElementById(`${id}-tooltip`)) {
    // A custom Button can retain its own press-feedback record. The selector
    // owns this tooltip's interest without replacing that record.
    const record = { id, element, tooltip: text, isFocused: document.activeElement === element };
    const records = new Map([[element, record]]);
    const tips = createTooltipController({ records, listen, later, cancelTimer });
    disposeTip = () => tips.dispose(record);
    listen(document, 'keydown', tips.escape);
    listen(document, 'scroll', tips.reposition, { capture: true, passive: true });
    listen(window, 'resize', tips.reposition, { passive: true });
    listen(window, 'blur', tips.hide);
    listen(element, 'click', event => {
      const isTouch = event.pointerType === 'touch';
      if ((isStatus || isTouch) && !record.tip) tips.showTip(record, text);
    });
    if (record.isFocused) tips.focusTip(record);
  }
  await dioxus.recv();
} finally {
  lifetime.abort();
  timers.forEach(clearTimeout);
  disposeTip?.();
}
