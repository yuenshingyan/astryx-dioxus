// Toolbar owns the shared rail only while its three lanes occupy one line.
const owner = await dioxus.recv();
const row = document.querySelector(`[data-astryx-toolbar-owner="${CSS.escape(owner)}"]`);
if (!row) return;

const section = row.parentElement;
const divider = 'astryx-section--divider-bottom';
const wrapped = 'data-astryx-toolbar-wrapped';
const sizes = [];
const update = () => {
  const boxes = Array.from(row.children, lane => lane.getBoundingClientRect())
    .filter(box => box.height > 0);
  row.toggleAttribute(wrapped, boxes.length > 1 &&
    Math.max(...boxes.map(box => box.top)) >= Math.min(...boxes.map(box => box.bottom)));
};
const refresh = () => {
  for (const release of sizes.splice(0)) release();
  changes.disconnect();
  changes.observe(section, { attributes: true, attributeFilter: ['class'] });
  changes.observe(row, { childList: true, attributes: true, attributeFilter: ['data-center'] });
  if (!row.hasAttribute('data-center') || !section.classList.contains(divider)) {
    row.removeAttribute(wrapped);
    return;
  }
  for (const lane of row.children) changes.observe(lane, { childList: true });
  if (!row.querySelector(':scope > div > .astryx-tab-list')) {
    row.removeAttribute(wrapped);
    return;
  }
  update();
  for (const element of [row, ...row.children]) {
    sizes.push(observeResize(element, update, { afterLayout: true }));
  }
};
const changes = new MutationObserver(refresh);
refresh();
try {
  await dioxus.recv();
} finally {
  changes.disconnect();
  for (const release of sizes) release();
  row.removeAttribute(wrapped);
}
