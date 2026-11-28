const id = await dioxus.recv();
const item = document.querySelector(`[data-astryx-breadcrumb-item="${CSS.escape(id)}"]`);
const list = item?.parentElement;
if (!list?.matches('ol')) return;
const contentRoot = crumb => crumb.querySelector(':scope > .astryx-breadcrumb-item__content');
const marksPage = node => node?.getAttribute('aria-current') === 'page';
let owned;
const release = () => {
  if (marksPage(owned) && owned.parentElement?.dataset.current !== 'current') {
    owned.removeAttribute('aria-current');
  }
  owned = undefined;
};
const update = () => {
  if (item !== list.lastElementChild || item.dataset.current !== 'auto') {
    release();
    return;
  }
  const next = contentRoot(item);
  const hasCurrent = [...list.children].some(crumb => {
    const root = contentRoot(crumb);
    return crumb.dataset.current === 'current' || marksPage(crumb) || (root !== owned && marksPage(root));
  });
  if (owned !== next || hasCurrent) release();
  // A router can replace or patch its root independently of the crumb's props.
  // Only install a marker if the content owner hasn't supplied its own value.
  if (!hasCurrent && next && !next.hasAttribute('aria-current')) {
    next.setAttribute('aria-current', 'page');
    owned = next;
  }
};
const observer = new MutationObserver(update);
observer.observe(list, {
  childList: true, subtree: true, attributes: true, attributeFilter: ['data-current', 'class', 'aria-current'],
});
try {
  update();
  await dioxus.recv();
} finally {
  observer.disconnect();
  release();
}
