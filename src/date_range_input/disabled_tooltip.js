const owner = await dioxus.recv();
const control = document.querySelector(`[data-range-owner="${CSS.escape(owner)}"]`);
if (!control) return;
const runtimeKey = Symbol.for('astryx.dioxus.button.runtime');
let tooltip;
function update() {
  tooltip?.dispose();
  tooltip = undefined;
  const reason = control.dataset.disabledMessage;
  if (!reason) return;
  installPressFeedback();
  tooltip = document[runtimeKey].attach(control, {id: owner, tooltip: reason, focusTriggerAlways: true});
  if (control.contains(document.activeElement)) tooltip.preview();
}
const observer = new MutationObserver(update);
observer.observe(control, {attributes: true, attributeFilter: ['data-disabled-message']});
update();
try { await dioxus.recv(); }
finally { observer.disconnect(); tooltip?.dispose(); }
