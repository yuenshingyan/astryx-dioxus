const [id, chooseToday, weekStart] = await dioxus.recv();
const root = document.getElementById(id);
if (!root) return;
const lifecycle = new AbortController();
const options = {signal: lifecycle.signal};
const iso = date => date.toISOString().slice(0, 10);
let active, pending;
const days = () => [...root.querySelectorAll('[data-range-day]')];
function sync() {
  const buttons = days();
  const target = buttons.find(button => button.dataset.rangeDay === (pending ?? active)) ??
    buttons.find(button => button.closest('[aria-selected="true"]') && !button.hasAttribute('aria-disabled')) ??
    buttons.find(button => !button.hasAttribute('aria-disabled')) ?? buttons[0];
  if (!target) return;
  for (const button of buttons) button.tabIndex = button === target ? 0 : -1;
  active = target.dataset.rangeDay;
  if (active === pending) {
    pending = undefined;
    target.focus({preventScroll: true});
  }
}
root.addEventListener('focusin', event => {
  if (event.target.dataset.rangeDay) {
    active = event.target.dataset.rangeDay;
    sync();
  }
}, options);
root.addEventListener('keydown', event => {
  const day = event.target.dataset.rangeDay;
  if (!day || event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return;
  const date = new Date(`${day}T00:00:00Z`);
  const weekDay = (date.getUTCDay() + 7 - weekStart) % 7;
  const rtl = getComputedStyle(root).direction === 'rtl';
  switch (event.key) {
    case 'ArrowLeft': date.setUTCDate(date.getUTCDate() + (rtl ? 1 : -1)); break;
    case 'ArrowRight': date.setUTCDate(date.getUTCDate() + (rtl ? -1 : 1)); break;
    case 'ArrowUp': date.setUTCDate(date.getUTCDate() - 7); break;
    case 'ArrowDown': date.setUTCDate(date.getUTCDate() + 7); break;
    case 'Home': date.setUTCDate(date.getUTCDate() - weekDay); break;
    case 'End': date.setUTCDate(date.getUTCDate() + 6 - weekDay); break;
    default: return;
  }
  event.preventDefault();
  const next = iso(date);
  if ((root.dataset.min && next < root.dataset.min) || (root.dataset.max && next > root.dataset.max) || !/^\d{4}-\d{2}-\d{2}$/.test(next) || next.startsWith('0000')) return;
  const button = days().find(button => button.dataset.rangeDay === next);
  if (button) button.focus({preventScroll: true});
  else {
    pending = next;
    dioxus.send(next);
  }
}, options);
const observer = new MutationObserver(sync);
observer.observe(root, {childList: true, subtree: true});
if (chooseToday) {
  const today = new Date();
  active = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;
  dioxus.send(active);
}
sync();
try { await dioxus.recv(); }
finally { lifecycle.abort(); observer.disconnect(); }
