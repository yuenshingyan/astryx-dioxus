const [id, text] = await dioxus.recv();
const element = document.getElementById(id);
if (!element || !document.getElementById(`${id}-tooltip`)) return;

// A caller's Button may already own a press-feedback record on this element.
// Give the selector's reason its own interest record without replacing it.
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
const record = { id, element, tooltip: text, isFocused: document.activeElement === element };
const records = new Map([[element, record]]);
const tips = createTooltipController({ records, listen, later, cancelTimer });
listen(document, 'keydown', tips.escape);
listen(document, 'scroll', tips.reposition, { capture: true, passive: true });
listen(window, 'resize', tips.reposition, { passive: true });
listen(window, 'blur', tips.hide);
try {
  if (record.isFocused) tips.focusTip(record);
  await dioxus.recv();
} finally {
  lifetime.abort();
  timers.forEach(clearTimeout);
  tips.dispose(record);
}
