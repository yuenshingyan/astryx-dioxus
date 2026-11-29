function prepareSheetPanel(sheet, signal) {
  const {host, panel, body, content, doc, view} = sheet;
  const viewport = view.visualViewport;
  const focus = target => target?.focus({preventScroll: true});
  const owns = node => node?.closest('dialog') === host;
  const nativeTabStop = 'a[href], button, input:not([type=hidden]), select, textarea, iframe, summary, [tabindex], [contenteditable=true], audio[controls], video[controls]';
  let entry = 0;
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
    '[aria-haspopup],[aria-activedescendant],[role=menu],[role=listbox],[role=grid],[role=tree],[role=tablist],[role=toolbar],[role=combobox],[data-scroll-viewport],.astryx-scrollable-area'
  ) && ![...content.querySelectorAll('[data-scroll-viewport],.astryx-scrollable-area')].some(scroller =>
    owns(scroller) && !!(scroller.compareDocumentPosition(node) & view.Node.DOCUMENT_POSITION_FOLLOWING));

  const tab = event => {
    entry = 0;
    if (event.key !== 'Tab' || body.tabIndex !== 0) return;
    const first = firstStop();
    if (!mayDelegate(first)) return;
    if (!event.shiftKey) entry = 1;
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
  doc.addEventListener('pointerdown', () => { entry = 0; }, {signal});
  body.addEventListener('focus', () => {
    if (entry && body.tabIndex === 0) {
      const first = firstStop();
      if (mayDelegate(first)) focus(first);
    }
    entry = 0;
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
    const lower = Math.min(body.getBoundingClientRect().bottom, viewport.height + viewport.offsetTop) - 12;
    if (rect.bottom > lower) body.scrollTop += rect.bottom - lower;
    else if (doc.activeElement === keyboardFocus && rect.top < viewport.offsetTop + 12) {
      body.scrollTop -= viewport.offsetTop + 12 - rect.top;
    }
  };
  sheet.updateKeyboard = () => {
    if (!keyboardFrame) keyboardFrame = view.requestAnimationFrame(syncKeyboard);
  };
  sheet.gestures = createSheetGestures(sheet, signal);
  sheet.focusInitial = () => {
    entry = 0;
    const preferred = [...content.querySelectorAll('[data-autofocus]')].find(node =>
      owns(node) && !node.matches(':disabled') && node.getClientRects().length);
    if (preferred) focus(preferred);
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
    restoreTabStop?.();
  }, {once: true});
}
