const viewportId = await dioxus.recv();
const viewport = Array.from(document.querySelectorAll('[data-astryx-scroll-viewport]'))
  .find(element => element.dataset.astryxScrollViewport === viewportId);
const content = viewport?.querySelector(':scope > [data-scroll-content]');
const table = content?.querySelector(':scope > table[data-column-resize]');
if (!table) return;

const columnSelector = '[data-astryx-resize-column]';
const handleSelector = '.astryx-table-resize-handle';
const tableWidthProperty = '--_table-resize-table-width';
const columnWidthProperty = '--_table-resize-column-width';
let columns = [];
let layoutWidth;
let session;

function readColumn(cell) {
  const data = cell.dataset;
  return {
    cell,
    key: data.columnKey,
    fixed: data.resizeFixed === undefined ? null : Number(data.resizeFixed),
    weight: Number(data.resizeWeight ?? 0),
    floor: Number(data.resizeFloor),
    min: Number(data.resizeMin),
    max: Number(data.resizeMax ?? Infinity),
    enabled: data.resizeEnabled === 'true',
    handle: cell.querySelector(`:scope > ${handleSelector}`),
  };
}

function updateAccessibility() {
  for (const column of columns) {
    const {cell, handle, min, max} = column;
    if (!handle) continue;
    const width = Math.round(cell.getBoundingClientRect().width);
    handle.setAttribute('aria-valuenow', width);
    handle.setAttribute('aria-valuemin', Math.min(min, width));
    handle.setAttribute('aria-valuemax', Math.max(width, min,
      Number.isFinite(max) ? max : document.documentElement.clientWidth));
    if (!Number.isFinite(max)) {
      handle.setAttribute('aria-valuetext', handle.dataset.resizeValueTemplate.replace('{width}', width));
    } else {
      handle.removeAttribute('aria-valuetext');
    }
    if (handle.dataset.resizeNameTemplate !== undefined) {
      const text = cell.querySelector(':scope > [data-resize-label]')?.textContent.trim();
      handle.setAttribute('aria-label', handle.dataset.resizeNameTemplate.replace('{label}', () => text || column.key));
    }
  }
}

function applyWidths(widths, total) {
  columns.forEach(({cell}, index) => cell.style.setProperty(columnWidthProperty, `${widths[index]}px`));
  table.style.setProperty(tableWidthProperty, `${total}px`);
  updateAccessibility();
}

function layout() {
  const rendered = Array.from(table.tHead?.rows[0]?.cells ?? []);
  for (const {cell} of columns) {
    if (!rendered.includes(cell) || !cell.matches(columnSelector)) cell.style.removeProperty(columnWidthProperty);
  }
  columns = rendered.filter(cell => cell.matches(columnSelector)).map(readColumn);
  layoutWidth = content.clientWidth;
  if (!columns.length) {
    table.style.removeProperty(tableWidthProperty);
    return;
  }
  const unmanaged = rendered.filter(cell => !cell.matches(columnSelector))
    .reduce((sum, cell) => sum + cell.getBoundingClientRect().width, 0);
  const fixed = columns.reduce((total, col) => total + (col.fixed ?? 0), unmanaged);
  const flexible = columns.filter(col => col.fixed === null);
  const weight = flexible.reduce((sum, col) => sum + col.weight, 0);
  const unit = Math.max(weight ? (layoutWidth - fixed) / weight : 0,
    ...flexible.map(col => col.floor / col.weight));
  const widths = columns.map(col => col.fixed ?? col.weight * unit);
  applyWidths(widths, widths.reduce((sum, width) => sum + width, unmanaged));
}

function targetIndex(event) {
  const handle = event.target.closest?.(handleSelector);
  if (!handle) return -1;
  return columns.findIndex(column => column.handle === handle);
}

function begin(index, pointer) {
  const current = columns[index];
  const later = columns.slice(index + 1).filter(column => column.enabled);
  const last = columns.findLast(column => column.enabled);
  const neighbor = current.weight ? later[0] : (last !== current && last?.weight ? last : null);
  if (current.weight && !neighbor) return null;
  const initial = columns.map(col => col.fixed ?? col.cell.getBoundingClientRect().width);
  return {
    index, neighbor: columns.indexOf(neighbor), initial, widths: initial, pointer,
    total: table.getBoundingClientRect().width,
    direction: getComputedStyle(current.cell).direction === 'rtl' ? -1 : 1,
  };
}

