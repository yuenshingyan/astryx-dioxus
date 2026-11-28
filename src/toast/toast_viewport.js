// Hosted Toast viewport adapter; standalone and demo controllers are separate.
const [id, interactive] = await dioxus.recv();
const viewport = document.getElementById(id);
if (!viewport) return;
const rows = new Map();
const announced = new Set();
const abort = new AbortController();
const announcer = installAnnounce().createAnnouncer();
let returnTarget = null;
let lastFocused = null;
let handoff = null;
const listen = (target, name, fn) => target.addEventListener(name, fn, {signal: abort.signal});
const firstControl = row => [...(row?.querySelectorAll(interactive) ?? [])].find(control =>
  control instanceof HTMLElement && !control.matches(':disabled,[aria-disabled="true"],[tabindex="-1"]'));
const getRows = () => [...viewport.children].filter(row => row.classList.contains('astryx-toast-viewport__row'));
const shown = () => getRows().filter(row => !row.hasAttribute('data-exiting'));
const canHandoff = () => !document.activeElement || document.activeElement === document.body
  || lastFocused === document.activeElement || viewport.contains(document.activeElement);
listen(viewport, 'focusin', event => {
  if (!viewport.contains(event.relatedTarget) && event.relatedTarget instanceof HTMLElement) {
    returnTarget = event.relatedTarget;
  }
  lastFocused = event.target;
});
listen(document, 'keydown', event => {
  if (event.key !== 'F6' || viewport.hidden || viewport.contains(document.activeElement)) return;
  const newest = shown().at(-1);
  if (!newest) return;
  event.preventDefault();
  (firstControl(newest) ?? viewport).focus();
});

