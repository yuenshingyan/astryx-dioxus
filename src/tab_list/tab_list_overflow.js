const owner = await dioxus.recv();
const widget = document.querySelector(`[data-astryx-tab-list-owner="${CSS.escape(owner)}"]`);
const root = widget?.closest('.astryx-tab-list');
const strip = root?.querySelector(':scope > .astryx-tab-strip');
if (!strip) return;

const stop = '.astryx-tab[data-tab-value]';
const boundary = '[data-astryx-tab-list-owner], [popover]';
const ownsStop = item => item?.matches(stop) && item.closest(boundary) === widget;
const children = new Map();
let frame;
let previousFocus;
let previousSelection;
let previousWidth;
let previousContentWidth;
let canFade = true;
let selectionChanged = false;

const leftFade = 'data-tab-overflow-left';
const rightFade = 'data-tab-overflow-right';
const updateFades = () => {
  const extent = strip.scrollWidth - strip.clientWidth;
  const rtl = getComputedStyle(strip).direction === 'rtl';
  // RTL scrollLeft is negative; clamp elastic overscroll at both ends.
  const offset = Math.min(extent, Math.max(0, rtl ? -strip.scrollLeft : strip.scrollLeft));
  const hasStart = offset > 1;
  const hasEnd = offset < extent - 1;
  strip.toggleAttribute(leftFade, canFade && (rtl ? hasEnd : hasStart));
  strip.toggleAttribute(rightFade, canFade && (rtl ? hasStart : hasEnd));
};

const reveal = (item, leftInset, rightInset, rtl) => {
  const rect = item.getBoundingClientRect();
  const left = strip.getBoundingClientRect().left + strip.clientLeft;
  const pastLeft = rect.left - (left + leftInset);
  const pastRight = rect.right - (left + strip.clientWidth - rightInset);
  // For a stop that cannot fit, show its reading start.
  const delta = rect.width > strip.clientWidth - leftInset - rightInset
    ? (rtl ? pastRight : pastLeft)
    : pastLeft < 0 ? pastLeft : Math.max(0, pastRight);
  if (delta) strip.scrollBy({ left: delta, behavior: 'instant' });
};

const measure = () => {
  frame = undefined;
  const directChildren = new Set(strip.children);
  for (const [child, release] of children) {
    if (!directChildren.has(child)) {
      release();
      children.delete(child);
    }
  }
  for (const child of directChildren) {
    if (!children.has(child)) children.set(child, observeResize(child, schedule));
  }
  const active = document.activeElement;
  const focused = ownsStop(active) ? active : null;
  const selected = Array.from(strip.querySelectorAll(`${stop}:is([aria-current="true"], [aria-selected="true"])`))
    .find(ownsStop);
  const width = strip.clientWidth;
  const contentWidth = strip.scrollWidth;
  const style = getComputedStyle(strip);
  const inset = Number.parseFloat(style.scrollPaddingLeft) || 0;
  // A mask must not obscure the focus ring when the stop cannot clear both fades.
  canFade = !focused || focused.getBoundingClientRect().width + 2 * inset <= width;
  const hasNewFocus = focused !== null && focused !== previousFocus;
  const hasNewSelection = selectionChanged || selected !== previousSelection;
  selectionChanged = false;
  const hasResized = width !== previousWidth || contentWidth !== previousContentWidth;
  const target = hasNewSelection ? selected ?? focused : focused ?? selected;
  if (target && contentWidth > width && (hasNewFocus || hasNewSelection || hasResized)) {
    const left = Number.parseFloat(style.paddingLeft) || 0;
    const right = Number.parseFloat(style.paddingRight) || 0;
    reveal(target, canFade ? Math.max(left, inset) : left,
      canFade ? Math.max(right, inset) : right, style.direction === 'rtl');
  }
  previousFocus = focused;
  previousSelection = selected;
  previousWidth = width;
  previousContentWidth = contentWidth;
  updateFades();
};
const schedule = () => { if (frame === undefined) frame = requestAnimationFrame(measure); };
const mutations = new MutationObserver(records => {
  // A selection can change and return to its previous value before the frame.
  selectionChanged ||= records.some(({attributeName, target}) =>
    (attributeName === 'aria-current' || attributeName === 'aria-selected') && ownsStop(target));
  schedule();
});
const scrollButton = event => {
  const button = event.target.closest?.('.astryx-tab-scroll-button');
  return button?.parentElement === root ? button : null;
};
const keepFocus = event => { if (scrollButton(event)) event.preventDefault(); };
const scrollPage = event => {
  const button = scrollButton(event);
  if (!button) return;
  const direction = button.dataset.scrollEdge === 'left' ? -1 : 1;
  const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
  strip.scrollBy({ left: direction * strip.clientWidth * 0.8, behavior: reduceMotion ? 'instant' : 'smooth' });
};

let releaseStrip;
const syncMode = () => {
  if (!root.hasAttribute('data-scroll')) {
    stopScrolling();
    return;
  }
  if (releaseStrip) return;
  mutations.observe(strip, { subtree: true, childList: true, characterData: true, attributes: true,
    attributeFilter: ['aria-current', 'aria-selected', 'class', 'style', 'dir', 'hidden'] });
  for (let ancestor = strip.parentElement; ancestor; ancestor = ancestor.parentElement) {
    mutations.observe(ancestor, { attributes: true, attributeFilter: ['dir'] });
  }
  releaseStrip = observeResize(strip, schedule);
  strip.addEventListener('scroll', updateFades, { passive: true });
  strip.addEventListener('focusin', schedule);
  strip.addEventListener('focusout', schedule);
  root.addEventListener('mousedown', keepFocus);
  root.addEventListener('click', scrollPage);
  schedule();
};
const stopScrolling = () => {
  if (!releaseStrip) return;
  cancelAnimationFrame(frame);
  frame = previousFocus = previousSelection = previousWidth = previousContentWidth = undefined;
  selectionChanged = false;
  mutations.disconnect();
  releaseStrip();
  releaseStrip = undefined;
  for (const release of children.values()) release();
  children.clear();
  strip.removeEventListener('scroll', updateFades);
  strip.removeEventListener('focusin', schedule);
  strip.removeEventListener('focusout', schedule);
  root.removeEventListener('mousedown', keepFocus);
  root.removeEventListener('click', scrollPage);
  strip.removeAttribute(leftFade);
  strip.removeAttribute(rightFade);
};
const modeObserver = new MutationObserver(syncMode);
modeObserver.observe(root, { attributes: true, attributeFilter: ['data-scroll'] });
syncMode();
try {
  await dioxus.recv();
} finally {
  modeObserver.disconnect();
  stopScrolling();
}