function preview(delta) {
  const {index, neighbor, initial, total} = session;
  const current = columns[index];
  const start = initial[index];
  // Keep zero reachable even if a newly controlled or laid-out width starts
  // outside its interaction range; movement can bring it back into range.
  let minDelta = Math.min(0, current.min - start);
  let maxDelta = Math.max(0, current.max - start);
  const widths = initial.slice();
  const adjacent = columns[neighbor];
  const before = initial[neighbor];
  const lower = adjacent ? Math.min(0, adjacent.min - before) : 0;
  const upper = adjacent ? Math.max(0, adjacent.max - before) : 0;
  if (adjacent && current.weight) {
    minDelta = Math.max(minDelta, -upper);
    maxDelta = Math.min(maxDelta, -lower);
  }
  const applied = Math.max(minDelta, Math.min(maxDelta, delta));
  widths[index] = start + applied;
  if (adjacent) widths[neighbor] = before + Math.max(lower, Math.min(upper, -applied));
  session.widths = widths;
  const change = widths.reduce((sum, width, i) => sum + width - initial[i], 0);
  applyWidths(widths, total + change);
}

function finish(commit) {
  if (!session) return;
  const {index, initial, widths, pointer} = session;
  session = undefined;
  const handle = columns[index].handle;
  handle.removeAttribute('data-resizing');
  if (pointer && handle.hasPointerCapture(pointer.id)) handle.releasePointerCapture(pointer.id);
  const changes = Object.fromEntries(columns.flatMap(({key}, i) =>
    Math.abs(widths[i] - initial[i]) > 0.001 ? [[key, widths[i]]] : []));
  layout();
  if (commit && Object.keys(changes).length) dioxus.send(changes);
}

function pointerDown(event) {
  const index = targetIndex(event);
  if (index < 0 || event.button !== 0 || !event.isPrimary || event.pointerType === 'touch') return;
  if (session?.pointer) return;
  event.preventDefault();
  event.stopPropagation();
  finish(false);
  session = begin(index, {id: event.pointerId, startX: event.clientX});
  if (!session) return;
  const handle = columns[index].handle;
  handle.setPointerCapture(event.pointerId);
  handle.setAttribute('data-resizing', '');
}

function pointerMove(event) {
  if (session?.pointer?.id !== event.pointerId) return;
  preview((event.clientX - session.pointer.startX) * session.direction);
}

function pointerUp(event) {
  if (session?.pointer?.id !== event.pointerId) return;
  pointerMove(event);
  finish(true);
}

function pointerCancel(event) {
  if (session?.pointer?.id === event.pointerId) finish(false);
}

function keyDown(event) {
  const index = targetIndex(event);
  if (index < 0 || session?.pointer || event.altKey || event.ctrlKey || event.metaKey) return;
  const {key} = event;
  if (!['Enter', 'Escape', 'Home', 'End', 'ArrowLeft', 'ArrowRight'].includes(key)) return;
  event.preventDefault();
  event.stopPropagation();
  if (session && session.index !== index) finish(false);
  if (key === 'Enter' || key === 'Escape') {
    finish(key === 'Enter');
    return;
  }
  const {min, max} = columns[index];
  if (key === 'End' && !Number.isFinite(max)) return;
  session ??= begin(index, null);
  if (!session) return;
  const start = session.initial[index];
  const step = (key === 'ArrowRight' ? 1 : -1) * session.direction * (event.shiftKey ? 50 : 10);
  preview(key === 'Home' ? min - start : key === 'End' ? max - start : session.widths[index] - start + step);
}

const listeners = new AbortController();
const options = {signal: listeners.signal};
table.addEventListener('pointerdown', pointerDown, options);
table.addEventListener('pointermove', pointerMove, options);
table.addEventListener('pointerup', pointerUp, options);
table.addEventListener('pointercancel', pointerCancel, options);
table.addEventListener('lostpointercapture', pointerCancel, options);
table.addEventListener('keydown', keyDown, options);
table.addEventListener('focusout', event => {
  if (session && !session.pointer && targetIndex(event) === session.index) finish(false);
}, options);
table.addEventListener('click', event => {
  if (targetIndex(event) >= 0) event.stopPropagation();
}, options);

const observer = new ResizeObserver(() => {
  if (content.clientWidth !== layoutWidth && !session) layout();
  else updateAccessibility();
});
observer.observe(content);
observer.observe(table);
window.addEventListener('resize', updateAccessibility, options);
const mutations = new MutationObserver(records => {
  if (records.some(({target}) => {
    if (target === table) return true;
    const element = target.nodeType === Node.ELEMENT_NODE ? target : target.parentElement;
    return table.tHead && element?.closest('thead') === table.tHead;
  })) {
    if (session) finish(false);
    else layout();
  }
});
mutations.observe(table, {childList: true, subtree: true, characterData: true, attributes: true,
  attributeFilter: ['data-astryx-resize-column', 'data-column-key', 'data-resize-fixed', 'data-resize-min',
    'data-resize-max', 'data-resize-weight', 'data-resize-floor', 'data-resize-enabled',
    'data-resize-name-template', 'data-resize-value-template']});
layout();
try {
  await dioxus.recv();
} finally {
  finish(false);
  observer.disconnect();
  mutations.disconnect();
  listeners.abort();
  for (const {cell} of columns) cell.style.removeProperty(columnWidthProperty);
  table.style.removeProperty(tableWidthProperty);
}
