// AlertDialog's touch presentation keeps Dialog in charge of showModal(),
// Escape, and focus return. The native runtime controls only the visual hold.
const id = await dioxus.recv();
const content = document.getElementById(id);
if (!content) return;
const dialog = content.closest('dialog.astryx-alert-dialog');
const view = content.ownerDocument.defaultView;
const narrow = view.matchMedia('(max-width: 640px)');
const coarse = view.matchMedia(TOUCH_QUERY);
const reduced = view.matchMedia('(prefers-reduced-motion: reduce)');
const listeners = new AbortController();
const {signal} = listeners;
const publish = (exit = null) => dioxus.send([!!dialog && coarse.matches, narrow.matches, exit]);
const wantsOpen = () => dialog.dataset.alertOpen === 'true';
let phase = 'hidden';
let panel;
let backdrop;
let timeout;
let lastFocus;
let observer;
let stopTracking;
const stopMotion = () => {
  view.clearTimeout(timeout);
  panel?.cancel();
  backdrop?.cancel();
  panel = backdrop = undefined;
  if (dialog) {
    delete dialog.dataset.alertMotion;
    dialog.style.removeProperty('--_alert-backdrop-from');
  }
};

const play = (isOpening, isFromRest) => {
  const cycle = Number(dialog.dataset.alertCycle);
  const from = isFromRest ? 0 : Number(view.getComputedStyle(dialog).opacity);
  const backdropOpacity = parseFloat(view.getComputedStyle(dialog, '::backdrop').opacity);
  const backdropFrom = isFromRest ? 0 : Number.isFinite(backdropOpacity) ? backdropOpacity : 1;
  const scale = isFromRest
    ? Math.max(1, Math.min(1.2, dialog.ownerDocument.documentElement.clientWidth / dialog.offsetWidth))
    : view.getComputedStyle(dialog).scale;
  stopMotion();
  const timing = readThemeTimingTokens(dialog,
    isOpening ? '--duration-medium-max' : '--duration-exit',
    isOpening ? '--ease-entrance' : '--ease-exit',
    isOpening
      ? {duration: '400ms', milliseconds: 400, easing: 'cubic-bezier(0.24, 1, 0.4, 1)'}
      : {duration: '200ms', milliseconds: 200, easing: 'cubic-bezier(0.3, 0, 0.6, 0.6)'});
  if (reduced.matches) {
    timing.duration = Math.min(timing.duration, 200);
    timing.easing = 'ease-in-out';
  }
  const frames = [{opacity: from}, {opacity: isOpening ? 1 : 0}];
  const panelFrames = reduced.matches ? frames : [
    {...frames[0], scale}, {...frames[1], scale: isOpening ? 1 : scale},
  ];
  const options = {...timing, fill: 'both'};
  phase = isOpening ? 'enter' : 'exit';
  panel = dialog.animate(panelFrames, options);
  try {
    backdrop = dialog.animate([{opacity: backdropFrom}, frames[1]], {...options, pseudoElement: '::backdrop'});
    // Some engines accept the dictionary but ignore its pseudo-element key.
    if (backdrop.effect?.pseudoElement !== '::backdrop') {
      backdrop.cancel();
      backdrop = undefined;
    }
  } catch {
    backdrop = undefined;
  }
  if (!backdrop) {
    dialog.style.setProperty('--_alert-backdrop-from', backdropFrom);
    dialog.dataset.alertMotion = phase;
  }
  const animation = panel;
  const finish = () => {
    if (panel !== animation) return;
    view.clearTimeout(timeout);
    if (isOpening) {
      phase = 'open';
      stopMotion();
    } else if (!wantsOpen()) {
      // Leave the panel transparent and inert until Dialog actually closes.
      publish(cycle);
    }
  };
  animation.finished.then(finish, () => {});
  timeout = view.setTimeout(finish, timing.duration + 100);
};