function watchRow(row) {
  const card = row.firstElementChild.firstElementChild;
  const controller = new AbortController();
  const on = (target, name, fn, options) => target.addEventListener(name, fn,
    {...options, signal: controller.signal});
  const holds = new Set();
  let id, remaining, started, timer, transitionTimer, isExiting, hasRequested;
  const clearClock = () => {
    clearTimeout(timer);
    timer = null;
  };
  const start = () => {
    if (timer != null || holds.size || !Number.isFinite(remaining) || isExiting || hasRequested) return;
    started = performance.now();
    timer = setTimeout(() => requestDismiss('auto'), remaining);
  };
  const pause = source => {
    holds.add(source);
    if (timer == null) return;
    remaining = Math.max(1000, remaining - (performance.now() - started));
    clearClock();
  };
  const resume = source => {
    holds.delete(source);
    start();
  };
  function requestDismiss(reason) {
    if (hasRequested || isExiting) return;
    hasRequested = true;
    clearClock();
    dioxus.send([Number(id), reason]);
  }
  const settle = () => {
    clearTimeout(transitionTimer);
    if (isExiting) dioxus.send([Number(id), 'exited']);
    else row.dataset.settled = '';
  };
  const scheduleSettle = () => {
    clearTimeout(transitionTimer);
    const duration = getComputedStyle(row).transitionDuration.split(',')[0].trim();
    const ms = parseFloat(duration) * (duration.endsWith('ms') ? 1 : 1000);
    transitionTimer = setTimeout(settle, (ms || 0) + 50);
  };
  on(row, 'transitionend', event => {
    if (event.target === row && event.propertyName === 'grid-template-rows') settle();
  });
  on(card, 'mouseenter', () => pause('pointer'));
  on(card, 'mouseleave', () => resume('pointer'));
  on(card, 'focusin', () => pause('focus'));
  on(card, 'focusout', event => {
    if (!card.contains(event.relatedTarget)) resume('focus');
  });
  on(window, 'blur', () => pause('window'));
  on(window, 'focus', () => resume('window'));
  let gesture = null;
  const swipeStyle = (key, value) => card.style.setProperty(`--_toast-swipe-${key}`, value);
  const resetSwipe = () => {
    gesture = null;
    for (const key of ['y', 'opacity', 'scale']) card.style.removeProperty(`--_toast-swipe-${key}`);
    card.style.removeProperty('transition-duration');
    resume('gesture');
  };
  const beginSwipe = (event, point, source, pointer) => {
    if (gesture || isExiting || event.target.closest(`${interactive},[tabindex],[contenteditable]:not([contenteditable=false])`)) return;
    pause('gesture');
    gesture = {source, pointer, x: point.clientX, y: point.clientY, time: event.timeStamp,
      direction: viewport.dataset.position.startsWith('top') ? -1 : 1,
      height: Math.max(1, card.getBoundingClientRect().height), hasClaim: false, isVertical: false};
  };
  const moveSwipe = (event, point, source, pointer) => {
    if (gesture?.source !== source || gesture.pointer !== pointer) return;
    const dx = Math.abs(point.clientX - gesture.x);
    const dy = (point.clientY - gesture.y) * gesture.direction;
    const absY = Math.abs(dy);
    if (source === 'touch' && !gesture.hasClaim && (dx || absY)) {
      if (dy <= dx) { resetSwipe(); return; }
      gesture.hasClaim = true;
    }
    if (gesture.hasClaim && event.cancelable) event.preventDefault();
    if (!gesture.isVertical) {
      if ((dx > 8 && dx > absY) || (absY > 8 && absY > dx * 1.2 && dy < 0)) {
        resetSwipe();
        return;
      }
      if (absY <= 8 || absY <= dx * 1.2) return;
      gesture.isVertical = true;
      card.style.transitionDuration = '0s';
    }
    if (event.cancelable) event.preventDefault();
    const travel = Math.max(0, dy);
    const progress = Math.min(1, travel / gesture.height);
    swipeStyle('y', `${travel * gesture.direction}px`);
    swipeStyle('opacity', 1 - progress * .4);
    swipeStyle('scale', 1 - progress * .02);
  };
  const endSwipe = (event, point, source, pointer) => {
    if (gesture?.source !== source || gesture.pointer !== pointer) return;
    const {direction, height, y, time, isVertical} = gesture;
    const travel = Math.max(0, (point.clientY - y) * direction);
    const shouldDismiss = isVertical && (travel >= Math.max(height * .4, 48)
      || travel / Math.max(1, event.timeStamp - time) > 1.2);
    if (shouldDismiss) requestDismiss('manual');
    resetSwipe();
    if (shouldDismiss) swipeStyle('exit-y', `${direction * 120}%`);
  };
  on(card, 'pointerdown', event => {
    if (event.pointerType !== 'pen' || event.button !== 0) return;
    beginSwipe(event, event, 'pen', event.pointerId);
    if (gesture?.source === 'pen' && gesture.pointer === event.pointerId) card.setPointerCapture(event.pointerId);
  });
  on(card, 'pointermove', event => moveSwipe(event, event, 'pen', event.pointerId));
  on(card, 'pointerup', event => endSwipe(event, event, 'pen', event.pointerId));
  for (const name of ['pointercancel', 'lostpointercapture']) on(card, name, event => {
    if (gesture?.source === 'pen' && gesture.pointer === event.pointerId) resetSwipe();
  });
  on(card, 'touchstart', event => {
    if (event.touches.length !== 1) { resetSwipe(); return; }
    const point = event.touches[0];
    beginSwipe(event, point, 'touch', point.identifier);
  }, {passive: true});
  on(card, 'touchmove', event => {
    for (const point of event.changedTouches) moveSwipe(event, point, 'touch', point.identifier);
  }, {passive: false});
  on(card, 'touchend', event => {
    for (const point of event.changedTouches) endSwipe(event, point, 'touch', point.identifier);
  });
  on(card, 'touchcancel', resetSwipe);
  return {
    sync() {
      if (id !== row.dataset.toastId) {
        const isFirst = id == null;
        id = row.dataset.toastId;
        hasRequested = false;
        isExiting = false;
        clearClock();
        card.style.removeProperty('--_toast-swipe-exit-y');
        remaining = row.dataset.duration == null ? Infinity : Number(row.dataset.duration);
        for (const [source, held] of [['window', !document.hasFocus()],
          ['pointer', card.matches(':hover')], ['focus', card.contains(document.activeElement)]]) {
          if (held) holds.add(source); else holds.delete(source);
        }
        resetSwipe();
        if (isFirst) scheduleSettle();
        if (!announced.has(id)) {
          const body = card.matches('[data-toast-announcement]') ? card : card.querySelector('[data-toast-announcement]');
          const copy = body?.cloneNode(true);
          copy?.querySelectorAll('button,input,select,textarea,a[href],[role="button"],[role="link"],[tabindex],[contenteditable]:not([contenteditable=false]),svg,[role="img"]').forEach(node => node.remove());
          const text = copy?.textContent.trim();
          if (text) {
            const priority = card.dataset.type === 'error' ? 'assertive' : 'polite';
            announcer.announce(viewport, text, () => row.isConnected && row.dataset.toastId === id && !row.hasAttribute('data-exiting'), priority);
            announced.add(id);
          }
        }
      }
      if (!isExiting && row.hasAttribute('data-exiting')) {
        isExiting = true;
        clearClock();
        if (row.contains(document.activeElement)) {
          const ordered = getRows();
          const index = ordered.indexOf(row);
          handoff = {row, candidates: [...ordered.slice(index + 1), ...ordered.slice(0, index).reverse()]};
        }
        scheduleSettle();
      }
    },
    dispose() {
      controller.abort();
      clearClock();
      clearTimeout(transitionTimer);
    },
  };
}

const sync = () => {
  if (!viewport.hidden && viewport.hasAttribute('popover') && typeof viewport.showPopover === 'function'
      && !viewport.matches(':popover-open')) viewport.showPopover();
  const current = getRows();
  for (const [row, controller] of rows) {
    if (current.includes(row)) continue;
    controller.dispose();
    rows.delete(row);
  }
  if (handoff && !rows.has(handoff.row)) {
    if (canHandoff()) {
      const target = handoff.candidates.filter(row => row.isConnected && !row.hasAttribute('data-exiting'))
        .concat(shown().reverse()).map(firstControl).find(Boolean);
      (target ?? (returnTarget?.isConnected ? returnTarget : viewport)).focus({preventScroll: true});
    }
    handoff = null;
  }
  for (const row of current) {
    if (!rows.has(row)) rows.set(row, watchRow(row));
    rows.get(row).sync();
  }
  if (viewport.hidden && viewport.hasAttribute('popover') && typeof viewport.hidePopover === 'function'
      && viewport.matches(':popover-open')) viewport.hidePopover();
};
const observer = new MutationObserver(sync);
observer.observe(viewport, {childList: true, subtree: true, attributes: true,
  attributeFilter: ['data-toast-id', 'data-exiting', 'data-duration', 'hidden', 'popover']});
announcer.prepare(viewport);
announcer.prepare(viewport, 'assertive');
try {
  sync();
  await dioxus.recv();
} finally {
  observer.disconnect();
  abort.abort();
  announcer.dispose();
  for (const controller of rows.values()) controller.dispose();
}
