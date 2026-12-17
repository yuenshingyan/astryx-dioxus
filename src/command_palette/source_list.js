const list = document.getElementById(await dioxus.recv());
if (!list) return;
const onHover = event => {
  const option = event.target?.closest?.('[role="option"]');
  if (option && list.contains(option) && option.getAttribute('aria-disabled') !== 'true') {
    dioxus.send(option.dataset.value);
  }
};
list.addEventListener('mouseover', onHover);
try {
  while (true) {
    const command = await dioxus.recv();
    if (command === 'dispose') break;
    const [kind, id] = command;
    if (kind !== 'scroll') continue;
    const option = document.getElementById(id);
    if (!option || !list.contains(option) || !list.clientHeight) continue;
    // Keep keyboard scroll inside the result viewport, not the inline host page.
    const bounds = list.getBoundingClientRect();
    const row = option.getBoundingClientRect();
    const top = bounds.top + list.clientTop;
    const bottom = top + list.clientHeight;
    if (row.top < top) list.scrollTop += row.top - top;
    else if (row.bottom > bottom) list.scrollTop += row.bottom - bottom;
  }
} finally {
  list.removeEventListener('mouseover', onHover);
}