const sync = () => {
  if (!dialog.open || !coarse.matches) {
    stopTracking();
    stopMotion();
    if (phase === 'exit' && wantsOpen()) lastFocus?.focus({preventScroll: true});
    lastFocus = undefined;
    phase = dialog.open ? 'open' : 'hidden';
    content.inert = false;
    return;
  }
  if (wantsOpen()) {
    if (phase === 'exit' || phase === 'hidden') {
      content.inert = false;
      if (phase === 'exit') lastFocus?.focus({preventScroll: true});
      lastFocus = undefined;
      play(true, phase === 'hidden');
    }
  } else if (phase !== 'exit') {
    const active = dialog.ownerDocument.activeElement;
    lastFocus = content.contains(active) ? active : undefined;
    content.inert = true;
    stopTracking();
    play(false, false);
  }
};

narrow.addEventListener('change', () => publish(), {signal});
coarse.addEventListener('change', () => {
  publish();
  if (dialog) sync();
}, {signal});
publish();
if (dialog) {
  const actions = content.querySelector('.astryx-alert-dialog__actions');
  const owns = event => event.target.closest?.('dialog') === dialog;
  const isEntrance = () => phase === 'enter';
  let blockedPointer;
  let hasLegacyClickTail = false;
  const block = event => { event.preventDefault(); event.stopImmediatePropagation(); };
  // Repeated native Escape requests can become uncancelable. Keep them out of
  // the close watcher while the exit owns presentation, even after inert blurs
  // the focused action. Other layers' keys and entry-time activation stay live.
  view.addEventListener('keydown', event => {
    if (!wantsOpen() && dialog.matches(':modal') && event.key === 'Escape') block(event);
  }, {capture: true, signal});
  // A press blocked here can still emit a click after the animation ends.
  view.addEventListener('pointerdown', event => {
    if (!owns(event) || !dialog.open) return;
    const shouldBlock = !wantsOpen() || (isEntrance() && isActionGroupPointer(event));
    if (event.isPrimary) {
      hasLegacyClickTail = shouldBlock;
      if (shouldBlock || blockedPointer === event.pointerId) {
        blockedPointer = shouldBlock ? event.pointerId : undefined;
      }
    }
    if (shouldBlock) block(event);
  }, {capture: true, signal});
  view.addEventListener('click', event => {
    if (!owns(event) || !dialog.open) return;
    if (!wantsOpen()) {
      block(event);
    } else if (event.detail > 0) {
      // Some browsers report a compatibility MouseEvent without a pointer ID.
      // A new native mouse press clears that fallback; keyboard/AT clicks with
      // no pointer press remain live during entry.
      const isBlockedTail = 'pointerId' in event
        ? event.pointerId === blockedPointer
        : hasLegacyClickTail;
      if (isBlockedTail || (isEntrance() && isActionGroupPointer(event))) block(event);
      if (isBlockedTail) {
        blockedPointer = undefined;
        hasLegacyClickTail = false;
      }
    }
  }, {capture: true, signal});
  stopTracking = trackActionGroup(actions,
    () => coarse.matches && dialog.open && wantsOpen() && !isEntrance(), signal);
  observer = new MutationObserver(records => {
    sync();
    // Moving the keyed actions at the breakpoint can blur a focused button.
    const doc = dialog.ownerDocument;
    if (records.some(record => record.type === 'childList') && dialog.open && wantsOpen()
      && (doc.activeElement === doc.body || doc.activeElement === dialog)) {
      actions.querySelector('[data-autofocus]')?.focus({preventScroll: true});
    }
  });
  observer.observe(dialog, {attributes: true, attributeFilter: ['open', 'data-alert-open', 'data-alert-cycle']});
  observer.observe(actions, {childList: true});
  sync();
}
try {
  await dioxus.recv();
} finally {
  observer?.disconnect();
  listeners.abort();
  stopMotion();
  content.inert = false;
}
