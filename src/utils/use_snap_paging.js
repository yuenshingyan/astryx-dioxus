// Adapted from Astryx SnapPaging and GestureHost. See THIRD_PARTY_NOTICES.md.

const WHEEL_IDLE_MS = 140;
const POINTER_SLOP = 8;
const FLICK_PROJECTION_MS = 120;
const clamp = (value, start, end) => Math.min(end, Math.max(start, value));
const px = value => Number.parseFloat(value) || 0;
const nearest = (stops, target) => stops.reduce((best, stop, index) =>
  Math.abs(stop - target) < Math.abs(stops[best] - target) ? index : best, 0);

function measure(scroller) {
  const end = scroller.scrollWidth - scroller.clientWidth;
  if (end <= 1) return null;
  const style = getComputedStyle(scroller);
  const rtl = style.direction === 'rtl';
  const sign = rtl ? -1 : 1;
  const paddingStart = px(rtl ? style.scrollPaddingRight : style.scrollPaddingLeft);
  const paddingEnd = px(rtl ? style.scrollPaddingLeft : style.scrollPaddingRight);
  const border = rtl ? scroller.offsetWidth - scroller.clientWidth - scroller.clientLeft : scroller.clientLeft;
  const box = scroller.getBoundingClientRect();
  const scale = box.width / scroller.offsetWidth || 1;
  const offset = sign * scroller.scrollLeft;
  const origin = clamp(offset, 0, end);
  const stops = [];
  for (const slide of scroller.children) {
    const item = slide.getBoundingClientRect();
    const fromEdge = rtl ? box.right - item.right : item.left - box.left;
    const position = clamp(offset + fromEdge / scale - border - paddingStart, 0, end);
    if (!stops.length || position > stops.at(-1) + 0.5) stops.push(position);
  }
  if (stops.length < 2) return null;

  const index = nearest(stops, origin);
  const anchor = stops[index];
  const width = Math.max(1, scroller.clientWidth - paddingStart - paddingEnd);
  const oneItem = scroller.dataset.snapPaging === 'item';
  const before = index === 0 ? anchor : stops[oneItem ? index - 1 : Math.min(index - 1, nearest(stops, anchor - width))];
  const after = index === stops.length - 1 ? anchor : stops[oneItem ? index + 1 : Math.max(index + 1, nearest(stops, anchor + width))];
  return {origin, sign, before, anchor, after};
}

// WheelEvent has no device kind. Use the pinned GestureHost's conservative
// classification: ambiguous events and mouse notches keep native scrolling.
function isContinuousWheel(event) {
  if (event.deltaMode !== 0 || event.shiftKey || event.ctrlKey) return false;
  const precise = (delta, legacy) => {
    if (typeof legacy !== 'number') return false;
    if (delta === 0) return legacy === 0;
    const fraction = Math.abs(delta - Math.round(delta));
    if ((fraction > 0 && fraction < 0.01) || (legacy !== 0 && legacy % 120 === 0 && delta % 40 === 0)) return false;
    const scaled = 3 * Math.abs(delta);
    return Math.abs(Math.abs(legacy) - scaled) <= Math.max(1.5, 0.05 * scaled);
  };
  return precise(event.deltaX, event.wheelDeltaX) && precise(event.deltaY, event.wheelDeltaY);
}

