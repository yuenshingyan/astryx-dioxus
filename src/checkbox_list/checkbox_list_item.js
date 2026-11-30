const [id, interactiveSelectors] = await dioxus.recv();
const input = document.getElementById(id);
const row = input?.closest('.astryx-checkbox-list-item');
if (!row) return;

const nestedControl = `${interactiveSelectors},summary,label,[contenteditable]:not([contenteditable="false"]),[tabindex],.astryx-checkbox-list-item`;
const canDelegate = () => row.dataset.astryxCheckboxDelegates === 'true';
const delegate = event => {
  if (!canDelegate() || event.defaultPrevented || event.button !== 0) return;
  const selection = row.ownerDocument.getSelection();
  if (selection && !selection.isCollapsed && row.contains(selection.anchorNode)) return;
  for (const node of event.composedPath()) {
    if (node === row) break;
    if (node.matches?.(nestedControl)) return;
  }
  event.stopPropagation();
  input.focus({preventScroll: true});
  input.click();
};
row.addEventListener('click', delegate);

// On coarse devices the row and its own checkbox share the controller's
// gesture and release. On fine devices the box keeps its native active state.
const coarse = matchMedia('(pointer: coarse)');
let press;
const detachPress = () => {
  press?.dispose();
  press = null;
  row.removeAttribute('data-astryx-container-press');
  input.removeAttribute('data-astryx-container-action');
};
const syncPress = () => {
  if (!coarse.matches || !canDelegate()) {
    detachPress();
  } else if (!press) {
    row.dataset.astryxContainerPress = 'true';
    input.setAttribute('data-astryx-container-action', '');
    installPressFeedback();
    press = document[runtimeKey].attach(row, {id});
  }
};
const observer = new MutationObserver(records => {
  if (records.some(record => record.target === row)) syncPress();
  if (records.some(record => record.target === input) && row.hasAttribute('data-astryx-checkbox-list-input')) {
    input.dispatchEvent(new Event('astryx-checkbox-list-option-change', {bubbles: true}));
  }
});
observer.observe(row, {attributes: true, attributeFilter: ['data-astryx-checkbox-delegates']});
observer.observe(input, {attributes: true, attributeFilter: ['data-checked', 'aria-disabled', 'readonly', 'disabled']});
coarse.addEventListener('change', syncPress);
syncPress();
try { await dioxus.recv(); }
finally {
  detachPress();
  observer.disconnect();
  coarse.removeEventListener('change', syncPress);
  row.removeEventListener('click', delegate);
}
