// The shared tooltip manager owns hover, focus, Escape, and outside dismissal.
const statusPolicy = ({ show, hide }) => ({
  attach() {},
  update() {},
  dispose() {},
  isHoverOnly() { return false; },
  isEnabled(record) { return !!record.tooltip?.trim() && !record.element.closest('[inert],:disabled'); },
  onShow() {},
  onHide() {},
  command(record, action) {
    if (action !== 'activate') return;
    if (record.isPinned) hide(record);
    else show(record, { keepPreview: true });
  },
});

const id = await dioxus.recv();
const element = document.getElementById(id);
const tip = document.getElementById(`${id}-tooltip`);
if (!element || !tip) return;
installAnnounce();
installPressFeedback();
const controller = document[runtimeKey].attach(element, {
  id, tooltip: tip.textContent, isIconOnly: true,
  tooltipPolicyKey: 'input-status-icon', tooltipPolicyFactory: statusPolicy,
});
const lifetime = new AbortController();
element.addEventListener('click', event => {
  event.stopPropagation();
  event.preventDefault();
  // Fine-pointer hover already reveals the message. Taps and virtual button
  // activation (including AT) need a persistent, dismissible reveal instead.
  if (event.detail === 0 || ['touch', 'pen'].includes(event.pointerType) || matchMedia('(hover: none)').matches) {
    controller.command('activate');
  }
}, { signal: lifetime.signal });
try {
  while (true) {
    const action = await dioxus.recv();
    if (action == null || action === 'dispose') break;
    // Read the renderer-owned text instead of mutating it with stale updates.
    if (action === 'update') controller.update({ tooltip: tip.textContent });
  }
} finally {
  lifetime.abort();
  controller.dispose();
}
