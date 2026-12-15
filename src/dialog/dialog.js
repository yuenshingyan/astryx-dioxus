const id = await dioxus.recv();
const dialog = document.querySelector(`[data-astryx-dialog-owner="${CSS.escape(id)}"]`);
if (!dialog) return;
const doc = dialog.ownerDocument;
const view = doc.defaultView;
const lifetime = new AbortController();
const {signal} = lifetime;
let opener;
let isPointerInput = doc.activeElement?.matches(':focus:not(:focus-visible)') ?? false;
let backdropPress;
let releaseEntrance;
const releaseEntranceInput = () => {
  releaseEntrance?.();
  releaseEntrance = undefined;
};

function syncName() {
  const mode = dialog.getAttribute('data-dialog-name-mode');
  if (mode === 'reference') return;
  if (mode === 'label') {
    // The VDOM did not create an automatic reference, so changing to an
    // explicit label cannot rely on a VDOM diff to remove that reference.
    if (dialog.hasAttribute('aria-labelledby')) dialog.removeAttribute('aria-labelledby');
    return;
  }
  if (mode !== 'automatic') return;
  const titleOwner = `${id}-title`;
  const title = Array.from(dialog.querySelectorAll(
    `h2[data-dialog-title-owner="${CSS.escape(titleOwner)}"]`,
  )).find(node => node.closest('dialog') === dialog && node.id);
  const titleId = title?.id ?? null;
  if (dialog.getAttribute('aria-labelledby') === titleId) return;
  if (titleId === null) dialog.removeAttribute('aria-labelledby');
  else dialog.setAttribute('aria-labelledby', titleId);
}

// Native modal focus can run before our title or explicit target is known.
// Reapply the last-input ring without cycling focus on text-entry controls.
function focusForLastInput(target) {
  if (!target?.isConnected || target === doc.body || typeof target.focus !== 'function') return;
  if (target.matches('input, textarea, select') || target.isContentEditable) {
    target.focus({preventScroll: true});
    return;
  }
  const focusVisible = !isPointerInput;
  if (doc.activeElement === target && target.matches(':focus-visible') !== focusVisible) target.blur();
  target.focus({preventScroll: true, focusVisible});
}

function focusInitialTarget() {
  const explicit = dialog.querySelectorAll('[autofocus], [data-autofocus]:not([data-autofocus="dialog-title"])');
  const titles = dialog.querySelectorAll('[data-autofocus="dialog-title"]:not([autofocus])');
  for (const node of [...explicit, ...titles]) {
    if (node.closest('dialog') !== dialog) continue;
    const hiddenAncestor = node.closest('[hidden], [inert], [aria-hidden="true"]');
    if (hiddenAncestor && dialog.contains(hiddenAncestor)) continue;
    focusForLastInput(node);
    if (doc.activeElement === node) return;
  }
  if (dialog.contains(doc.activeElement)) focusForLastInput(doc.activeElement);
}

function close() {
  releaseEntranceInput();
  const active = doc.activeElement;
  const shouldRestore = dialog.contains(active) || active === doc.body || !active?.isConnected;
  if (dialog.open) dialog.close();
  if (shouldRestore) focusForLastInput(opener);
  opener = undefined;
  backdropPress = undefined;
  dialog.removeAttribute('data-dialog-entering');
}

function sync(settled = false) {
  if (dialog.dataset.open !== 'true') {
    if (opener || dialog.open) close();
    return;
  }
  if (!dialog.isConnected || dialog.open) return;
  releaseEntranceInput();
  opener = doc.activeElement;
  // AlertDialog manages its own motion without changing this modal lifecycle.
  if (!settled && !dialog.hasAttribute('data-alert-open')) {
    if (opener && opener !== doc.body) {
      const {left, top, width, height} = opener.getBoundingClientRect();
      const x = left + (width - view.innerWidth) / 2;
      const y = top + (height - view.innerHeight) / 2;
      const distance = Math.hypot(x, y) || 1;
      dialog.style.setProperty('--_dialog-enter-x', `${Math.round(16 * x / distance)}px`);
      dialog.style.setProperty('--_dialog-enter-y', `${Math.round(16 * y / distance)}px`);
    } else {
      dialog.style.removeProperty('--_dialog-enter-x');
      dialog.style.removeProperty('--_dialog-enter-y');
    }
    dialog.setAttribute('data-dialog-entering', getLastPointerType(view) ?? '');
  }
  // Name the actual rendered title before native focus/AX entry.
  syncName();
  dialog.showModal();
  focusInitialTarget();
  releaseEntrance = holdEntranceInput(dialog);
}

const outside = event => {
  if (event.target !== dialog) return false;
  const {left, right, top, bottom} = dialog.getBoundingClientRect();
  return event.clientX < left || event.clientX >= right || event.clientY < top || event.clientY >= bottom;
};
// Keep history live during this Dialog lifetime, before an opener starts it.
// The shared channel records pointer data before any consumer callback.
for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel']) {
  listenInput(doc, type, () => {
    if (type === 'pointerdown') isPointerInput = true;
  }, {signal, capture: true, passive: true});
}
listenInput(doc, 'keydown', event => {
  if (event.isComposing || event.altKey || event.ctrlKey || event.metaKey ||
      ['Alt', 'Control', 'Meta', 'Shift'].includes(event.key)) return;
  // Focus modality changes on a key; actual pointer history does not.
  isPointerInput = false;
}, {signal, capture: true});
// Repeated Escape close requests can become uncancelable in the native close
// watcher. Block the key's default action for required flows before it reaches
// that watcher; keep cancel handling for other native close-request sources.
dialog.addEventListener('keydown', event => {
  if (event.key === 'Escape' && !event.isComposing &&
      dialog.dataset.open === 'true' && dialog.dataset.purpose === 'required') {
    event.preventDefault();
  }
}, {signal});
dialog.addEventListener('cancel', event => {
  if (event.target !== dialog) return; // A file picker can emit its own cancel.
  event.preventDefault();
  if (dialog.dataset.open === 'true' && dialog.dataset.purpose !== 'required') dioxus.send(true);
}, {signal});
dialog.addEventListener('pointerdown', event => {
  backdropPress = event.button === 0 && outside(event) ? {id: event.pointerId, endedOutside: false} : undefined;
}, {signal, capture: true});
dialog.addEventListener('pointerup', event => {
  if (backdropPress?.id === event.pointerId) backdropPress.endedOutside = outside(event);
}, {signal, capture: true});
dialog.addEventListener('pointercancel', event => {
  if (backdropPress?.id === event.pointerId) backdropPress = undefined;
}, {signal, capture: true});
dialog.addEventListener('click', event => {
  if (backdropPress?.endedOutside && outside(event) && !event.defaultPrevented &&
      dialog.dataset.open === 'true' && dialog.dataset.purpose === 'info') dioxus.send(true);
  backdropPress = undefined;
}, {signal});

const observer = new MutationObserver(records => {
  syncName();
  if (records.some(record => record.target === dialog && record.attributeName === 'data-open')) sync();
});
observer.observe(dialog, {
  attributes: true,
  attributeFilter: ['data-open', 'data-dialog-name-mode', 'aria-labelledby', 'id', 'data-dialog-title-owner'],
  childList: true,
  subtree: true,
});
try {
  syncName();
  sync(true);
  await dioxus.recv();
} finally {
  lifetime.abort();
  observer.disconnect();
  close();
}
