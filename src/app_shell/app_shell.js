const id = await dioxus.recv();
const root = document.querySelector(`[data-astryx-shell="${CSS.escape(id)}"]`);
const main = root?.querySelector(`[data-astryx-shell-scroll="${CSS.escape(id)}"]`);
if (!main) return;
const win = root.ownerDocument.defaultView;
const skip = root.querySelector(':scope > .astryx-app-shell-skip');
const inner = root.querySelector(':scope > .astryx-layout > .astryx-layout__inner');
const listeners = new AbortController();
const signal = listeners.signal;
const focus = target => target.focus({preventScroll: true});
skip.addEventListener('click', event => {
  if (!event.defaultPrevented && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey) focus(main);
}, {signal});
attachScrollKeyboardDelegation(main, signal);

// Safari need not focus a clicked button; give the native dialog a real opener.
root.addEventListener('click', event => {
  const drawerId = `${id}-drawer`;
  const trigger = event.target.closest('button[aria-controls]');
  if (trigger?.getAttribute('aria-controls') !== drawerId) return;
  const drawer = root.ownerDocument.getElementById(drawerId);
  if (drawer && !drawer.open && root.ownerDocument.activeElement !== trigger) focus(trigger);
}, {capture: true, signal});

let width, query, report;
const syncQuery = () => {
  const next = root.dataset.mobileWidth;
  if (width === next) return;
  query?.removeEventListener('change', report);
  query = null;
  width = next;
  if (!width) return;
  const current = win.matchMedia(`(width < ${width}px)`);
  const cutoff = Number(width);
  report = () => dioxus.send([cutoff, current.matches]);
  query = current;
  current.addEventListener('change', report);
  report();
};
let header, stopResize;
const syncHeader = () => {
  const next = root.dataset.height === 'auto' ? inner.querySelector(':scope > .astryx-app-shell-header') : null;
  if (header === next) return;
  stopResize?.();
  stopResize = undefined;
  header = next;
  if (!next) {
    root.style.removeProperty('--_app-shell-header-height');
    return;
  }
  const update = () => root.style.setProperty('--_app-shell-header-height', `${next.getBoundingClientRect().height}px`);
  update();
  stopResize = observeResize(next, update);
};
const observer = new MutationObserver(() => { syncQuery(); syncHeader(); });
observer.observe(root, {attributes: true, attributeFilter: ['data-height', 'data-mobile-width']});
observer.observe(inner, {childList: true});
try {
  syncQuery();
  syncHeader();
  await dioxus.recv();
} finally {
  observer.disconnect();
  query?.removeEventListener('change', report);
  stopResize?.();
  listeners.abort();
}
