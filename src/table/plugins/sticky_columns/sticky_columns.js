const [id, initial] = await dioxus.recv();
const viewport = document.querySelector(`[data-astryx-scroll-viewport="${CSS.escape(id)}"]`);
const table = viewport?.querySelector(':scope > [data-scroll-content] > table');
if (!table) return;

const pinAttr = 'data-astryx-table-pin';
const seamAttr = 'data-astryx-table-pin-seam';
const insetVar = '--_table-sticky-inset';
const fadeVar = '--_table-sticky-fade';
let pinned = new Set();
let anchors = new Set();
let measurements = new WeakMap();
let startKeys, endKeys;
let frame;
let active = false;

const clearCell = cell => {
  cell.removeAttribute(pinAttr);
  cell.removeAttribute(seamAttr);
  cell.style.removeProperty(insetVar);
  cell.style.removeProperty(fadeVar);
};
const setAttr = (cell, name, value) => {
  if (cell.getAttribute(name) !== value) {
    if (value === null) cell.removeAttribute(name);
    else cell.setAttribute(name, value);
  }
};
const setStyle = (cell, name, value) => {
  if (cell.style.getPropertyValue(name) !== value) {
    if (value) cell.style.setProperty(name, value);
    else cell.style.removeProperty(name);
  }
};
const hasSingleTrackCells = row => Array.from(row.cells).every(cell => cell.colSpan === 1 && cell.rowSpan === 1);
const sync = () => {
  frame = undefined;
  const header = Array.from(table.tHead?.rows ?? []).findLast(row =>
    hasSingleTrackCells(row) && Array.from(row.cells).some(cell => cell.hasAttribute('data-column-key')));
  const columns = Array.from(header?.cells ?? []);
  const nextAnchors = new Set(columns);
  for (const cell of anchors) if (!nextAnchors.has(cell)) {
    sizes.unobserve(cell);
    measurements.delete(cell);
  }
  for (const cell of nextAnchors) if (!anchors.has(cell)) sizes.observe(cell, {box: 'border-box'});
  anchors = nextAnchors;
  const keys = columns.map(cell => cell.getAttribute('data-column-key'));
  const startCount = keys.findLastIndex(key => startKeys.has(key)) + 1;
  const endIndex = keys.findIndex(key => endKeys.has(key));
  const endStart = endIndex === -1 ? columns.length : Math.max(startCount, endIndex);
  const nextPinned = new Set();
  if (startCount || endStart < columns.length) {
    const {writingMode, direction} = getComputedStyle(table);
    const isVertical = /^(vertical|sideways)/.test(writingMode);
    const isReversed = (direction === 'rtl') !== (writingMode === 'sideways-lr');
    const towardEnd = isVertical ? (isReversed ? 'top' : 'bottom') : (isReversed ? 'left' : 'right');
    const towardStart = isVertical ? (isReversed ? 'bottom' : 'top') : (isReversed ? 'right' : 'left');
    // ResizeObserver reports untransformed CSS-pixel border boxes. Rectangles
    // include ancestor transforms and cannot be used as CSS-pixel insets.
    const widths = columns.map(cell => {
      const size = measurements.get(cell);
      if (!size) return undefined;
      const isCellVertical = /^(vertical|sideways)/.test(getComputedStyle(cell).writingMode);
      return isVertical === isCellVertical ? size.inlineSize : size.blockSize;
    });
    // Observing new anchors delivers their first measurement asynchronously.
    if (widths.some(width => width === undefined)) return;
    const hasMiddle = startCount < endStart;
    const placements = [];
    let offset = 0;
    for (let i = 0; i < startCount; i++) {
      placements[i] = ['start', `${offset}px`, hasMiddle && i === startCount - 1 ? towardEnd : ''];
      offset += widths[i];
    }
    offset = 0;
    for (let i = columns.length - 1; i >= endStart; i--) {
      placements[i] = ['end', `${offset}px`, hasMiddle && i === endStart ? towardStart : ''];
      offset += widths[i];
    }
    for (const row of table.rows) {
      // A group/detail cell spanning several tracks isn't a column cell.
      if (row.cells.length !== columns.length || !hasSingleTrackCells(row)) continue;
      placements.forEach(([edge, inset, fade], index) => {
        const cell = row.cells[index];
        nextPinned.add(cell);
        setAttr(cell, pinAttr, edge);
        setAttr(cell, seamAttr, fade ? '' : null);
        setStyle(cell, insetVar, inset);
        setStyle(cell, fadeVar, fade);
      });
    }
  }
  for (const cell of pinned) if (!nextPinned.has(cell)) clearCell(cell);
  pinned = nextPinned;
};
const schedule = () => {
  if (active && frame === undefined) frame = requestAnimationFrame(sync);
};
const sizes = new ResizeObserver(entries => {
  if (!active) return;
  for (const entry of entries) {
    const box = entry.borderBoxSize?.[0] ?? entry.borderBoxSize;
    if (box && Number.isFinite(box.inlineSize) && Number.isFinite(box.blockSize)) {
      measurements.set(entry.target, {inlineSize: box.inlineSize, blockSize: box.blockSize});
    }
  }
  schedule();
});
const changes = new MutationObserver(schedule);
const stop = () => {
  active = false;
  if (frame !== undefined) cancelAnimationFrame(frame);
  frame = undefined;
  sizes.disconnect();
  changes.disconnect();
  anchors.clear();
  measurements = new WeakMap();
  for (const cell of pinned) clearCell(cell);
  pinned.clear();
};
const configure = ([start, end]) => {
  startKeys = new Set(start);
  endKeys = new Set(end);
  if (!startKeys.size && !endKeys.size) {
    stop();
    return;
  }
  if (!active) {
    active = true;
    sizes.observe(table);
    sizes.observe(viewport);
    changes.observe(table, {
      attributes: true, attributeFilter: ['data-column-key', 'colspan', 'rowspan', 'class', 'dir', 'style'],
      childList: true, subtree: true,
    });
    // Direction/writing mode can change without changing any column width.
    for (let ancestor = table.parentElement; ancestor; ancestor = ancestor.parentElement) {
      changes.observe(ancestor, {attributes: true, attributeFilter: ['class', 'dir', 'style']});
    }
  }
  schedule();
};
try {
  configure(initial);
  while (true) {
    const next = await dioxus.recv();
    if (next === false) break;
    configure(next);
  }
} finally {
  stop();
}
