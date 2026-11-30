// Adapted from Astryx useScrollLock and its page hold. See docs/use-scroll-lock-port.md.
function guardScrollLockTouches(doc) {
  const view = doc.defaultView;
  const pointer = view.matchMedia('(pointer: coarse)');
  let isListening = false;
  let touch;

  function start(event) {
    if (event.touches.length !== 1) return;
    const finger = event.touches[0];
    touch = {
      id: finger.identifier,
      x: finger.clientX,
      y: finger.clientY,
      origin: event.composedPath()[0] ?? event.target,
    };
  }

  function end(event) {
    if (touch && !Array.from(event.touches).some(finger => finger.identifier === touch.id)) {
      touch = undefined;
    }
  }

  function move(event) {
    if (!touch || event.touches.length !== 1 || (view.visualViewport?.scale ?? 1) > 1) return;
    const finger = event.touches[0];
    if (finger.identifier !== touch.id) return;
    if (touch.blocksPan === undefined) {
      const dx = finger.clientX - touch.x;
      const dy = finger.clientY - touch.y;
      // Decide once, after a little slop but before Safari commits to a scroll.
      if (Math.max(Math.abs(dx), Math.abs(dy)) < 5) return;
      touch.blocksPan = !isPanAbsorbedBeforePage(doc, touch.origin, dx, dy);
    }
    if (touch.blocksPan && event.cancelable) event.preventDefault();
  }

  function stop() {
    if (!isListening) return;
    view.removeEventListener('touchstart', start, true);
    view.removeEventListener('touchend', end, true);
    view.removeEventListener('touchcancel', end, true);
    view.removeEventListener('touchmove', move, true);
    isListening = false;
    touch = undefined;
  }

  function sync() {
    if (!pointer.matches) {
      stop();
    } else if (!isListening) {
      const options = {capture: true, passive: true};
      view.addEventListener('touchstart', start, options);
      view.addEventListener('touchend', end, options);
      view.addEventListener('touchcancel', end, options);
      // WebKit needs a blocking listener registered before the first touch.
      view.addEventListener('touchmove', move, {...options, passive: false});
      isListening = true;
    }
  }

  if (pointer.addEventListener) pointer.addEventListener('change', sync);
  else pointer.addListener(sync);
  sync();
  return () => {
    if (pointer.removeEventListener) pointer.removeEventListener('change', sync);
    else pointer.removeListener(sync);
    stop();
  };
}

// Every eval (including from another Dioxus root) shares the same document hold.
const lockKey = Symbol.for('astryx.use-scroll-lock.v1');
let lock = document[lockKey];
if (!lock) {
  const settleGutter = prepareScrollbarGutter(document);
  const releaseStyles = holdRootScrollStyles(document);
  const releaseGutter = settleGutter();
  const releaseTouches = guardScrollLockTouches(document);
  lock = document[lockKey] = {count: 0, releaseStyles, releaseGutter, releaseTouches};
}
lock.count += 1;
try {
  await dioxus.recv();
} finally {
  lock.count -= 1;
  if (lock.count === 0) {
    lock.releaseTouches();
    lock.releaseStyles();
    lock.releaseGutter();
    delete document[lockKey];
  }
}
