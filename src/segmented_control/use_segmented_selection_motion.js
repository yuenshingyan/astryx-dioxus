// SegmentedControl owns the moving surface; only the item click requests a value.
const root = document.getElementById(await dioxus.recv());
if (!root) return;
const lifecycle = new AbortController();
const { signal } = lifecycle;
const coarse = matchMedia('(pointer: coarse)');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const forced = matchMedia('(forced-colors: active)');
const itemSelector = '.astryx-segmented-control__item';
const owns = item => item?.closest('[role=radiogroup]') === root && !item.closest('[hidden],[inert]');
const enabled = item => owns(item) && !root.matches('[aria-disabled=true]') &&
  !item.matches('[aria-disabled=true],:disabled');
const style = (name, value) => root.style.setProperty(`--_segmented-${name}`, value);
let options = [];
let selected, settled, base, press, suppressedClick, colored, pressed;
let frame = 0;

const measures = () => {
  const rect = root.getBoundingClientRect();
  const sx = rect.width / root.offsetWidth || 1;
  const sy = rect.height / root.offsetHeight || 1;
  const point = x => (x - rect.left) / sx;
  const boxes = options.filter(item => item.getClientRects().length).map(item => {
    const box = item.getBoundingClientRect();
    const x = point(box.left), y = (box.top - rect.top) / sy;
    const width = box.width / sx, height = box.height / sy;
    return { item, x, y, width, height, center: x + width / 2 };
  }).filter(box => box.width > 0 && box.height > 0);
  return { point, boxes };
};
const writeBox = (layer, box) => {
  for (const key of ['x', 'y', 'width', 'height']) style(`${layer}-${key}`, `${box[key]}px`);
};
const transform = (from, to) => `translate(${from.x - to.x}px, ${from.y - to.y}px) scale(${from.width / to.width}, ${from.height / to.height})`;
const visualBox = () => {
  if (!base) return null;
  const value = getComputedStyle(root, '::before').transform;
  if (value === 'none') return base;
  const matrix = new DOMMatrixReadOnly(value);
  return { x: base.x + matrix.e, y: base.y + matrix.f, width: base.width * matrix.a, height: base.height * matrix.d };
};
const settle = (box, { from, fadeFrom, animate = true } = {}) => {
  root.removeAttribute('data-segmented-transition');
  root.toggleAttribute('data-segmented-lens', !!box && !forced.matches);
  root.toggleAttribute('data-segmented-fade', !!fadeFrom);
  base = box;
  if (!box || forced.matches) return;
  writeBox('lens', box);
  if (fadeFrom) writeBox('fade', fadeFrom);
  style('transform', from && !fadeFrom ? transform(from, box) : 'none');
  style('opacity', fadeFrom ? '0' : '1');
  style('fade-opacity', fadeFrom ? '1' : '0');
  if (animate && (from || fadeFrom)) {
    // Commit the start pose before enabling the transform/opacity transitions.
    getComputedStyle(root, '::before').opacity;
    root.setAttribute('data-segmented-transition', '');
    style('transform', 'none');
    style('opacity', '1');
    style('fade-opacity', '0');
  }
};
const setFaces = (color, overlay) => {
  if (colored !== color) {
    colored?.removeAttribute('data-segmented-face');
    color?.setAttribute('data-segmented-face', '');
    colored = color;
  }
  if (pressed !== overlay) {
    pressed?.removeAttribute('data-segmented-pressed');
    overlay?.setAttribute('data-segmented-pressed', '');
    pressed = overlay;
  }
};
const clearPress = () => {
  const held = press;
  press = null;
  if (held?.item.hasPointerCapture(held.id)) held.item.releasePointerCapture(held.id);
  root.removeAttribute('data-segmented-carry');
  root.removeAttribute('data-segmented-tracking');
  setFaces(null, null);
};
const sameBox = (a, b) => a && b && ['x', 'y', 'width', 'height'].every(key => a[key] === b[key]);
const resize = new ResizeObserver(() => sync());
const sync = () => {
  const nextOptions = [...root.querySelectorAll(itemSelector)].filter(owns);
  for (const item of options) if (!nextOptions.includes(item)) resize.unobserve(item);
  for (const item of nextOptions) if (!options.includes(item)) resize.observe(item);
  options = nextOptions;
  const next = options.find(item => item.matches('[aria-checked=true]'));
  const { boxes } = measures();
  const box = boxes.find(box => box.item === next);
  const changed = next !== selected;
  const from = visualBox();
  const previous = boxes.find(box => box.item === selected) ?? settled;
  if (press && (changed || (!box && press.carries) || !enabled(press.item))) {
    suppressedClick = press.id;
    clearPress();
    if (!changed) settle(box, { from: reduced.matches ? null : from });
  }
  if (!press && (changed || !sameBox(box, settled))) {
    // The leaving surface is where the pointer last carried it, not the old
    // radio's resting box. Neither layer moves during a reduced-motion fade.
    settle(box, changed && previous ? reduced.matches ? { fadeFrom: from ?? previous } : { from } : {});
  }
  selected = next;
  settled = box;
};
const distance = (box, x) => Math.max(box.x - x, 0, x - box.x - box.width);
const nearest = (boxes, x) => boxes.reduce((best, box) => !best ||
  distance(box, x) < distance(best, x) ? box : best, null);
