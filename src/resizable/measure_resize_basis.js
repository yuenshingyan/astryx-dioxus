const [id, vertical] = await dioxus.recv();
let basis = null;
let previous;
const measure = () => {
  const extent = id == null
    ? (vertical ? window.innerHeight : window.innerWidth)
    : (vertical ? basis?.clientHeight : basis?.clientWidth);
  const result = extent > 0 ? extent : null;
  if (result !== previous) {
    previous = result;
    dioxus.send(result);
  }
};
const resize = id == null ? null : new ResizeObserver(measure);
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
