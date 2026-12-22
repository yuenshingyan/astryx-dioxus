const [id, isVertical] = await dioxus.recv();
let basis = null;
let unsubscribe = null;
let previous;
let isActive = true;
const publish = extent => {
  if (!isActive) return;
  const result = Number.isFinite(extent) && extent > 0 ? extent : null;
  if (result !== previous) {
    previous = result;
    dioxus.send(result);
  }
};
// The pinned factory keeps viewport percentages width-based on both axes.
const measureViewport = () => publish(window.innerWidth);
const retarget = () => {
  const next = document.getElementById(id);
  if (next === basis) {
    if (!basis) publish(null);
    return;
  }
  unsubscribe?.();
  unsubscribe = null;
  basis = next;
  if (!basis) {
    publish(null);
    return;
  }
  unsubscribe = observeResize(basis, entry => {
    if (entry?.target !== basis) return;
    publish(measureContentBox(basis, isVertical, entry));
  });
};
let mutation = null;
if (id != null) {
  mutation = new MutationObserver(retarget);
  mutation.observe(document.documentElement, {
    subtree: true, childList: true, attributes: true, attributeFilter: ['id'],
  });
  retarget();
} else {
  window.addEventListener('resize', measureViewport);
  measureViewport();
}
try {
  await dioxus.recv();
} finally {
  isActive = false;
  mutation?.disconnect();
  unsubscribe?.();
  window.removeEventListener('resize', measureViewport);
}
