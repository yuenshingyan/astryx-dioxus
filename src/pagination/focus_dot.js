const [id, page, total, key] = await dioxus.recv();
const group = document.getElementById(id);
const source = document.getElementById(`${id}-${page}`);
if (!group || !source || source.getAttribute('aria-disabled') === 'true') return null;
const rtl = getComputedStyle(group).direction === 'rtl';
let target;
if (key === 'first') target = 1;
else if (key === 'last') target = total;
else {
  const backward = key === 'previous' || (rtl ? key === 'right' : key === 'left');
  target = backward ? (page === 1 ? total : page - 1) : (page === total ? 1 : page + 1);
}
const next = document.getElementById(`${id}-${target}`);
if (!next) return null;
next.focus();
return target;
