const root = document.getElementById(await dioxus.recv());
if (!root) return null;
const doc = root.ownerDocument;
const input = root.querySelector('input');
let returnTarget;
let skipBootstrap = false;
const focus = () => {
  if (!skipBootstrap) dioxus.send('focus');
};
const outside = event => {
  if (!root.dataset.menu && !root.contains(doc.activeElement)) return;
  if (event.composedPath().includes(root)) return;
  if (root.dataset.menu === 'dialog') event.preventDefault();
  dioxus.send('outside');
};
const leave = event => {
  if (root.dataset.menu !== 'dialog' && !root.contains(event.relatedTarget)) {
    dioxus.send('outside');
  }
};
doc.addEventListener('pointerdown', outside, true);
root.addEventListener('focusout', leave);
input?.addEventListener('focus', focus);
if (input && doc.activeElement === input) focus();
else if (input?.dataset.typeaheadAutofocus === 'true') input.focus();
try {
  while (true) {
    const command = await dioxus.recv();
    if (command == null || command === 'dispose') break;
    if (command === 'dialog') {
      const dialog = root.querySelector('[data-astryx-typeahead-dialog]');
      if (dialog) {
        returnTarget = doc.activeElement;
        (dialog.querySelector('[autofocus]') ?? dialog).focus({preventScroll: true});
      }
    } else if (command === 'restore') {
      const target = returnTarget === doc.body ? input : returnTarget;
      if (target?.isConnected) target.focus({preventScroll: true});
      returnTarget = undefined;
    } else if (command === 'input' || command === 'input-without-open') {
      skipBootstrap = command === 'input-without-open';
      input?.focus({preventScroll: true});
      skipBootstrap = false;
    } else if (command === 'select') {
      input?.select();
    } else if (command === 'scroll') {
      requestAnimationFrame(() => {
        doc.getElementById(input?.getAttribute('aria-activedescendant'))
          ?.scrollIntoView({block: 'nearest'});
      });
    }
  }
} finally {
  doc.removeEventListener('pointerdown', outside, true);
  root.removeEventListener('focusout', leave);
  input?.removeEventListener('focus', focus);
}
return null;