const pose = clientX => {
  const { boxes, point } = measures();
  const x = point(clientX);
  const target = nearest(boxes, x);
  if (!press.carries || !base || !target || forced.matches) {
    setFaces(null, enabled(target?.item) && target.item !== selected ? target.item : null);
    return target?.item;
  }
  const center = Math.min(Math.max(x + press.offset, Math.min(...boxes.map(box => box.center)) - 12),
    Math.max(...boxes.map(box => box.center)) + 12);
  const width = press.lifts ? base.width + 24 : base.width;
  const height = press.lifts ? base.height + 16 : base.height;
  style('transform', transform({ x: center - width / 2, y: base.y + (base.height - height) / 2, width, height }, base));
  const face = nearest(boxes, center);
  const oldFace = boxes.find(box => box.item === colored);
  if (!oldFace || distance(oldFace, center) - distance(face, center) > 4) setFaces(face.item, null);
  return target.item;
};
const down = event => {
  if (!event.isPrimary || event.button !== 0 || press || event.defaultPrevented) return;
  suppressedClick = null;
  const item = event.target.closest?.(itemSelector);
  if (!enabled(item)) return;
  const { boxes, point } = measures();
  const carries = item === selected && !!settled;
  const lifts = carries && coarse.matches && !reduced.matches;
  const box = boxes.find(box => box.item === item);
  if (!box) return;
  cancelAnimationFrame(frame);
  press = { id: event.pointerId, item, carries, lifts, offset: box.center - point(event.clientX) };
  item.setPointerCapture(event.pointerId);
  root.setAttribute('data-segmented-tracking', '');
  if (carries) {
    settle(box);
    root.setAttribute('data-segmented-carry', '');
    if (lifts) root.setAttribute('data-segmented-transition', '');
  }
  pose(event.clientX);
};
const matchesPress = event => press && press.id === event.pointerId;
const move = event => {
  if (!matchesPress(event)) return;
  root.removeAttribute('data-segmented-transition');
  pose(event.clientX);
};
const restore = () => {
  const from = visualBox();
  const displaced = from && !sameBox(from, settled);
  settle(settled, displaced ? reduced.matches ? { fadeFrom: from } : { from } : {});
};
const cancel = () => {
  if (!press) return;
  suppressedClick = press.id;
  clearPress();
  settle(settled);
};
const up = event => {
  if (!matchesPress(event)) return;
  const origin = press.item;
  const target = pose(event.clientX);
  const hit = document.elementFromPoint(event.clientX, event.clientY)?.closest(itemSelector);
  clearPress();
  // Direct taps keep their native click. A tracked release uses the same click
  // path on the destination, but must not also activate the capture origin.
  const nativeClick = target === origin && hit === origin && enabled(origin);
  if (!nativeClick) suppressedClick = event.pointerId;
  if (!enabled(target) || target === selected) {
    restore();
    return;
  }
  const before = selected;
  if (!nativeClick) {
    target.focus({ preventScroll: true });
    target.click();
  }
  // The owner can veto or decline a request. Let its DOM update land first,
  // but never leave the visual selection at an uncommitted destination.
  frame = requestAnimationFrame(() => { if (!press && before === selected) restore(); });
};
const click = event => {
  if (suppressedClick == null || !event.isTrusted || event.detail === 0) return;
  if (event.pointerId > 0 && event.pointerId !== suppressedClick) return;
  suppressedClick = null;
  event.preventDefault();
  event.stopImmediatePropagation();
};
const reset = () => {
  cancel();
  settle(settled, { animate: false });
};
const observer = new MutationObserver(sync);
observer.observe(root, { subtree: true, childList: true, attributes: true,
  attributeFilter: ['aria-checked', 'aria-disabled', 'hidden', 'inert', 'data-size', 'data-fill', 'dir'] });
resize.observe(root);
root.addEventListener('pointerdown', down, { signal });
root.addEventListener('pointermove', move, { signal });
root.addEventListener('pointerup', up, { signal });
for (const type of ['pointercancel', 'lostpointercapture']) {
  root.addEventListener(type, event => { if (matchesPress(event)) cancel(); }, { signal });
}
root.addEventListener('click', click, { signal, capture: true });
document.addEventListener('keydown', event => {
  if (!press || event.key !== 'Escape' || event.defaultPrevented) return;
  event.preventDefault();
  cancel();
}, { signal });
window.addEventListener('blur', cancel, { signal });
for (const media of [coarse, reduced, forced]) media.addEventListener('change', reset, { signal });
try {
  sync();
  await dioxus.recv();
} finally {
  lifecycle.abort();
  observer.disconnect();
  resize.disconnect();
  cancelAnimationFrame(frame);
  clearPress();
  settle(null);
}
