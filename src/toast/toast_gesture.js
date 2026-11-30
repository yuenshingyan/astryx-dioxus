// Adapted from Astryx Toast/useToastGesture.ts. See THIRD_PARTY_NOTICES.md.
function bindToastGesture(card, interactive, signal, {direction, isEnabled, pause, resume, dismiss}) {
  const on = (name, fn, options) => card.addEventListener(name, fn, {...options, signal});
  let gesture = null;
  const swipeStyle = (key, value) => card.style.setProperty(`--_toast-swipe-${key}`, value);
  const reset = () => {
    const previous = gesture;
    gesture = null;
    if (previous?.source === 'pen' && card.hasPointerCapture(previous.pointer)) {
      card.releasePointerCapture(previous.pointer);
    }
    for (const key of ['y', 'opacity', 'scale']) card.style.removeProperty(`--_toast-swipe-${key}`);
    card.style.removeProperty('transition-duration');
    if (previous) resume();
  };
  const begin = (event, point, source, pointer) => {
    if (gesture || !isEnabled()) return false;
    const target = event.target.closest?.(`${interactive},[tabindex],[contenteditable]:not([contenteditable=false])`);
    if (target && card.contains(target)) return false;
    pause();
    gesture = {source, pointer, x: point.clientX, y: point.clientY, time: event.timeStamp,
      direction: direction(), height: Math.max(1, card.getBoundingClientRect().height), hasClaim: false};
    return true;
  };
  const move = (event, point, source, pointer) => {
    if (gesture?.source !== source || gesture.pointer !== pointer) return;
    const dx = Math.abs(point.clientX - gesture.x);
    const dy = (point.clientY - gesture.y) * gesture.direction;
    const absY = Math.abs(dy);
    if (!gesture.hasClaim) {
      if ((dx > 8 && dx > absY) || (dy < -8 && absY > dx * 1.2)) {
        reset();
        return;
      }
      if (dy <= 8 || dy <= dx * 1.2) return;
      // Once the browser has started scrolling, leave that gesture alone.
      if (source === 'touch' && !event.cancelable) {
        reset();
        return;
      }
      gesture.hasClaim = true;
      card.style.transitionDuration = '0s';
    }
    if (event.cancelable) event.preventDefault();
    const travel = Math.max(0, dy);
    const progress = Math.min(1, travel / gesture.height);
    swipeStyle('y', `${travel * gesture.direction}px`);
    swipeStyle('opacity', 1 - progress * .4);
    swipeStyle('scale', 1 - progress * .02);
  };
  const end = (event, point, source, pointer) => {
    if (gesture?.source !== source || gesture.pointer !== pointer) return;
    const {direction, height, y, time, hasClaim} = gesture;
    const travel = Math.max(0, (point.clientY - y) * direction);
    const shouldDismiss = hasClaim && (travel >= Math.max(height * .4, 48)
      || travel / Math.max(1, event.timeStamp - time) > 1.2);
    if (shouldDismiss) {
      swipeStyle('exit-y', `${direction * 120}%`);
      dismiss();
    }
    reset();
  };
  on('pointerdown', event => {
    if (event.pointerType === 'pen' && event.button === 0 && begin(event, event, 'pen', event.pointerId)) {
      card.setPointerCapture(event.pointerId);
    }
  });
  on('pointermove', event => {
    if (event.pointerType === 'pen') move(event, event, 'pen', event.pointerId);
  });
  on('pointerup', event => {
    if (event.pointerType === 'pen') end(event, event, 'pen', event.pointerId);
  });
  for (const name of ['pointercancel', 'lostpointercapture']) on(name, event => {
    if (gesture?.source === 'pen' && gesture.pointer === event.pointerId) reset();
  });
  on('touchstart', event => {
    if (event.touches.length !== 1) { reset(); return; }
    const point = event.touches[0];
    begin(event, point, 'touch', point.identifier);
  }, {passive: true});
  on('touchmove', event => {
    // A second contact outside this card may not have sent us a touchstart.
    // Leave pinch zoom and other multi-touch gestures to the browser.
    if (gesture?.source === 'touch' && event.touches.length !== 1) { reset(); return; }
    for (const point of event.changedTouches) move(event, point, 'touch', point.identifier);
  }, {passive: false});
  on('touchend', event => {
    if (gesture?.source === 'touch' && event.touches.length > 0) { reset(); return; }
    for (const point of event.changedTouches) end(event, point, 'touch', point.identifier);
  });
  on('touchcancel', reset);
  return reset;
}
