const id = await dioxus.recv();
const stage = document.querySelector(`[data-astryx-lightbox-stage="${CSS.escape(id)}"]`);
const dialog = stage?.closest('dialog');
if (!dialog) return;

const taps = 280;
const slop = 10;
const controls = 'button, a, input, select, textarea, figcaption, [role="status"]';
// Native video controls live in a closed UA shadow tree; preserve the bottom band.
const videoControlsBand = 48;
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
const listeners = new AbortController();
const pointers = new Map();
let media;
let mediaKey;
let lastTouch = -Infinity;
let scale = 1;
let x = 0;
let y = 0;
let dragY = 0;
let gesture;
let lastTap;
let backgroundDown;
let suppressClick = false;
let frame = 0;

const rect = () => stage.getBoundingClientRect();
const zoomable = () => stage.dataset.zoom === 'true' && media instanceof HTMLImageElement;
const gallery = () => stage.dataset.gallery === 'true';
const rtl = () => getComputedStyle(stage).direction === 'rtl';
const clamp = (value, limit) => Math.max(-limit, Math.min(limit, value));
const point = event => ({x: event.clientX, y: event.clientY});
const distance = (a, b) => Math.hypot(b.x - a.x, b.y - a.y);
const midpoint = (a, b) => ({x: (a.x + b.x) / 2, y: (a.y + b.y) / 2});
const protectedTarget = event => event.target instanceof Element && event.target.closest(controls);

function fitted(box) {
  if (!(media instanceof HTMLImageElement) || !media.naturalWidth) {
    return {width: box.width, height: box.height};
  }
  const ratio = Math.min(box.width / media.naturalWidth, box.height / media.naturalHeight);
  return {width: media.naturalWidth * ratio, height: media.naturalHeight * ratio};
}

function paint() {
  if (!(media instanceof HTMLImageElement)) return;
  const box = rect();
  const {width, height} = fitted(box);
  x = clamp(x, Math.max(0, (width * scale - box.width) / 2));
  y = clamp(y, Math.max(0, (height * scale - box.height) / 2));
  media.style.transform = scale === 1 && dragY === 0
    ? '' : `translate(${x}px, ${y + dragY}px) scale(${scale})`;
  if (zoomable()) {
    stage.dataset.zoomed = String(scale > 1);
    stage.setAttribute('aria-pressed', String(scale > 1));
  }
}

function stopMomentum() {
  cancelAnimationFrame(frame);
  frame = 0;
}

function resetInteraction() {
  stopMomentum();
  for (const [id, target] of pointers) {
    if (target.capture?.hasPointerCapture(id)) target.capture.releasePointerCapture(id);
  }
  pointers.clear();
  gesture = lastTap = backgroundDown = undefined;
  scale = 1;
  x = y = dragY = 0;
}

function syncMedia() {
  const next = stage.querySelector('img, video');
  if (media !== next || mediaKey !== stage.dataset.mediaKey) {
    resetInteraction();
    media = next;
    mediaKey = stage.dataset.mediaKey;
  }
  if (!zoomable()) {
    stopMomentum();
    scale = 1;
    stage.removeAttribute('aria-pressed');
    delete stage.dataset.zoomed;
  }
  paint();
}

function overMedia(event) {
  if (media instanceof HTMLVideoElement) return media.contains(event.target);
  if (!(media instanceof HTMLImageElement)) return false;
  const box = rect();
  const {width, height} = fitted(box);
  return event.clientX >= box.left && event.clientX <= box.right &&
    event.clientY >= box.top && event.clientY <= box.bottom &&
    Math.abs(event.clientX - (box.left + box.width / 2 + x)) <= width * scale / 2 &&
    Math.abs(event.clientY - (box.top + box.height / 2 + y + dragY)) <= height * scale / 2;
}

function zoomAt(next, from, to = from) {
  const box = rect();
  const cx = box.left + box.width / 2;
  const cy = box.top + box.height / 2;
  next = Math.max(1, Math.min(5, next));
  const factor = next / scale;
  x = to.x - cx - (from.x - cx - x) * factor;
  y = to.y - cy - (from.y - cy - y) * factor;
  scale = next;
  dragY = 0;
  paint();
}

function toggleZoom(at) {
  stopMomentum();
  zoomAt(scale > 1 ? 1 : 2, at);
}

function panBy(dx, dy) {
  x += dx;
  y += dy;
  paint();
}

