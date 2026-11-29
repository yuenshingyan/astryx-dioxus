const [id, initial] = await dioxus.recv();
const viewport = document.querySelector(`[data-astryx-scroll-viewport="${CSS.escape(id)}"]`);
const content = viewport?.querySelector(':scope > [data-scroll-content]');
if (!content) return;
let config = initial;
let frame;
let mapping;
let is_scroll_capable;
const tolerance = 1;
const set = (name, value) => {
  if (viewport.getAttribute(name) === value) return false;
  if (value === null) viewport.removeAttribute(name);
  else viewport.setAttribute(name, value);
  return true;
};
const extent = physical => physical === 'x'
  ? viewport.scrollWidth - viewport.clientWidth
  : viewport.scrollHeight - viewport.clientHeight;
const publish = () => {
  if (!mapping || !viewport.clientWidth || !viewport.clientHeight) return;
  const [[, , contain], label] = config;
  let is_effective = false;
  for (const [axis, physical, requested, reversed] of mapping) {
    const range = extent(physical);
    const offset = physical === 'x' ? viewport.scrollLeft : viewport.scrollTop;
    const logical_offset = reversed ? Math.abs(offset) : offset;
    const is_scrollable = requested && is_scroll_capable[physical] && range > tolerance;
    is_effective ||= is_scrollable;
    set(`data-contain-${physical}`, contain && is_scrollable ? 'true' : null);
    set(`data-scrollable-${axis}`, is_scrollable ? 'true' : null);
    set(`data-scroll-${axis}-start`, !is_scrollable || logical_offset <= tolerance ? 'true' : null);
    set(`data-scroll-${axis}-end`, !is_scrollable || logical_offset >= range - tolerance ? 'true' : null);
  }
  // Integrations like Table manage their own name.
  if (label !== null) set('aria-label', is_effective ? label : null);
  set('tabindex', is_effective ? '0' : viewport.ownerDocument.activeElement === viewport ? '-1' : null);
};
const measure = () => {
  frame = undefined;
  if (!viewport.isConnected || !viewport.clientWidth || !viewport.clientHeight) return;
  const [[axis, always]] = config;
  const {writingMode, direction} = getComputedStyle(viewport);
  const vertical = writingMode.startsWith('vertical') || writingMode.startsWith('sideways');
  const rtl = direction === 'rtl';
  mapping = [
    ['inline', vertical ? 'y' : 'x', axis !== 'block', writingMode === 'sideways-lr' ? !rtl : rtl],
    ['block', vertical ? 'x' : 'y', axis !== 'inline', writingMode.endsWith('-rl')],
  ];
  const axes = mapping.map(([, physical, requested]) => [physical, requested, requested && extent(physical) > tolerance]);
  const contains = always || axes.some(([, , overflows]) => overflows);
  let has_overflow_changed = false;
  for (const [physical, requested, overflows] of axes) {
    const value = !contains ? 'clip' : (always ? requested : overflows) ? 'auto' : 'hidden';
    has_overflow_changed = set(`data-overflow-${physical}`, value) || has_overflow_changed;
  }
  // A native gutter can change the range, or introduce overflow on the other
  // axis. Read the applied style before exposing keyboard and chaining state.
  const {overflowX, overflowY} = getComputedStyle(viewport);
  const scroll_capable = value => ['auto', 'scroll', 'overlay'].includes(value);
  is_scroll_capable = {x: scroll_capable(overflowX), y: scroll_capable(overflowY)};
  publish();
  if (has_overflow_changed) schedule();
};
const schedule = () => { if (frame === undefined) frame = requestAnimationFrame(measure); };
const resize = new ResizeObserver(schedule);
resize.observe(viewport);
resize.observe(content);
const mutations = new MutationObserver(schedule);
mutations.observe(content, {subtree: true, childList: true, attributes: true, characterData: true});
for (let ancestor = viewport; ancestor; ancestor = ancestor.parentElement) {
  mutations.observe(ancestor, {attributes: true, attributeFilter: ['style', 'dir', 'class', 'hidden']});
}
viewport.addEventListener('scroll', publish, {passive: true});
viewport.addEventListener('focusout', schedule);
viewport.addEventListener('load', schedule, true);
viewport.addEventListener('transitionend', schedule);
window.addEventListener('resize', schedule);
viewport.ownerDocument.fonts?.addEventListener('loadingdone', schedule);
try {
  measure();
  while (true) {
    const next = await dioxus.recv();
    if (next === false) break;
    config = next;
    schedule();
  }
} finally {
  cancelAnimationFrame(frame);
  resize.disconnect();
  mutations.disconnect();
  viewport.removeEventListener('scroll', publish);
  viewport.removeEventListener('focusout', schedule);
  viewport.removeEventListener('load', schedule, true);
  viewport.removeEventListener('transitionend', schedule);
  window.removeEventListener('resize', schedule);
  viewport.ownerDocument.fonts?.removeEventListener('loadingdone', schedule);
}
