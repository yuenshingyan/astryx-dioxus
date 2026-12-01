// TextInput owns the anchor; the shared tooltip manager owns the surface.
const initial = await dioxus.recv();
if (!initial || initial === 'dispose') return;
const [id, tooltip, isStatus] = initial;
const element = document.querySelector(`[data-astryx-text-input-tip="${CSS.escape(id)}"]`);
if (!element) return;
installPressFeedback();
const controller = document[runtimeKey].attach(element, {
  id, tooltip, focusTriggerAlways: !isStatus,
  isFocused: element.contains(document.activeElement),
});
const toggle = () => {
  if (!window.matchMedia('(hover: none)').matches) return;
  const tip = document.getElementById(`${id}-tooltip`);
  if (tip?.matches(':popover-open')) controller.hide();
  else controller.preview();
};
if (isStatus) element.addEventListener('click', toggle);
try {
  while (true) {
    const update = await dioxus.recv();
    if (!update || update === 'dispose') break;
    controller.update({ tooltip: update[1] });
  }
} finally {
  if (isStatus) element.removeEventListener('click', toggle);
  controller.dispose();
}