function momentum(vx, vy) {
  if (reducedMotion.matches) return;
  let last = performance.now();
  function tick(now) {
    const dt = Math.min(32, now - last);
    last = now;
    const decay = Math.exp(-dt / 150);
    const beforeX = x;
    const beforeY = y;
    panBy(vx * dt, vy * dt);
    vx = beforeX === x ? 0 : vx * decay;
    vy = beforeY === y ? 0 : vy * decay;
    frame = Math.hypot(vx, vy) >= 0.025 ? requestAnimationFrame(tick) : 0;
  }
  frame = requestAnimationFrame(tick);
}

function down(event) {
  if (event.button !== 0) return;
  const start = point(event);
  const onMedia = overMedia(event);
  const isProtected = protectedTarget(event);
  if (!pointers.size) {
    backgroundDown = onMedia || isProtected ? undefined : start;
    suppressClick = false;
  }
  if (isProtected || !stage.contains(event.target)) return;
  const isTouch = event.pointerType === 'touch';
  const onVideo = onMedia && media instanceof HTMLVideoElement;
  const onPhoto = onMedia && media instanceof HTMLImageElement;
  if (onVideo && (!isTouch || !gallery() ||
      start.y >= media.getBoundingClientRect().bottom - videoControlsBand)) return;
  if (!isTouch && !onPhoto) return;
  stopMomentum();
  const capture = event.target;
  // Touch pointers already have implicit capture; leave video taps native.
  if (!onVideo) capture.setPointerCapture(event.pointerId);
  pointers.set(event.pointerId, {...start, capture});
  if (pointers.size === 1) {
    gesture = {kind: 'pending', start, last: start, time: event.timeStamp, isTouch, onPhoto};
  } else if (pointers.size === 2 && isTouch && gesture?.isTouch && zoomable()) {
    const [a, b] = pointers.values();
    gesture = {kind: 'pinch', span: distance(a, b), center: midpoint(a, b)};
    dragY = 0;
    paint();
    suppressClick = true;
    lastTap = undefined;
  } else {
    gesture = {kind: 'ignored'};
    suppressClick = true;
    lastTap = undefined;
  }
}

function move(event) {
  const tracked = pointers.get(event.pointerId);
  if (!tracked || !gesture) return;
  const now = point(event);
  Object.assign(tracked, now);
  if (gesture.kind === 'pinch') {
    const [a, b] = pointers.values();
    if (!b) return;
    const span = distance(a, b);
    const center = midpoint(a, b);
    zoomAt(scale * span / Math.max(gesture.span, 1), gesture.center, center);
    Object.assign(gesture, {span, center});
    return;
  }
  if (gesture.kind === 'ignored') return;
  if (gesture.kind === 'pending') {
    const dx = now.x - gesture.start.x;
    const dy = now.y - gesture.start.y;
    if (Math.hypot(dx, dy) < slop) return;
    suppressClick = true;
    lastTap = undefined;
    const horizontal = Math.abs(dx) > Math.abs(dy);
    if (scale > 1 && gesture.onPhoto) gesture.kind = 'pan';
    else if (scale === 1 && gesture.isTouch && horizontal && gallery()) gesture.kind = 'swipe';
    else if (scale === 1 && gesture.isTouch && !horizontal && dy > 0 && gesture.onPhoto) {
      gesture.kind = 'dismiss';
    } else gesture.kind = 'ignored';
  }
  if (gesture.kind === 'pan') {
    const mx = now.x - gesture.last.x;
    const my = now.y - gesture.last.y;
    const dt = Math.max(1, event.timeStamp - gesture.time);
    panBy(mx, my);
    gesture.vx = 0.65 * clamp(mx / dt, 3) + 0.35 * (gesture.vx ?? 0);
    gesture.vy = 0.65 * clamp(my / dt, 3) + 0.35 * (gesture.vy ?? 0);
    gesture.last = now;
    gesture.time = event.timeStamp;
  } else if (gesture.kind === 'dismiss') {
    dragY = Math.max(0, now.y - gesture.start.y);
    paint();
  }
}

