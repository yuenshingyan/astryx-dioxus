const [id, initial, standalone = false] = await dioxus.recv();
const key = CSS.escape(id);
const viewport = document.querySelector(`[data-astryx-scroll-viewport="${key}"]`);
const content = viewport?.querySelector(standalone ? `[data-scroll-content="${key}"]` : ':scope > [data-scroll-content]');
if (!content) {
  if (standalone) dioxus.send([[[false, true, true], [false, true, true]], false]);
  return;
}
let config = initial;
let frame;
let mapping;
let is_scroll_capable;
let appliedOverflow = ['clip', 'clip'];
let delegation;
let stopped = false;
let previousReport;
const tolerance = SCROLL_OVERFLOW_TOLERANCE;
const report = (axes, keepsFocus) => {
  // Geometry can change without changing the effective axes or edge flags.
  const next = [axes, keepsFocus];
  const signature = JSON.stringify(next);
  if (previousReport === signature) return;
  previousReport = signature;
  const axisState = ([isScrollable, atStart, atEnd]) => ({isScrollable, atStart, atEnd});
  scrollOwners.set(viewport, {inline: axisState(axes[0]), block: axisState(axes[1])});
  if (standalone) dioxus.send(next);
};
const pair = (property, x, y) => {
  const value = x === y ? x : `${x} ${y}`;
  if (viewport.style.getPropertyValue(property) !== value || viewport.style.getPropertyPriority(property)) {
    viewport.style.setProperty(property, value);
  }
};
const applyOverflow = ([x, y]) => {
  // The CSSOM preserves unrelated declarations (including custom property values).
  viewport.style.removeProperty('overflow-inline');
  viewport.style.removeProperty('overflow-block');
  pair('overflow', x, y);
};
const applyChaining = (x, y) => {
  viewport.style.removeProperty('overscroll-behavior-inline');
  viewport.style.removeProperty('overscroll-behavior-block');
  pair('overscroll-behavior', x, y);
};
const syncDelegation = shouldDelegate => {
  if (shouldDelegate && !delegation) {
    delegation = new AbortController();
    attachScrollKeyboardDelegation(viewport, delegation.signal, content);
  } else if (!shouldDelegate && delegation) {
    delegation.abort();
    delegation = undefined;
  }
};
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
  const [[, , contain], label, keyboard] = config;
  const chaining = {x: 'auto', y: 'auto'};
  const axes = mapping.map(([axis, physical, requested, reversed]) => {
    const range = extent(physical);
    const offset = physical === 'x' ? viewport.scrollLeft : viewport.scrollTop;
    const logical_offset = reversed ? -offset : offset;
    const is_scrollable = requested && is_scroll_capable[physical] && range > tolerance;
    const at_start = !is_scrollable || logical_offset <= tolerance;
    const at_end = !is_scrollable || logical_offset >= range - tolerance;
    if (contain && is_scrollable) chaining[physical] = 'contain';
    if (!standalone) {
      set(`data-contain-${physical}`, contain && is_scrollable ? 'true' : null);
      set(`data-scrollable-${axis}`, is_scrollable ? 'true' : null);
      set(`data-scroll-${axis}-start`, at_start ? 'true' : null);
      set(`data-scroll-${axis}-end`, at_end ? 'true' : null);
    }
    return [is_scrollable, at_start, at_end];
  });
  const effective = axes.some(([scrollable]) => scrollable);
  const keepsFocus = !effective && viewport.ownerDocument.activeElement === viewport;
  if (standalone) {
    applyChaining(chaining.x, chaining.y);
    syncDelegation(effective && keyboard === 'contentOrViewport');
  } else {
    // Integrations like Table manage their own name.
    if (label !== null) set('aria-label', effective ? label : null);
    set('tabindex', effective ? '0' : keepsFocus ? '-1' : null);
  }
  report(axes, keepsFocus);
};
const measure = () => {
  frame = undefined;
  if (standalone && getComputedStyle(content).display === 'contents') {
    applyOverflow(['clip', 'clip']);
    applyChaining('auto', 'auto');
    syncDelegation(false);
    mapping = undefined;
    report(inactive, viewport.ownerDocument.activeElement === viewport);
    return;
  }
  if (standalone) applyOverflow(appliedOverflow);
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
    if (standalone) {
      const index = physical === 'x' ? 0 : 1;
      has_overflow_changed ||= appliedOverflow[index] !== value;
      appliedOverflow[index] = value;
    } else {
      has_overflow_changed = set(`data-overflow-${physical}`, value) || has_overflow_changed;
    }
  }
  if (standalone) applyOverflow(appliedOverflow);
  // A native gutter can change the range, or introduce overflow on the other
  // axis. Read the applied style before exposing keyboard and chaining state.
  const {overflowX, overflowY} = getComputedStyle(viewport);
  const scroll_capable = value => ['auto', 'scroll', 'overlay'].includes(value);
  is_scroll_capable = {x: scroll_capable(overflowX), y: scroll_capable(overflowY)};
  publish();
  if (has_overflow_changed) schedule();
};
const schedule = () => { if (!stopped && frame === undefined) frame = requestAnimationFrame(measure); };
const onScroll = () => { if (frame === undefined) publish(); };
const inactive = [[false, true, true], [false, true, true]];
const resize = new ResizeObserver(schedule);
const mutations = new MutationObserver(records => {
  if (!viewport.isConnected || !viewport.contains(content)) {
    if (standalone && viewport.isConnected) {
      applyOverflow(['clip', 'clip']);
      applyChaining('auto', 'auto');
    }
    report(inactive, viewport.ownerDocument.activeElement === viewport);
    stop();
    return;
  }
  // Parent child-list observers detect box removal, not unrelated sibling layout.
  if (records.some(record => viewport.contains(record.target) || record.type === 'attributes')) schedule();
});
const listeners = new AbortController();
const {signal} = listeners;
const stop = () => {
  if (stopped) return;
  stopped = true;
  cancelAnimationFrame(frame);
  resize.disconnect();
  mutations.disconnect();
  listeners.abort();
  syncDelegation(false);
  scrollOwners.delete(viewport);
};
resize.observe(viewport);
resize.observe(content);
mutations.observe(content, {subtree: true, childList: true, attributes: true, characterData: true});
for (let node = content.parentElement; node && node !== viewport; node = node.parentElement) {
  mutations.observe(node, {childList: true});
}
for (let ancestor = viewport; ancestor; ancestor = ancestor.parentElement) {
  mutations.observe(ancestor, {childList: true, attributes: true, attributeFilter: ['style', 'dir', 'class', 'hidden']});
}
viewport.addEventListener('scroll', onScroll, {passive: true, signal});
viewport.addEventListener('focusout', schedule, {signal});
viewport.addEventListener('load', schedule, {capture: true, signal});
viewport.addEventListener('transitionend', schedule, {signal});
viewport.addEventListener('animationend', schedule, {signal});
window.addEventListener('resize', schedule, {signal});
viewport.ownerDocument.fonts?.addEventListener('loadingdone', schedule, {signal});
try {
  report(inactive, false);
  measure();
  while (!stopped) {
    const next = await dioxus.recv();
    if (next === false || stopped) break;
    config = next;
    schedule();
  }
} finally {
  stop();
}
