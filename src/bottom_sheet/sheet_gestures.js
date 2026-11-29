function createSheetGestures(sheet, signal) {
  const {host, panel, handle, body, doc, view} = sheet;
  let stop = null;
  let fullHeight = 0;
  let stops = [];
  let drag;
  let touch;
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
    if (drag?.source === 'handle' && handle.hasPointerCapture(drag.id)) handle.releasePointerCapture(drag.id);
    drag = undefined;
    touch = undefined;
    stop = null;
    panel.style.removeProperty('--_sheet-detent');
    panel.style.translate = '';
    sheet.scrimOpacity = 1;
  };

  const begin = (source, id, y, time) => {
    if (drag || !sheet.canInteract() || !sheet.hasDrag()) return false;
    measure();
    if (!fullHeight) return false;
    settleMotion?.cancel();
    const height = shownHeight();
    drag = {source, id, start: y, last: y, time, velocity: 0, height, visible: height};
    return true;
  };
  const move = (y, time) => {
    if (time > drag.time) drag.velocity = (y - drag.last) / (time - drag.time);
    drag.time = time;
    drag.last = y;
    const minimum = sheet.allowsSwipeClose() ? 0 : stops.at(-1).height;
    drag.visible = Math.max(minimum, Math.min(fullHeight, drag.height + drag.start - y));
    // Grow below the viewport when expanding so the panel never floats off the bottom.
    const layoutHeight = stop !== null && !isPeek(drag.height) && drag.visible <= drag.height
      ? drag.height : fullHeight;
    panel.style.setProperty('--_sheet-detent', `${layoutHeight}px`);
    panel.style.translate = `0 ${layoutHeight - drag.visible}px`;
    updateScrim(drag.visible);
    sheet.updateKeyboard();
  };
  const end = (commit, time) => {
    const gesture = drag;
    drag = undefined;
    if (gesture.source === 'handle' && handle.hasPointerCapture(gesture.id)) handle.releasePointerCapture(gesture.id);
    const from = panel.getBoundingClientRect().top;
    const candidates = sheet.allowsSwipeClose() ? [...stops, {stop: 'close', height: 0}] : stops;
    let next = {stop, height: gesture.height};
    if (commit && sheet.canInteract()) {
      const velocity = time - gesture.time < 100 ? gesture.velocity : 0;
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

  handle.addEventListener('pointerdown', event => {
    if (event.isPrimary && event.button === 0 && begin('handle', event.pointerId, event.clientY, event.timeStamp)) {
      handle.setPointerCapture(event.pointerId);
    }
  }, {signal});
  const ownsPointer = event => drag?.source === 'handle' && drag.id === event.pointerId;
  handle.addEventListener('pointermove', event => {
    if (ownsPointer(event)) move(event.clientY, event.timeStamp);
  }, {signal});
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    handle.addEventListener(type, event => {
      if (ownsPointer(event)) end(type === 'pointerup', event.timeStamp);
    }, {signal});
  }

  const canScroll = (nodes, down) => nodes.some(node => down ? node.scrollTop > 1 :
    node.scrollTop + node.clientHeight < node.scrollHeight - 1);
  const changedTouch = event => [...event.changedTouches].find(point => point.identifier === touch?.id);
  doc.addEventListener('touchstart', event => {
    if (event.touches.length > 1) {
      touch = undefined;
      if (drag) end(false, event.timeStamp);
    }
  }, {capture: true, passive: true, signal});
  body.addEventListener('touchstart', event => {
    const target = event.target;
    const nestedLayer = target.closest('[popover]');
    if (event.touches.length !== 1 || !sheet.canInteract() || !sheet.hasDrag() ||
        target.closest('dialog') !== host || (nestedLayer && body.contains(nestedLayer)) ||
        target.closest('input, select, textarea, [contenteditable]')) return;
    const point = event.changedTouches[0];
    const scrollers = [body];
    for (let node = target; node !== body; node = node.parentElement) {
      if (node.scrollHeight > node.clientHeight && /auto|scroll/.test(view.getComputedStyle(node).overflowY)) scrollers.push(node);
    }
    touch = {id: point.identifier, x: point.clientX, y: point.clientY, scrollers, edge: null};
  }, {passive: true, signal});
  body.addEventListener('touchmove', event => {
    const point = changedTouch(event);
    if (!point || !sheet.canInteract()) return;
    if (drag?.source === 'body') {
      // A native pan that reached its edge can reverse back into content scrolling.
      if (touch.edge && (point.clientY - touch.edge.y) * touch.edge.direction <= 0) {
        end(false, event.timeStamp);
        touch.edge = null;
        return;
      }
      if (event.cancelable) event.preventDefault();
      move(point.clientY, event.timeStamp);
      return;
    }
    const delta = point.clientY - touch.y;
    const sideways = Math.abs(point.clientX - touch.x);
    if (sideways >= 8 && sideways >= Math.abs(delta)) { touch = undefined; return; }
    const down = delta > 0;
    const direction = down ? 1 : -1;
    const canTravel = down ? sheet.allowsSwipeClose() || shownHeight() > stops.at(-1).height : stop !== null;
    if (!delta || !canTravel || canScroll(touch.scrollers, down)) {
      touch.edge = null;
    } else if (event.cancelable) {
      // Claim an edge pull before the browser commits it to native scrolling.
      if (Math.abs(delta) >= 4) event.preventDefault();
      if (Math.abs(delta) >= 8 && begin('body', touch.id, touch.y, event.timeStamp)) move(point.clientY, event.timeStamp);
    } else {
      // Once native scrolling owns the gesture, use only travel past the edge.
      if (touch.edge?.direction !== direction) touch.edge = {direction, y: point.clientY};
      if ((point.clientY - touch.edge.y) * direction >= 8 && begin('body', touch.id, touch.edge.y, event.timeStamp)) {
        move(point.clientY, event.timeStamp);
      }
    }
  }, {passive: false, signal});
  for (const type of ['touchend', 'touchcancel']) {
    body.addEventListener(type, event => {
      if (!changedTouch(event)) return;
      touch = undefined;
      if (drag?.source === 'body') end(type === 'touchend', event.timeStamp);
    }, {passive: true, signal});
  }
  return {measure, reset, isExpanded: () => stop === null && (!drag || drag.visible === fullHeight)};
}
