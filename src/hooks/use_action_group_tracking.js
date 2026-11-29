// Native adapter for Astryx hooks/useActionGroupTracking: exact action bounds,
// immediate highlight, and a single activation at the release location.
const trackActionGroup = (group, canTrack, signal) => {
  const view = group.ownerDocument.defaultView;
  const listen = (name, handler) => view.addEventListener(name, handler, {capture: true, signal});
  const hit = event => [...group.querySelectorAll('button')].find(button => {
    if (button.matches(':disabled,[aria-disabled="true"]')) return false;
    const {left, right, top, bottom} = button.getBoundingClientRect();
    return event.clientX >= left && event.clientX < right && event.clientY >= top && event.clientY < bottom;
  });
  let pointer;
  let highlighted;
  let tail;
  const paint = next => {
    if (next === highlighted) return;
    highlighted?.removeAttribute('data-astryx-action-highlight');
    highlighted = next;
    highlighted?.setAttribute('data-astryx-action-highlight', '');
  };
  const reset = () => {
    if (pointer !== undefined) {
      tail = {id: pointer, until: view.performance.now() + 500};
      if (group.hasPointerCapture(pointer)) group.releasePointerCapture(pointer);
    }
    pointer = undefined;
    paint(undefined);
  };
  listen('pointerdown', event => {
    if (event.pointerType === 'mouse') tail = undefined;
    if (!canTrack() || !event.isPrimary || event.button !== 0 || !isActionGroupPointer(event)
      || !group.contains(event.target)) return;
    reset();
    pointer = event.pointerId;
    group.setPointerCapture(pointer);
    paint(hit(event));
    event.preventDefault();
    event.stopImmediatePropagation();
  });
  listen('pointermove', event => {
    if (pointer !== undefined && event.pointerId === pointer) paint(hit(event));
  });
  listen('pointerup', event => {
    if (pointer === undefined || event.pointerId !== pointer) return;
    const button = canTrack() ? hit(event) : undefined;
    reset();
    event.preventDefault();
    event.stopImmediatePropagation();
    button?.click();
  });
  for (const name of ['pointercancel', 'lostpointercapture']) {
    listen(name, event => { if (event.pointerId === pointer) reset(); });
  }
  listen('click', event => {
    if (event.detail === 0 || !group.contains(event.target)) return;
    const hasTail = tail && view.performance.now() < tail.until
      && (event.pointerId === tail.id || !('pointerId' in event));
    if (hasTail || (canTrack() && isActionGroupPointer(event))) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  });
  signal.addEventListener('abort', reset, {once: true});
  return reset;
};
const isActionGroupPointer = event => ['touch', 'pen'].includes(event.pointerType)
  || event.sourceCapabilities?.firesTouchEvents === true;
