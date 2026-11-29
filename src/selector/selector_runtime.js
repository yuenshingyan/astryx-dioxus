const id = await dioxus.recv();
const root = document.getElementById(`${id}-root`);
if (!root) return;
const doc = root.ownerDocument;
const view = doc.defaultView;
const trigger = doc.getElementById(`${id}-trigger`);
const media = view.matchMedia('(max-width: 639px) and (pointer: coarse)');
const lifecycle = new AbortController();
const options = {signal: lifecycle.signal};
const report = () => dioxus.send(media.matches ? 'compact' : 'wide');
media.addEventListener('change', report, options);
report();

let frame = 0;
let previousList = null;
let previousActive = null;
function sync() {
  frame = 0;
  const list = doc.getElementById(`${id}-list`);
  const isSheet = !!list?.closest('dialog[open]');
  const isVisible = isSheet || !!list?.closest(':popover-open');
  if (root.dataset.open !== 'true' || !isVisible) {
    previousList = previousActive = null;
    return;
  }
  const search = doc.getElementById(`${id}-search`);
  if (previousList !== list) (search ?? (isSheet ? list : null))?.focus({preventScroll: true});
  previousList = list;
  const activeId = (search ?? (isSheet ? list : trigger))?.getAttribute('aria-activedescendant');
  if (activeId && activeId !== previousActive) {
    doc.getElementById(activeId)?.scrollIntoView({block: 'nearest', inline: 'nearest'});
  }
  previousActive = activeId;
}
const observer = new MutationObserver(() => {
  if (!frame) frame = view.requestAnimationFrame(sync);
});
observer.observe(root, {subtree: true, childList: true, attributes: true,
  attributeFilter: ['data-open', 'open', 'aria-activedescendant']});
root.addEventListener('focusout', event => {
  if (root.dataset.open === 'true' && root.dataset.sheet !== 'true' &&
      event.relatedTarget && !root.contains(event.relatedTarget)) dioxus.send('blur');
}, options);
root.addEventListener('keydown', event => {
  // Resume sequential navigation from the trigger rather than from a
  // search control inside a top-layer popover.
  if (root.dataset.open === 'true' && root.dataset.sheet !== 'true' &&
      !event.defaultPrevented && event.key === 'Tab') {
    if (event.target.closest('[popover]')) trigger?.focus({preventScroll: true});
    dioxus.send('blur');
  }
}, options);
try {
  sync();
  await dioxus.recv();
} finally {
  lifecycle.abort();
  observer.disconnect();
  if (frame) view.cancelAnimationFrame(frame);
}
