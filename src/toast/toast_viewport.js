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
const openModals = () => [...document.querySelectorAll('dialog[open]')].filter(dialog => dialog.matches(':modal'));
const activeModal = modals =>
  document.activeElement?.closest('dialog:modal') ?? (modals.length === 1 ? modals[0] : null);
const announcementSource = () => {
  if (!viewport.hasAttribute('popover')) return viewport;
  const modals = openModals();
  // The shared writer rechecks eligibility before writing; never infer modal order from the DOM.
  return modals.length ? activeModal(modals) : viewport;
};
const prepareAnnouncements = () => {
  const source = announcementSource();
  if (!source) return;
  announcer.prepare(source);
  announcer.prepare(source, 'assertive');
};
listen(viewport, 'focusin', event => {
  if (!viewport.contains(event.relatedTarget) && event.relatedTarget instanceof HTMLElement) {
    returnTarget = event.relatedTarget;
  }
  lastFocused = event.target;
});
listen(document, 'keydown', event => {
  if (event.key !== 'F6' || viewport.hidden || viewport.contains(document.activeElement)) return;
  const newest = shown().at(-1);
  const modals = openModals();
  if (!newest || (modals.length && !activeModal(modals)?.contains(viewport))) return;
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
    if (!card.contains(document.activeElement)) holds.delete('focus');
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
  const resetSwipe = bindToastGesture(card, interactive, controller.signal, {
    direction: () => viewport.dataset.position.startsWith('top') ? -1 : 1,
    isEnabled: () => !isExiting && !hasRequested,
    pause: () => pause('gesture'),
    resume: () => resume('gesture'),
    dismiss: () => requestDismiss('manual'),
  });
  const announce = () => {
    if (announced.has(id) || row.hasAttribute('data-exiting')) return;
    const source = announcementSource();
    if (!source) return;
    const hasCustomContent = card.matches('[data-toast-announcement]');
    const body = hasCustomContent ? card : card.querySelector('[data-toast-announcement]');
    const copy = body?.cloneNode(true);
    if (hasCustomContent) {
      copy.querySelectorAll('button,input,select,textarea,a[href],[role="button"],[role="link"],[tabindex],[contenteditable]:not([contenteditable=false]),svg,[role="img"]').forEach(node => node.remove());
    }
    const text = copy?.textContent.trim();
    if (!text) return;
    const notification = id;
    const priority = card.dataset.type === 'error' ? 'assertive' : 'polite';
    announcer.announce(source, text, () => row.isConnected && row.dataset.toastId === notification
      && !row.hasAttribute('data-exiting'), priority);
    announced.add(notification);
  };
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
        start();
      }
      announce();
      if (!isExiting && row.hasAttribute('data-exiting')) {
        isExiting = true;
        resetSwipe();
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
// Keep the visual popover above a dialog that opens after the first toast.
// The live writer can use the active dialog without moving renderer-owned rows.
let lastModal = activeModal(openModals());
const modalObserver = new MutationObserver(records => {
  if (!viewport.hasAttribute('popover') || !records.some(({target}) => target.matches('dialog'))) return;
  const modal = activeModal(openModals());
  if (modal === lastModal) return;
  lastModal = modal;
  prepareAnnouncements();
  if (modal && viewport.matches(':popover-open')) viewport.hidePopover();
  sync();
});
modalObserver.observe(document.documentElement, {subtree: true, attributes: true, attributeFilter: ['open']});
listen(document, 'focusin', event => {
  if (!viewport.hasAttribute('popover') || !event.target.closest?.('dialog:modal')) return;
  prepareAnnouncements();
  for (const controller of rows.values()) controller.sync();
});
prepareAnnouncements();
try {
  sync();
  await dioxus.recv();
} finally {
  observer.disconnect();
  modalObserver.disconnect();
  abort.abort();
  announcer.dispose();
  for (const controller of rows.values()) controller.dispose();
}
