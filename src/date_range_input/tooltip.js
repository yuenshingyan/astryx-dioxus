const [owner, isStatus] = await dioxus.recv();
const control = document.querySelector(`[data-range-owner="${CSS.escape(owner)}"]`);
if (!control) return;
const lifecycle = new AbortController();
const signal = lifecycle.signal;
const tipIsOpen = () => document.getElementById(`${owner}-tooltip`)?.matches(':popover-open');
let tooltip;
function update() {
  const message = control.dataset.rangeTooltip;
  if (!message) {
    tooltip?.dispose();
    tooltip = undefined;
  } else if (tooltip) {
    tooltip.update({tooltip: message});
  } else {
    installPressFeedback();
    tooltip = document[runtimeKey].attach(control, {
      id: owner, tooltip: message, focusTriggerAlways: !isStatus,
    });
    if (control.contains(document.activeElement)) tooltip.preview();
  }
}
const observer = new MutationObserver(update);
observer.observe(control, {attributes: true, attributeFilter: ['data-range-tooltip']});
if (isStatus) {
  let wasOpen = false;
  // Shared tooltip handling may hide on pointerdown; capture before it does.
  window.addEventListener('pointerdown', event => {
    wasOpen = control.contains(event.target) && tipIsOpen();
  }, {capture: true, signal});
  control.addEventListener('click', event => {
    if (event.detail === 0 || !window.matchMedia('(hover: none)').matches) return;
    if (wasOpen) tooltip?.hide();
    else tooltip?.preview();
    wasOpen = false;
  }, {signal});
}
update();
try { await dioxus.recv(); }
finally { lifecycle.abort(); observer.disconnect(); tooltip?.dispose(); }