export function attachSnapPaging(scroller) {
  const owns = event => event.target.closest?.('.astryx-carousel__scroller') === scroller;
  const listeners = new AbortController();
  const listen = (name, handler, options) => scroller.addEventListener(name, handler, {
    signal: listeners.signal, ...options,
  });
  let pointer = null;
  let gesture = null;
  let wheelTimer;

  function begin(kind) {
    const layout = measure(scroller);
    if (!layout) return false;
    const style = scroller.style;
    gesture = {
      ...layout, kind, distance: 0, velocity: 0, movedAt: null,
      snap: style.getPropertyValue('scroll-snap-type'),
      priority: style.getPropertyPriority('scroll-snap-type'),
    };
    style.setProperty('scroll-snap-type', 'none');
    // Stop an earlier smooth scroll at the position where it was caught.
    scroller.scrollTo({left: layout.sign * layout.origin, behavior: 'instant'});
    return true;
  }

  function move(distance, time) {
    const dt = gesture.movedAt === null ? 16 : Math.max(16, time - gesture.movedAt);
    gesture.velocity = (distance - gesture.distance) / dt;
    gesture.movedAt = time;
    gesture.distance = distance;
    const {origin, before, after, sign} = gesture;
    const shown = clamp(origin + distance, Math.min(origin, before), Math.max(origin, after));
    scroller.scrollTo({left: sign * shown, behavior: 'instant'});
  }

  function finish({cancel = false, still = false, animate = true} = {}) {
    clearTimeout(wheelTimer);
    if (!gesture) return;
    const {origin, anchor, before, after, distance, velocity, sign, snap, priority} = gesture;
    gesture = null;
    const style = scroller.style;
    if (snap) style.setProperty('scroll-snap-type', snap, priority);
    else style.removeProperty('scroll-snap-type');
    const projected = origin + distance + (still ? 0 : velocity * FLICK_PROJECTION_MS);
    const stops = [anchor, before, after]; // A tie favors the original page.
    const target = cancel ? anchor : stops[nearest(stops, projected)];
    const smooth = animate && !matchMedia('(prefers-reduced-motion: reduce)').matches;
    scroller.scrollTo({left: sign * target, behavior: smooth ? 'smooth' : 'instant'});
  }

  listen('pointerdown', event => {
    if (!owns(event) || !event.isPrimary || !['touch', 'pen'].includes(event.pointerType)) return;
    if (gesture?.kind === 'wheel') finish({animate: false});
    pointer = {id: event.pointerId, x: event.clientX, y: event.clientY};
  });
  listen('pointermove', event => {
    if (pointer?.id !== event.pointerId) return;
    const dx = event.clientX - pointer.x;
    if (gesture?.kind !== 'pointer') {
      const dy = event.clientY - pointer.y;
      if (Math.max(Math.abs(dx), Math.abs(dy)) < POINTER_SLOP) return;
      if (Math.abs(dx) <= Math.abs(dy) || !begin('pointer')) {
        pointer = null;
        return;
      }
      if (event.isTrusted) scroller.setPointerCapture(event.pointerId);
    }
    move(-gesture.sign * dx, event.timeStamp);
  });
  const endPointer = event => {
    if (pointer?.id !== event.pointerId) return;
    // The touched element loses implicit capture when we claim it. Its
    // bubbling event is a handoff, not a loss of the scroller's capture.
    if (event.type === 'lostpointercapture' && gesture?.kind === 'pointer' && event.target !== scroller) return;
    pointer = null;
    if (gesture?.kind === 'pointer') finish({
      cancel: event.type !== 'pointerup', still: event.timeStamp - gesture.movedAt > 75,
    });
  };
  for (const name of ['pointerup', 'pointercancel', 'lostpointercapture']) listen(name, endPointer);
  listen('wheel', event => {
    if (!owns(event) || event.defaultPrevented || !event.cancelable || gesture?.kind === 'pointer') return;
    if (!isContinuousWheel(event) || Math.abs(event.deltaX) <= Math.abs(event.deltaY)) {
      if (gesture?.kind === 'wheel') finish({animate: false});
      return;
    }
    if (!gesture && !begin('wheel')) return;
    pointer = null;
    event.preventDefault();
    move(gesture.distance + gesture.sign * event.deltaX, event.timeStamp);
    const {distance, origin, before, after} = gesture;
    const span = Math.abs((distance < 0 ? before : after) - origin);
    clearTimeout(wheelTimer);
    wheelTimer = setTimeout(() => finish({still: Math.abs(distance) < span / 10}), WHEEL_IDLE_MS);
  }, {passive: false, capture: true});

  scroller.dataset.snapPagingReady = '';
  return () => {
    listeners.abort();
    if (pointer && scroller.hasPointerCapture(pointer.id)) scroller.releasePointerCapture(pointer.id);
    finish({cancel: true, animate: false});
    delete scroller.dataset.snapPagingReady;
  };
}
