function prepareSheetPanel(sheet, signal) {
  const {host, panel, body, content, doc, view} = sheet;
  const viewport = view.visualViewport;
  const focus = target => target?.focus({preventScroll: true});
  const owns = node => {
    if (node?.closest('dialog') !== host) return false;
    const popover = node.closest('[popover]');
    return !popover || !body.contains(popover);
  };
  sheet.ownsFocus = owns;
  const nativeTabStop = 'a[href], button, input:not([type=hidden]), select, textarea, iframe, summary, [tabindex], [contenteditable=true], audio[controls], video[controls]';
  let entryTimer = 0;
  let restoreTabStop;
  let keyboardFrame = 0;
  let keyboardFocus;

  const updateOverflow = () => {
    if (!sheet.presentation || sheet.isExiting) return;
    body.tabIndex = body.scrollHeight > body.clientHeight + 1 ? 0 : -1;
  };
  const firstStop = () => [...content.querySelectorAll(nativeTabStop)].find(node =>
    owns(node) && !node.matches(':disabled') && !node.closest('[inert],[hidden]') &&
    node.tabIndex >= 0 && node.getClientRects().length && view.getComputedStyle(node).visibility === 'visible');
  const mayDelegate = node => node?.matches('a[href],button') && !node.closest(
    '[aria-haspopup],[aria-activedescendant],[role=menu],[role=listbox],[role=grid],[role=tree],[role=tablist],[role=toolbar],[role=combobox]'
  ) && ![...content.querySelectorAll('*')].some(scroller => {
    if (!owns(scroller) || !(scroller.compareDocumentPosition(node) & view.Node.DOCUMENT_POSITION_FOLLOWING)) return false;
    if (scroller.matches('[data-scroll-viewport],.astryx-scrollable-area')) return true;
    const {overflowX, overflowY} = view.getComputedStyle(scroller);
    return (/auto|scroll/.test(overflowY) && scroller.scrollHeight > scroller.clientHeight + 1) ||
      (/auto|scroll/.test(overflowX) && scroller.scrollWidth > scroller.clientWidth + 1);
  });
  const clearEntry = () => { view.clearTimeout(entryTimer); entryTimer = 0; };
  const tab = event => {
    clearEntry();
    if (event.defaultPrevented || event.key !== 'Tab' || body.tabIndex !== 0) return;
    const first = firstStop();
    if (!mayDelegate(first)) return;
    if (!event.shiftKey) entryTimer = view.setTimeout(clearEntry);
    else if (event.target === first) {
      body.tabIndex = -1;
      restoreTabStop?.();
      const timer = view.setTimeout(updateOverflow);
      restoreTabStop = () => view.clearTimeout(timer);
    }
  };
  host.addEventListener('keydown', event => { if (owns(event.target)) tab(event); }, {signal});
  // Tab can enter a nonmodal sheet from the page or a modal from the browser chrome.
  doc.addEventListener('keydown', event => { if (!owns(event.target) && sheet.canInteract()) tab(event); }, {signal});
  doc.addEventListener('pointerdown', clearEntry, {signal});
  body.addEventListener('focus', () => {
    const wasTabEntry = entryTimer !== 0;
    clearEntry();
    if (wasTabEntry && body.tabIndex === 0) {
      const first = firstStop();
      if (mayDelegate(first)) focus(first);
    }
  }, {signal});

  const editable = node => owns(node) && node.matches(
    'textarea:not([readonly]),[contenteditable=true],input:not([readonly]):is(:not([type]),[type=text],[type=search],[type=password],[type=email],[type=url],[type=tel],[type=number])'
  );
  const syncKeyboard = () => {
    keyboardFrame = 0;
    if (!viewport || !sheet.presentation || sheet.isExiting || host.dataset.height !== 'tall' ||
        !sheet.gestures.isExpanded() || !sheet.canInteract() || viewport.scale !== 1) {
      body.style.removeProperty('--_sheet-keyboard');
      keyboardFocus = undefined;
      return;
    }
    const overlap = Math.max(0, view.innerHeight - viewport.height - viewport.offsetTop);
    if (editable(doc.activeElement)) keyboardFocus = doc.activeElement;
    else if (!overlap || !keyboardFocus?.isConnected) keyboardFocus = undefined;
    if (!keyboardFocus || view.innerHeight - viewport.height < 80) {
      body.style.removeProperty('--_sheet-keyboard');
      return;
    }
    body.style.setProperty('--_sheet-keyboard', `${overlap}px`);
    const rect = keyboardFocus.getBoundingClientRect();
    const bounds = body.getBoundingClientRect();
    const upper = Math.max(sheet.handle.getBoundingClientRect().bottom, viewport.offsetTop) + 12;
    const lower = Math.min(bounds.bottom, viewport.height + viewport.offsetTop) - 12;
    if (lower <= upper) return;
    // For a field taller than the remaining viewport, reveal its start instead of oscillating.
    if (rect.height > lower - upper && doc.activeElement === keyboardFocus) body.scrollTop += rect.top - upper;
    else if (rect.bottom > lower) body.scrollTop += rect.bottom - lower;
    else if (doc.activeElement === keyboardFocus && rect.top < upper) body.scrollTop -= upper - rect.top;
  };
  sheet.updateKeyboard = () => {
    if (!keyboardFrame) keyboardFrame = view.requestAnimationFrame(syncKeyboard);
  };
  sheet.gestures = createSheetGestures(sheet, signal);
  sheet.focusInitial = () => {
    clearEntry();
    for (const preferred of content.querySelectorAll('[data-autofocus]')) {
      if (!owns(preferred) || preferred.matches(':disabled') || preferred.closest('[inert],[hidden]') || !preferred.getClientRects().length) continue;
      focus(preferred);
      if (doc.activeElement === preferred) break;
    }
    sheet.updateKeyboard();
  };
  sheet.measure = () => {
    sheet.gestures.measure();
    updateOverflow();
  };
  const resize = new view.ResizeObserver(sheet.measure);
  resize.observe(body);
  resize.observe(content);
  view.addEventListener('resize', sheet.measure, {signal});
  viewport?.addEventListener('resize', sheet.updateKeyboard, {signal});
  viewport?.addEventListener('scroll', sheet.updateKeyboard, {signal});
  host.addEventListener('focusin', sheet.updateKeyboard, {signal});
  host.addEventListener('focusout', sheet.updateKeyboard, {signal});
  signal.addEventListener('abort', () => {
    resize.disconnect();
    view.cancelAnimationFrame(keyboardFrame);
    clearEntry();
    restoreTabStop?.();
  }, {once: true});
}
