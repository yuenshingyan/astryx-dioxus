const id = await dioxus.recv();
const panel = document.getElementById(id);
const trigger = document.getElementById(`${id}-trigger`);
if (!panel || !trigger) return;

const hasHover = matchMedia('(hover: hover)');
const isOpen = () => panel.matches(':popover-open');
const owns = node => node instanceof Node && (trigger.contains(node) || panel.contains(node));
const nodes = [trigger, panel];
let timer;
let hoverOpenedAt = null;
let closedAt = -Infinity;
const cancelTimer = () => clearTimeout(timer);
const onEnter = event => {
  if (event.pointerType !== 'mouse' || !hasHover.matches) return;
  cancelTimer();
  if (event.currentTarget !== trigger || isOpen() || performance.now() - closedAt < 300) return;
  timer = setTimeout(() => {
    if (!isOpen() && trigger.isConnected) {
      hoverOpenedAt = performance.now();
      dioxus.send(true);
    }
  }, Number(panel.dataset.showDelay));
};
const onLeave = event => {
  if (event.pointerType !== 'mouse') return;
  cancelTimer();
  closedAt = -Infinity;
  if (hoverOpenedAt !== null && !owns(event.relatedTarget)) {
    timer = setTimeout(() => {
      hoverOpenedAt = null;
      dioxus.send(false);
    }, Number(panel.dataset.hideDelay));
  }
};
const onToggle = () => {
  if (isOpen()) return;
  cancelTimer();
  hoverOpenedAt = null;
  // A panel that covered the trigger can generate an enter as it disappears.
  closedAt = performance.now();
};
const onActivate = event => {
  cancelTimer();
  // Confirm a fresh hover preview without a second open notification.
  const shouldPin = panel.dataset.clickGuardMs !== '0' && hoverOpenedAt !== null &&
    (event.detail === 0 || performance.now() - hoverOpenedAt < 500);
  hoverOpenedAt = null;
  if (shouldPin) event.stopPropagation();
};
const onOutsidePress = event => {
  if (!isOpen() && !owns(event.target)) cancelTimer();
};
const onEscape = event => {
  if (event.key === 'Escape' && (!isOpen() || owns(event.target))) cancelTimer();
};
for (const node of nodes) {
  node.addEventListener('pointerenter', onEnter);
  node.addEventListener('pointerleave', onLeave);
}
trigger.addEventListener('click', onActivate, true);
panel.addEventListener('toggle', onToggle);
document.addEventListener('pointerdown', onOutsidePress, true);
document.addEventListener('keydown', onEscape, true);
try {
  await dioxus.recv();
} finally {
  cancelTimer();
  for (const node of nodes) {
    node.removeEventListener('pointerenter', onEnter);
    node.removeEventListener('pointerleave', onLeave);
  }
  trigger.removeEventListener('click', onActivate, true);
  panel.removeEventListener('toggle', onToggle);
  document.removeEventListener('pointerdown', onOutsidePress, true);
  document.removeEventListener('keydown', onEscape, true);
}
