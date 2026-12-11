const id = await dioxus.recv();
const track = document.getElementById(id);
if (!track) return;

const thumbs = Array.from(track.querySelectorAll('.astryx-slider__input'));
const rangeEvent = track.querySelector('.astryx-slider__range-event');
const hysteresis = 10;
const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
const disabled = () => track.hasAttribute('data-disabled');
const rendered = thumb => Number(thumb.dataset.value);
const listen = new AbortController();
let gesture;
let frame;
let restoreTimer;
let tapTimer;

function endTap() {
  clearTimeout(tapTimer);
  delete track.dataset.tap;
}

function animateTap() {
  track.dataset.tap = '';
  // A controlled owner may decline the request, leaving no transition to end.
  tapTimer = setTimeout(endTap, 400);
}

function sync() {
  for (const thumb of thumbs) thumb.value = thumb.dataset.value;
}

function restore() {
  clearTimeout(restoreTimer);
  restoreTimer = setTimeout(sync, 0);
}

function emit(thumb, value, type) {
  thumb.value = String(value);
  thumb.dispatchEvent(new Event(type, {bubbles: true, composed: true}));
}

function report(state, type) {
  if (!state.coincident) return emit(state.thumb, state.last, type);
  // On reversal the previously active thumb returns to the starting value.
  // Report that and the other thumb's movement as one range update.
  rangeEvent.textContent = state.thumb === thumbs[0]
    ? `${state.last},${state.origin}` : `${state.origin},${state.last}`;
  rangeEvent.dispatchEvent(new Event(type, {bubbles: true, composed: true}));
}

function constrain(thumb, raw, snap = true) {
  const min = Number(track.dataset.min);
  const step = Number(track.dataset.step);
  const lower = Number(thumb.min);
  const upper = Number(thumb.max);
  const steps = (raw - min) / step;
  const snapped = min + Math.round(steps) * step;
  // Round binary arithmetic noise, not the scale's bounds or a caller's mark.
  const value = snap && Number.isFinite(snapped) ? Number(snapped.toPrecision(15)) : raw;
  return clamp(value, lower, upper);
}

function geometry() {
  const rect = track.getBoundingClientRect();
  const vertical = track.hasAttribute('data-vertical');
  const rtl = !vertical && getComputedStyle(track).direction === 'rtl';
  const length = vertical ? rect.height : rect.width;
  const radius = thumbs[0].nextElementSibling.offsetWidth / 2;
  const along = vertical ? event => -event.clientY : rtl ? event => -event.clientX : event => event.clientX;
  const cross = vertical ? event => event.clientX : event => event.clientY;
  const start = (vertical ? -rect.bottom : rtl ? -rect.right : rect.left) + radius;
  return {rect, vertical, rtl, length, travel: Math.max(1, length - 2 * radius), along, cross, start};
}

function valueDelta(progress) {
  return Number(track.dataset.max) * progress - Number(track.dataset.min) * progress;
}

function trackValue(g, along) {
  const progress = clamp((along - g.start) / g.travel, 0, 1);
  return Number(track.dataset.min) * (1 - progress) + Number(track.dataset.max) * progress;
}

function markValue(target) {
  const mark = target.closest('[data-mark-value]');
  return mark ? Number(mark.dataset.markValue) : undefined;
}

function nearest(value) {
  if (thumbs.length === 1) return thumbs[0];
  const [lower, upper] = thumbs.map(rendered);
  return lower === upper ? thumbs[value < lower ? 0 : 1]
    : thumbs[value <= lower / 2 + upper / 2 ? 0 : 1];
}

function setThumb(state, thumb) {
  if (state.thumb && state.thumb !== thumb) delete state.thumb.dataset.pressed;
  state.thumb = thumb;
  thumb.dataset.pressed = state.kind;
  thumb.focus({preventScroll: true});
}

function constrainGesture(state, raw, snap = true) {
  const next = constrain(state.thumb, raw, snap);
  if (!state.coincident) return next;
  return state.thumb === thumbs[0] ? Math.min(next, state.origin) : Math.max(next, state.origin);
}

function update(state, raw, snap = true) {
  const next = constrainGesture(state, raw, snap);
  if (next === state.last) return;
  state.last = next;
  report(state, 'input');
}

function finish(shouldReport) {
  cancelAnimationFrame(frame);
  frame = undefined;
  const state = gesture;
  gesture = undefined;
  if (!state) return;
  if (state.thumb) delete state.thumb.dataset.pressed;
  if (track.hasPointerCapture(state.id)) track.releasePointerCapture(state.id);
  if (shouldReport && state.claimed && !disabled()) report(state, 'change');
  restore();
}