function end(event) {
  if (!pointers.delete(event.pointerId) || !gesture) return;
  const ended = gesture;
  // After a pinch, a remaining finger cannot become a gallery swipe or dismissal.
  gesture = pointers.size ? {kind: 'ignored'} : undefined;
  if (event.type === 'pointerup') {
    const at = point(event);
    if (event.pointerType === 'touch') lastTouch = event.timeStamp;
    if (ended.kind === 'pinch' && gesture && scale > 1) {
      const [{x, y}] = pointers.values();
      gesture = {kind: 'pan', last: {x, y}, time: event.timeStamp, isTouch: true};
    } else if (ended.kind === 'pending' && ended.isTouch && ended.onPhoto && zoomable()) {
      if (lastTap && event.timeStamp - lastTap.time < taps && distance(lastTap, at) < 28) {
        toggleZoom(at);
        suppressClick = true;
        lastTap = undefined;
      } else lastTap = {...at, time: event.timeStamp};
    } else if (ended.kind === 'pan' && ended.isTouch && event.timeStamp - ended.time < 85) {
      momentum(ended.vx ?? 0, ended.vy ?? 0);
    } else if (ended.kind === 'swipe') {
      const dx = at.x - ended.start.x;
      if (Math.abs(dx) >= 42 && Math.abs(dx) > Math.abs(at.y - ended.start.y)) {
        dioxus.send((dx < 0) !== rtl() ? 1 : -1);
      }
    } else if (ended.kind === 'dismiss' && at.y - ended.start.y >= Math.min(100, rect().height / 4)) {
      dioxus.send(0);
    }
  } else {
    backgroundDown = lastTap = undefined;
  }
  if (dragY) {
    dragY = 0;
    paint();
  }
}

function click(event) {
  const start = backgroundDown;
  backgroundDown = undefined;
  if (protectedTarget(event)) return;
  if (media instanceof HTMLVideoElement && media.contains(event.target)) {
    if (suppressClick) {
      event.preventDefault();
      event.stopPropagation();
    }
    return;
  }
  if (event.detail === 0) {
    if (event.target === stage && zoomable()) toggleZoom(center());
    return;
  }
  if (suppressClick) return;
  if (start && !overMedia(event) && distance(start, point(event)) < slop) dioxus.send(0);
  else if (overMedia(event) && zoomable()) stage.focus({preventScroll: true});
}

function doubleClick(event) {
  if (!suppressClick && zoomable() && overMedia(event) &&
      event.timeStamp - lastTouch > taps && event.sourceCapabilities?.firesTouchEvents !== true) {
    event.preventDefault();
    toggleZoom(point(event));
  }
}

function wheel(event) {
  if (!zoomable() || (!event.ctrlKey && scale === 1)) return;
  event.preventDefault();
  stopMomentum();
  const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? stage.clientHeight : 1;
  if (event.ctrlKey) zoomAt(scale * Math.exp(-event.deltaY * unit * 0.008), point(event));
  else panBy(-event.deltaX * unit, -event.deltaY * unit);
}

function center() {
  const box = rect();
  return {x: box.left + box.width / 2, y: box.top + box.height / 2};
}

const arrowPan = {ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60]};
function keydown(event) {
  if (event.defaultPrevented || event.altKey || event.metaKey || event.ctrlKey ||
      !(event.target instanceof Element) || event.target.closest('video, input, textarea, select, [contenteditable], figcaption') ||
      event.target.closest('dialog') !== dialog) return;
  const key = event.key;
  if (zoomable() && (
    key === '+' || key === '=' || key === '-' || key === '0' ||
    (event.target === stage && (key === 'Enter' || key === ' '))
  )) {
    event.preventDefault();
    if (event.repeat) return;
    if (key === '0') {
      stopMomentum();
      zoomAt(1, center());
    } else toggleZoom(center());
  } else if (scale > 1 && arrowPan[key]) {
    event.preventDefault();
    stopMomentum();
    panBy(...arrowPan[key]);
  } else if (scale === 1 && gallery() && (key === 'ArrowLeft' || key === 'ArrowRight')) {
    event.preventDefault();
    dioxus.send((key === 'ArrowRight') !== rtl() ? 1 : -1);
  }
}

const observe = new MutationObserver(syncMedia);
observe.observe(stage, {childList: true, attributes: true, attributeFilter: ['data-zoom', 'data-media-key']});
const resize = new ResizeObserver(paint);
resize.observe(stage);
const options = {signal: listeners.signal};
dialog.addEventListener('pointerdown', down, options);
dialog.addEventListener('pointermove', move, options);
dialog.addEventListener('pointerup', end, options);
dialog.addEventListener('pointercancel', end, options);
dialog.addEventListener('lostpointercapture', end, options);
dialog.addEventListener('click', click, {...options, capture: true});
dialog.addEventListener('keydown', keydown, options);
stage.addEventListener('dblclick', doubleClick, options);
stage.addEventListener('load', paint, {...options, capture: true});
stage.addEventListener('wheel', wheel, {...options, passive: false});
try {
  syncMedia();
  await dioxus.recv();
} finally {
  listeners.abort();
  observe.disconnect();
  resize.disconnect();
  resetInteraction();
}
