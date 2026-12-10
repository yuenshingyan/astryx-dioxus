const [id, vertical] = await dioxus.recv();
let basis = null;
let previous;
const publish = extent => {
  const result = Number.isFinite(extent) && extent > 0 ? extent : null;
  if (result !== previous) {
    previous = result;
    dioxus.send(result);
  }
};
const measure = () => {
  if (id == null) return publish(vertical ? window.innerHeight : window.innerWidth);
  if (!basis?.isConnected || !basis.getClientRects().length) return publish(null);
  const style = getComputedStyle(basis);
  const isSideways = /^(vertical|sideways)/.test(style.writingMode);
  const isHeight = vertical !== isSideways;
  const extent = isHeight
    ? basis.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
    : basis.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  publish(extent);
};
const resize = id == null ? null : new ResizeObserver(entries => {
  const entry = entries.find(entry => entry.target === basis);
  if (!entry) return;
  if (!basis.isConnected || !basis.getClientRects().length) return publish(null);
  const box = entry.contentBoxSize?.[0];
  if (box) return publish(vertical ? box.blockSize : box.inlineSize);
  measure();
});
const retarget = () => {
  const next = document.getElementById(id);
  if (next !== basis) {
    resize.disconnect();
    basis = next;
    if (basis) resize.observe(basis);
  }
  measure();
};
const mutation = resize && new MutationObserver(retarget);
if (mutation) {
  mutation.observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ['id'] });
  retarget();
} else {
  window.addEventListener('resize', measure);
  measure();
}
try {
  await dioxus.recv();
} finally {
  mutation?.disconnect();
  resize?.disconnect();
  window.removeEventListener('resize', measure);
}