function pointerDown(event) {
  const hit = event.target.closest('.astryx-slider__input');
  if (event.button !== 0 || !event.isPrimary || (event.ctrlKey && /Mac/.test(navigator.platform))) {
    if (hit) event.preventDefault();
    return;
  }
  if (disabled()) {
    // A native range with a disabled reason is still a Tab stop, not editable.
    event.preventDefault();
    (hit ?? thumbs[0]).focus({preventScroll: true});
    return;
  }
  if (gesture?.settling) finish(true);
  if (gesture) {
    if (hit) event.preventDefault();
    return;
  }
  const g = geometry();
  const kind = event.pointerType;
  const along = g.along(event);
  const mark = markValue(event.target);
  // Enlarged coarse hit boxes may overlap; take the nearer thumb on the axis.
  const isThumb = hit && (kind === 'touch' || (() => {
    const face = hit.nextElementSibling.getBoundingClientRect();
    return event.clientX >= face.left && event.clientX <= face.right
      && event.clientY >= face.top && event.clientY <= face.bottom;
  })());
  const coincident = thumbs.length === 2 && rendered(thumbs[0]) === rendered(thumbs[1]);
  const raw = mark ?? trackValue(g, along);
  const thumb = isThumb && (kind !== 'touch' || coincident) ? hit : nearest(raw);
  const state = gesture = {
    id: event.pointerId, kind, g, along, cross: g.cross(event), mark,
    origin: rendered(thumb), last: rendered(thumb),
    relative: Boolean(isThumb), coincident: coincident && Boolean(isThumb),
    cancelled: false, claimed: false, settling: false, samples: [[event.timeStamp, along]],
  };
  // Prevent running the browser's separate range drag in parallel.
  if (hit || kind === 'mouse') event.preventDefault();
  if (isThumb || kind === 'mouse') setThumb(state, thumb);
  if (kind === 'mouse' && !isThumb) {
    state.claimed = true;
    update(state, raw, mark === undefined);
  }
  track.setPointerCapture(event.pointerId);
}

function pointerMove(event) {
  const state = gesture;
  if (!state || state.id !== event.pointerId || state.cancelled || state.settling || disabled()) return;
  const {g} = state;
  const along = g.along(event);
  const delta = along - state.along;
  const cross = g.cross(event) - state.cross;
  const distance = Math.hypot(delta, cross);
  if (!state.claimed) {
    if (!state.relative && state.kind === 'touch') {
      if (distance > hysteresis) state.cancelled = true;
      return;
    }
    if (state.kind === 'mouse' ? distance <= hysteresis : Math.abs(delta) <= hysteresis) return;
    if (state.kind !== 'mouse' && Math.abs(cross) > Math.abs(delta)) {
      state.cancelled = true;
      return;
    }
    state.claimed = true;
    state.offset = state.kind === 'mouse' ? hysteresis * delta / distance : Math.sign(delta) * hysteresis;
    if (!state.thumb) {
      const thumb = nearest(trackValue(g, along));
      setThumb(state, thumb);
      state.last = rendered(thumb);
    }
  }
  const travel = delta - (state.offset ?? 0);
  if (state.coincident && travel !== 0) {
    const thumb = thumbs[travel < 0 ? 0 : 1];
    if (thumb !== state.thumb) setThumb(state, thumb);
  }
  const raw = state.relative ? state.origin + valueDelta(travel / g.length) : trackValue(g, along);
  update(state, raw, !state.coincident || travel !== 0);
  state.samples.push([event.timeStamp, along]);
  while (state.samples.length > 1 && event.timeStamp - state.samples[0][0] > 80) state.samples.shift();
}

