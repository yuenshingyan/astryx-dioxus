const root = document.getElementById(await dioxus.recv());
if (!root) return null;
const doc = root.ownerDocument;
const input = root.querySelector(':scope > .astryx-typeahead__value > input[role="combobox"]');
const dialogSelector = '[data-astryx-typeahead-dialog]';
const tokenAction = () => root.querySelector(
  ':scope > .astryx-typeahead__value > .astryx-typeahead__token[data-actionable] button',
);
// A closed token has no draft or popup to dismiss. Sending its focus departure
// over the async bridge can otherwise close a later explicit open request.
const isClosedToken = () => !root.dataset.menu && tokenAction() !== null;
let opener;
let lastOutsideDialog = doc.activeElement;
let focusFrame;
let scrollFrame;
let isRestoring = false;
const focus = () => {
  if (!isRestoring) dioxus.send('focus');
};
const trackFocus = event => {
  if (!event.target.closest(dialogSelector)) lastOutsideDialog = event.target;
};
const restoreFocus = target => {
  isRestoring = true;
  target?.focus({preventScroll: true});
  isRestoring = false;
};
const afterRender = callback => {
  cancelAnimationFrame(focusFrame);
  focusFrame = requestAnimationFrame(() => {
    if (root.isConnected) callback();
  });
};
const outside = event => {
  if (isClosedToken()) return;
  if (!root.dataset.menu && !root.contains(doc.activeElement)) return;
  if (event.composedPath().includes(root)) return;
  if (root.dataset.menu === 'dialog') event.preventDefault();
  dioxus.send('outside');
};
const leave = event => {
  if (isRestoring || root.dataset.menu === 'dialog' || isClosedToken()) return;
  // A rerender can remove the focused token or menu without a new focus target.
  // Pointer dismissal is handled separately, including clicks on non-focusable content.
  if (event.relatedTarget && !root.contains(event.relatedTarget)) dioxus.send('outside');
};
doc.addEventListener('pointerdown', outside, true);
doc.addEventListener('focusin', trackFocus);
root.addEventListener('focusout', leave);
input?.addEventListener('focus', focus);
if (input && doc.activeElement === input) focus();
else if (input?.dataset.typeaheadAutofocus === 'true') (tokenAction() ?? input).focus();
try {
  while (true) {
    const command = await dioxus.recv();
    if (command == null || command === 'dispose') break;
    if (command === 'capture') {
      opener = root.querySelector(dialogSelector)?.contains(doc.activeElement)
        ? lastOutsideDialog : doc.activeElement;
    } else if (command === 'dialog') {
      const dialog = root.querySelector(dialogSelector);
      if (dialog) {
        cancelAnimationFrame(focusFrame);
        opener ??= lastOutsideDialog;
        (dialog.querySelector('[autofocus]') ?? dialog).focus({preventScroll: true});
      }
    } else if (command === 'restore') {
      const target = opener;
      opener = undefined;
      afterRender(() => {
        if (root.dataset.menu === 'dialog') return;
        restoreFocus(target?.isConnected && target !== input && target !== doc.body
          ? target : tokenAction() ?? input);
      });
    } else if (command === 'primary') {
      afterRender(() => {
        if (root.dataset.menu !== 'dialog') restoreFocus(tokenAction() ?? input);
      });
    } else if (command === 'select') {
      restoreFocus(input);
      input?.select();
    } else if (command === 'scroll') {
      cancelAnimationFrame(scrollFrame);
      scrollFrame = requestAnimationFrame(() => {
        doc.getElementById(input?.getAttribute('aria-activedescendant'))
          ?.scrollIntoView({block: 'nearest'});
      });
    }
  }
} finally {
  cancelAnimationFrame(focusFrame);
  cancelAnimationFrame(scrollFrame);
  doc.removeEventListener('pointerdown', outside, true);
  doc.removeEventListener('focusin', trackFocus);
  root.removeEventListener('focusout', leave);
  input?.removeEventListener('focus', focus);
}
return null;
