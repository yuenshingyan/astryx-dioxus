const id = await dioxus.recv();
const input = document.getElementById(id);
if (!input) return;
const sync = () => { input.value = input.dataset.value; };
let pending;
const restore = () => {
  clearTimeout(pending);
  pending = setTimeout(sync, 0);
};
const onKey = event => {
  if (input.disabled || event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
  const previous = input.value;
  const inlineStep = () =>
    input.dataset.vertical !== 'true' && getComputedStyle(input).direction === 'rtl' ? -1 : 1;
  // Prevent the native key action so only this path can commit the key. Use
  // the native value setters to retain the step grid and form behavior.
  switch (event.key) {
    case 'ArrowLeft': input.stepDown(inlineStep()); break;
    case 'ArrowRight': input.stepUp(inlineStep()); break;
    case 'ArrowDown': input.stepDown(); break;
    case 'ArrowUp': input.stepUp(); break;
    case 'PageDown': input.stepDown(10); break;
    case 'PageUp': input.stepUp(10); break;
    case 'Home': input.value = input.min; break;
    case 'End': input.value = input.max; break;
    default: return;
  }
  event.preventDefault();
  if (input.value !== previous) {
    input.dispatchEvent(new Event('input', {bubbles: true, composed: true}));
  }
  // A recognized key still commits at a bound, even without a value change.
  input.dispatchEvent(new Event('change', {bubbles: true}));
};
const observer = new MutationObserver(sync);
observer.observe(input, {attributes: true, attributeFilter: ['data-value', 'min', 'max', 'step']});
input.addEventListener('change', restore);
input.addEventListener('keydown', onKey);
sync();
try { await dioxus.recv(); }
finally {
  clearTimeout(pending);
  observer.disconnect();
  input.removeEventListener('change', restore);
  input.removeEventListener('keydown', onKey);
}