function settle(state, target, velocity, snapEnd) {
  if (target === state.last) {
    update(state, target, snapEnd);
    finish(true);
    return;
  }
  state.settling = true;
  // The pinned slider release uses a 0.4-second response, critically damped.
  // Drive the same value path for the thumb, fill, marks and formatted display.
  const omega = 2 * Math.PI / 0.4;
  const start = state.last;
  const offset = start - target;
  const started = performance.now();
  const tick = now => {
    if (disabled()) return finish(false);
    const elapsed = (now - started) / 1000;
    if (elapsed >= 0.45) {
      update(state, target, snapEnd);
      finish(true);
      return;
    }
    const value = target + (offset + (velocity + omega * offset) * elapsed) * Math.exp(-omega * elapsed);
    update(state, value);
    frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
}

function pointerUp(event) {
  const state = gesture;
  if (!state || state.settling || state.id !== event.pointerId) return;
  if (disabled()) return finish(false);
  const {g} = state;
  const along = g.along(event);
  const distance = Math.hypot(along - state.along, g.cross(event) - state.cross);
  if (!state.claimed) {
    if (state.cancelled || state.relative || state.kind === 'mouse' || distance > hysteresis) return finish(false);
    const raw = state.mark ?? trackValue(g, along);
    const thumb = nearest(raw);
    setThumb(state, thumb);
    state.last = rendered(thumb);
    state.claimed = true;
    // A tap requests the final value on lift, once. CSS springs the controlled
    // thumb and fill to that value without rewriting the owner's state in flight.
    if (state.kind === 'touch') animateTap();
    update(state, raw, state.mark === undefined);
    finish(true);
    return;
  }
  if (state.kind !== 'touch') return finish(true);
  const [time, position] = state.samples[0];
  const dt = event.timeStamp - time;
  const velocity = dt > 0 && dt <= 80 ? (along - position) / dt * 1000 : 0;
  const {rect} = g;
  const inside = event.clientX >= rect.left - 24 && event.clientX <= rect.right + 24
    && event.clientY >= rect.top - 24 && event.clientY <= rect.bottom + 24;
  const rate = 0.996;
  const projection = inside ? velocity / 1000 * rate / (1 - rate) * 0.4 : 0;
  const target = constrainGesture(state, state.last + valueDelta(projection / g.length));
  settle(state, target, valueDelta(velocity / g.length), true);
}

function cancel(event) {
  if (gesture?.id === event.pointerId && !gesture.settling) finish(true);
}

function keyDown(event) {
  const thumb = event.target;
  if (!thumbs.includes(thumb) || event.defaultPrevented) return;
  if (!disabled() && (event.altKey || event.ctrlKey || event.metaKey)) return;
  const current = rendered(thumb);
  const step = Number(track.dataset.step);
  const inline = !track.hasAttribute('data-vertical') && getComputedStyle(track).direction === 'rtl' ? -1 : 1;
  let raw;
  switch (event.key) {
    case 'ArrowLeft': raw = current - step * inline; break;
    case 'ArrowRight': raw = current + step * inline; break;
    case 'ArrowDown': raw = current - step; break;
    case 'ArrowUp': raw = current + step; break;
    case 'PageDown': raw = current - 10 * step; break;
    case 'PageUp': raw = current + 10 * step; break;
    case 'Home': raw = Number(thumb.min); break;
    case 'End': raw = Number(thumb.max); break;
    default: return;
  }
  event.preventDefault();
  if (disabled()) return;
  finish(true);
  endTap();
  const next = constrain(thumb, raw, event.key !== 'Home' && event.key !== 'End');
  if (next !== current) emit(thumb, next, 'input');
  emit(thumb, next, 'change');
}

const observer = new MutationObserver(records => {
  if (disabled()) finish(false);
  for (const {target} of records) {
    if (thumbs.includes(target)) target.value = target.dataset.value;
  }
});
observer.observe(track, {subtree: true, attributes: true, attributeFilter: ['data-value', 'data-disabled', 'min', 'max']});
const on = (type, run) => track.addEventListener(type, run, {signal: listen.signal});
on('pointerdown', event => { endTap(); pointerDown(event); });
on('pointermove', pointerMove);
on('pointerup', pointerUp);
on('pointercancel', cancel);
on('lostpointercapture', cancel);
on('keydown', keyDown);
// Chromium's native range touch handling can emit trusted events even when
// pointerdown was cancelled. The custom controller owns an active gesture;
// only its synthetic reports may reach the controlled owner during that time.
// Leave native assistive input outside a gesture intact, and do not cancel
// touchstart/touchmove: cross-axis swipes must still be able to scroll.
function guardNativeGesture(event) {
  if (!event.isTrusted || !thumbs.includes(event.target) || (!gesture && !disabled())) return;
  sync();
  event.stopImmediatePropagation();
}
for (const type of ['input', 'change']) {
  track.addEventListener(type, guardNativeGesture, {capture: true, signal: listen.signal});
}
on('input', () => { if (disabled()) restore(); });
on('change', restore);
on('click', event => { if (thumbs.includes(event.target)) event.preventDefault(); });
on('transitionend', event => {
  if (event.target.classList.contains('astryx-slider__thumb') && event.propertyName.startsWith('inset-')) endTap();
});
sync();
try { await dioxus.recv(); }
finally {
  listen.abort();
  observer.disconnect();
  finish(false);
  endTap();
  clearTimeout(restoreTimer);
}
