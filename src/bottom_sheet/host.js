const [sheetId, wasInitiallyRequested] = await dioxus.recv();
const host = document.querySelector(`[data-astryx-sheet="${CSS.escape(sheetId)}"]`);
if (!host) return;
const doc = host.ownerDocument;
const view = doc.defaultView;
const panel = host.firstElementChild;
const [handle, body] = panel.children;
const content = body.firstElementChild;
const registry = getSheetRegistry(doc);
const events = new view.AbortController();
const {signal} = events;
let motion;
let closeWatcher;
let beganOutside = false;
const sheet = {
  host, panel, handle, body, content, doc, view, wasInitiallyRequested,
  presentation: null,
  scrimOpacity: 1,
  reducedMotion: () => view.matchMedia('(prefers-reduced-motion: reduce)').matches,
  duration() {
    const value = view.getComputedStyle(panel).getPropertyValue('--duration-medium').trim();
    return (parseFloat(value) || 0) * (value.endsWith('ms') ? 1 : 1000);
  },
  canInteract: () => registry.canInteract(sheet),
  hasDrag: () => sheet.allowsSwipeClose() || host.dataset.snapPoints.length > 0,
  allowsSwipeClose: () => host.dataset.purpose === 'info',
  requestClose() {
    if (sheet.canInteract() && host.dataset.open === 'true') dioxus.send(true);
  },
  updateStack: registry.syncStack,
  updateCloseWatcher() {
    const canWatch = typeof view.CloseWatcher === 'function' && sheet.presentation === 'nonmodal' &&
      registry.isTopNonmodal(sheet) && sheet.ownsFocus(doc.activeElement);
    if (canWatch && !closeWatcher) {
      closeWatcher = new view.CloseWatcher();
      closeWatcher.addEventListener('cancel', event => event.preventDefault());
      closeWatcher.addEventListener('close', () => { closeWatcher = undefined; });
      // Keep requests controlled even if the browser makes a close request noncancelable.
      closeWatcher.addEventListener('cancel', () => {
        if (host.dataset.purpose !== 'required' && sheet.ownsFocus(doc.activeElement)) sheet.requestClose();
      });
    } else if (!canWatch && closeWatcher) {
      closeWatcher.destroy();
      closeWatcher = undefined;
    }
  },
  show(mode) {
    if (sheet.presentation === mode && (host.open || (typeof host.showPopover === 'function' && host.matches(':popover-open')))) return false;
    if (sheet.presentation) sheet.hide();
    sheet.presentation = mode;
    if (mode === 'modal') {
      // The registry owns focus return. Don't let native close() replay every
      // intermediate opener when multiple sheets close in one update.
      if (doc.activeElement !== doc.body) doc.activeElement?.blur?.();
      host.showModal();
      registry.markModal(host);
    } else if (mode === 'nonmodal' && typeof host.showPopover === 'function') {
      host.setAttribute('popover', 'manual');
      host.showPopover();
    } else {
      const active = doc.activeElement;
      host.show();
      if (mode === 'blocked' && doc.activeElement !== active) active?.focus?.({preventScroll: true});
    }
    sheet.measure();
    if (mode !== 'blocked') {
      sheet.focusInitial();
      // Manual popovers do not run the dialog's native focusing steps.
      if (mode === 'nonmodal' && !host.contains(doc.activeElement)) panel.focus({preventScroll: true});
    }
    sheet.hasPresented = true;
    return true;
  },
  enter() {
    if (sheet.reducedMotion()) return;
    motion = panel.animate([{transform: 'translateY(100%)'}, {transform: 'none'}],
      {duration: sheet.duration(), easing: 'ease-out'});
  },
  hide() {
    motion?.cancel();
    motion = undefined;
    sheet.presentation = null;
    sheet.updateCloseWatcher();
    const active = doc.activeElement;
    if (host.open) host.close();
    registry.forgetModal(host);
    if (typeof host.hidePopover === 'function' && host.matches(':popover-open')) host.hidePopover();
    if (active !== doc.body && !host.contains(active) && active?.isConnected && doc.activeElement !== active) {
      active.focus({preventScroll: true});
    }
    host.removeAttribute('popover');
    host.removeAttribute('data-sheet-exiting');
    panel.inert = false;
    host.removeAttribute('aria-hidden');
    sheet.isExiting = false;
    sheet.gestures.reset();
    sheet.updateKeyboard();
  },
  startExit(keyframes, duration) {
    motion?.cancel();
    sheet.isExiting = true;
    host.setAttribute('data-sheet-exiting', '');
    panel.inert = true;
    host.setAttribute('aria-hidden', 'true');
    sheet.updateCloseWatcher();
    motion = panel.animate(keyframes, {duration, fill: 'forwards'});
    motion.onfinish = () => { sheet.hide(); registry.schedule(); };
  },
  exitCovered() {
    const reduced = sheet.reducedMotion();
    sheet.startExit([{transform: 'none', opacity: 1}, {transform: reduced ? 'none' : 'translateY(100%)', opacity: 0}],
      reduced ? Math.min(120, sheet.duration()) : sheet.duration());
  },
  exitTo(next) {
    if (next.presentation === 'blocked') { sheet.hide(); return; }
    motion?.cancel();
    const difference = Math.max(0, next.panel.getBoundingClientRect().top - panel.getBoundingClientRect().top);
    const reduced = sheet.reducedMotion();
    const alignment = reduced ? 0 : difference;
    const duration = sheet.duration();
    sheet.startExit([
      {transform: 'none', opacity: 1, offset: 0},
      {transform: `translateY(${alignment}px)`, opacity: 1, offset: reduced ? 0 : 0.7},
      {transform: `translateY(${alignment}px)`, opacity: 0, offset: 1},
    ], reduced ? Math.min(120, duration) : duration * 1.43);
  },
};
prepareSheetPanel(sheet, signal);
for (const type of ['focusin', 'focusout']) host.addEventListener(type, registry.schedule, {signal});

host.addEventListener('cancel', event => {
  event.preventDefault();
  if (host.dataset.purpose !== 'required') sheet.requestClose();
}, {signal});
host.addEventListener('close', () => {
  if (sheet.presentation && !host.open) registry.schedule();
}, {signal});
const outside = event => {
  if (event.target !== host) return false;
  const {top, right, bottom, left} = panel.getBoundingClientRect();
  return event.clientY < top || event.clientY >= bottom || event.clientX < left || event.clientX >= right;
};
host.addEventListener('pointerdown', event => {
  beganOutside = event.button === 0 && outside(event);
}, {signal});
host.addEventListener('click', event => {
  if (beganOutside && outside(event) && sheet.presentation === 'modal' && host.dataset.purpose === 'info') sheet.requestClose();
  beganOutside = false;
}, {signal});
doc.addEventListener('keydown', event => {
  if (event.defaultPrevented || event.isComposing || event.key !== 'Escape' ||
      sheet.presentation !== 'nonmodal' || !registry.isTopNonmodal(sheet) || !sheet.ownsFocus(event.target)) return;
  event.preventDefault();
  if (host.dataset.purpose !== 'required') sheet.requestClose();
}, {signal});

registry.add(sheet);
try {
  await dioxus.recv();
} finally {
  registry.remove(sheet);
  events.abort();
}
