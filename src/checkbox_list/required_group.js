const id = await dioxus.recv();
const groupSelector = '[data-astryx-checkbox-list]';
const group = document.querySelector(`[data-astryx-checkbox-list="${CSS.escape(id)}"]`);
if (!group) return;

let required;
function update() {
  const boxes = [...group.querySelectorAll('[data-astryx-checkbox-list-input]')]
    .filter(row => row.closest(groupSelector) === group)
    .map(row => document.getElementById(row.dataset.astryxCheckboxListInput))
    .filter(input => input?.closest(groupSelector) === group);
  // Read the controlled state, not the transient native value during activation.
  const next = boxes.some(input => input.dataset.checked === 'true') ? undefined :
    boxes.find(input => !input.readOnly && !input.matches(':disabled, [aria-disabled="true"]'));
  if (required === next) return;
  if (required) required.required = false;
  if (next) next.required = true;
  required = next;
}

// Keyed moves may not change any checkbox props, but can change the first option.
const stopObserving = observeContent(group, update);
const onOptionChange = event => {
  if (event.target.closest(groupSelector) === group) update();
};
group.addEventListener('astryx-checkbox-list-option-change', onOptionChange);
update();
try { await dioxus.recv(); }
finally {
  stopObserving();
  group.removeEventListener('astryx-checkbox-list-option-change', onOptionChange);
  if (required) required.required = false;
}
