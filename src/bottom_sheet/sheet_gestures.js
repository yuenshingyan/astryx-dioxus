function createSheetGestures(sheet, signal) {
  const {host, panel, handle, view} = sheet;
  let stop = null;
  let fullHeight = 0;
  let stops = [];
  let drag;
  let settleMotion;

  const shownHeight = () => stops.find(point => point.stop === stop)?.height ?? fullHeight;
  const isPeek = height => height <= fullHeight / 4;
  const updateScrim = height => {
    const working = stops.filter(point => !isPeek(point.height)).at(-1)?.height ?? fullHeight;
    const peek = stops.filter(point => isPeek(point.height)).at(-1)?.height;
    const progress = Math.min(1, Math.max(0, (working - height) / (working - (peek ?? 0))));
    sheet.scrimOpacity = 1 - progress * (peek ? 0.7 : 1);
    sheet.updateStack();
  };
  const render = () => {
    const height = shownHeight();
    const isSlide = stop !== null && isPeek(height);
    panel.style.setProperty('--_sheet-detent', stop === null ? '' : `${isSlide ? fullHeight : height}px`);
    panel.style.translate = isSlide ? `0 ${fullHeight - height}px` : '';
    updateScrim(height);
    sheet.updateKeyboard();
  };

  const measure = () => {
    if (!sheet.presentation || drag || sheet.isExiting) return;
    // When collapsed, remeasure against the unsnapped CSS budget before paint.
    panel.style.removeProperty('--_sheet-detent');
    fullHeight = panel.offsetHeight;
    if (!fullHeight) return;
    const viewport = view.innerHeight;
    const candidates = host.dataset.snapPoints.split(' ').filter(Boolean).map(value => ({
      stop: value, height: parseFloat(value) * (value.endsWith('%') ? viewport / 100 : 1),
    })).sort((a, b) => b.height - a.height);
    stops = [{stop: null, height: fullHeight}];
    for (const point of candidates) {
      if (stops.at(-1).height - point.height >= 48) stops.push(point);
    }
    if (!stops.some(point => point.stop === stop)) stop = null;
    render();
  };

  const reset = () => {
    settleMotion?.cancel();
    if (drag && handle.hasPointerCapture(drag.id)) handle.releasePointerCapture(drag.id);
    drag = undefined;
    stop = null;
    panel.style.removeProperty('--_sheet-detent');
    panel.style.translate = '';
    sheet.scrimOpacity = 1;
  };

  const down = event => {
    if (!event.isPrimary || event.button !== 0 || !sheet.canInteract() || !sheet.hasDrag()) return;
    measure();
    if (!fullHeight) return;
    settleMotion?.cancel();
    const height = shownHeight();
    drag = {id: event.pointerId, start: event.clientY, last: event.clientY,
      time: event.timeStamp, velocity: 0, height, visible: height};
    handle.setPointerCapture(event.pointerId);
  };
  const move = event => {
    if (!drag || drag.id !== event.pointerId) return;
    if (event.timeStamp > drag.time) drag.velocity = (event.clientY - drag.last) / (event.timeStamp - drag.time);
    drag.time = event.timeStamp;
    drag.last = event.clientY;
    const minimum = sheet.allowsSwipeClose() ? 0 : stops.at(-1).height;
    drag.visible = Math.max(minimum, Math.min(fullHeight, drag.height + drag.start - event.clientY));
    const layoutHeight = stop !== null && !isPeek(drag.height) ? drag.height : fullHeight;
    panel.style.translate = `0 ${layoutHeight - drag.visible}px`;
    updateScrim(drag.visible);
    sheet.updateKeyboard();
  };
  const end = event => {
    if (!drag || drag.id !== event.pointerId) return;
    const gesture = drag;
    drag = undefined;
    if (handle.hasPointerCapture(event.pointerId)) handle.releasePointerCapture(event.pointerId);
    const from = panel.getBoundingClientRect().top;
    const candidates = sheet.allowsSwipeClose() ? [...stops, {stop: 'close', height: 0}] : stops;
    let next = {stop, height: gesture.height};
    if (event.type === 'pointerup' && sheet.canInteract()) {
      const velocity = event.timeStamp - gesture.time < 100 ? gesture.velocity : 0;
      if (Math.abs(velocity) > 1 && Math.abs(gesture.visible - gesture.height) > 6) {
        next = velocity > 0
          ? candidates.find(point => point.height < gesture.height) ?? next
          : candidates.findLast(point => point.height > gesture.height) ?? next;
      } else {
        next = candidates.reduce((best, point) =>
          Math.abs(point.height - gesture.visible) < Math.abs(best.height - gesture.visible) ? point : best, next);
      }
    }
    if (next.stop === 'close') sheet.requestClose();
    else stop = next.stop;
    render();
    const delta = from - panel.getBoundingClientRect().top;
    if (delta && !sheet.reducedMotion()) {
      settleMotion = panel.animate([{transform: `translateY(${delta}px)`}, {transform: 'none'}],
        {duration: sheet.duration(), easing: 'ease-out'});
    }
  };

  handle.addEventListener('pointerdown', down, {signal});
  handle.addEventListener('pointermove', move, {signal});
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    handle.addEventListener(type, end, {signal});
  }
  return {measure, reset, isExpanded: () => stop === null && (!drag || drag.visible === fullHeight)};
}
