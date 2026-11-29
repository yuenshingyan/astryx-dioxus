const owner = await dioxus.recv();
const group = document.querySelector(`[data-astryx-radio-list="${CSS.escape(owner)}"]`);
if (!group) return;
const form = group.closest('form');
const controlledRadio = 'input[type="radio"][data-radio-checked]';
const owns = input => input.matches?.(controlledRadio) && input.closest('[role="radiogroup"]') === group;
const sync = () => {
  for (const radio of group.querySelectorAll(controlledRadio)) {
    if (!owns(radio)) continue;
    const checked = radio.dataset.radioChecked === 'true';
    if (radio.checked !== checked) radio.checked = checked;
  }
};
let pending;
const scheduleSync = () => {
  clearTimeout(pending);
  pending = setTimeout(sync, 0);
};
const isFocusableDisabled = input => owns(input) && input.getAttribute('aria-disabled') === 'true';
const onClick = event => {
  // Cancel native activation before it can commit an aria-disabled selection.
  if (isFocusableDisabled(event.target)) event.preventDefault();
};
const onChange = event => {
  if (!owns(event.target)) return;
  // A native keyboard path may change checkedness without a cancelable click.
  if (isFocusableDisabled(event.target)) sync();
  else scheduleSync();
};
const onReset = event => {
  // Reset restores defaultChecked without firing change. Let the native reset
  // finish, then reapply the caller's value without moving focus or emitting a change.
  if (event.target === form) scheduleSync();
};
const observer = new MutationObserver(sync);
observer.observe(group, {subtree: true, childList: true, attributes: true, attributeFilter: ['data-radio-checked']});
const capture = {capture: true};
group.addEventListener('click', onClick, capture);
group.addEventListener('change', onChange, capture);
form?.addEventListener('reset', onReset, capture);
sync();
try { await dioxus.recv(); }
finally {
  clearTimeout(pending);
  observer.disconnect();
  group.removeEventListener('click', onClick, capture);
  group.removeEventListener('change', onChange, capture);
  form?.removeEventListener('reset', onReset, capture);
}
