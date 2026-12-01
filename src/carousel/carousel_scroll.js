const id = await dioxus.recv();
const root = document.getElementById(id);
const scroller = root?.querySelector(':scope > .astryx-carousel__scroller');
if (!scroller) return;

const rtl = () => getComputedStyle(scroller).direction === 'rtl';
const scrollState = () => {
  const max = scroller.scrollWidth - scroller.clientWidth;
  const hasOverflow = max > 1;
  const position = Math.max(0, rtl() ? -scroller.scrollLeft : scroller.scrollLeft);
  return {
    hasOverflow,
    canScrollStart: hasOverflow && position > 1,
    canScrollEnd: hasOverflow && position < max - 1,
    canWrap: hasOverflow && scroller.hasAttribute('data-loop'),
  };
};
const wheel = event => {
  if (event.defaultPrevented || !event.shiftKey || event.deltaY === 0 || event.deltaX !== 0) return;
  // Use the physical delta, even in RTL or at an edge. The browser clamps or snaps the scroll.
  event.preventDefault();
  scroller.scrollBy({left: event.deltaY, behavior: 'auto'});
};
let hasWheelListener = false;
const syncWheelListener = hasOverflow => {
  if (hasWheelListener === hasOverflow) return;
  // A fitting row shouldn't block the page's native wheel behavior.
  if (hasOverflow) scroller.addEventListener('wheel', wheel, {passive: false});
  else scroller.removeEventListener('wheel', wheel);
  hasWheelListener = hasOverflow;
};
const update = () => {
  const {hasOverflow, canScrollStart, canScrollEnd, canWrap} = scrollState();
  syncWheelListener(hasOverflow);
  const tabIndex = hasOverflow ? 0 : -1;
  if (scroller.tabIndex !== tabIndex) scroller.tabIndex = tabIndex;
  const canGoStart = canWrap || canScrollStart;
  const canGoEnd = canWrap || canScrollEnd;
  for (const [side, canScroll] of [['start', canGoStart], ['end', canGoEnd]]) {
    const attribute = `data-overflow-${side}`;
    if (scroller.hasAttribute(attribute) !== canScroll) scroller.toggleAttribute(attribute, canScroll);
  }
  for (const button of root.querySelectorAll(':scope > [data-carousel-step]')) {
    const canScroll = button.dataset.carouselStep === 'previous' ? canGoStart : canGoEnd;
    if (!canScroll && document.activeElement === button) scroller.focus({preventScroll: true});
    button.hidden = !canScroll;
  }
};
const scrollBehavior = () => matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth';
const scrollStep = direction => {
  const {hasOverflow, canScrollStart, canScrollEnd, canWrap} = scrollState();
  if (!hasOverflow) return;
  const sign = rtl() ? -1 : 1;
  const behavior = scrollBehavior();
  if (canWrap && !(direction === -1 ? canScrollStart : canScrollEnd)) {
    // Overshoot the opposite edge so the browser clamps the wrap in either writing direction.
    scroller.scrollBy({left: -direction * sign * scroller.scrollWidth, behavior});
    return;
  }
  const slideWidth = scroller.firstElementChild?.offsetWidth ?? 0;
  // Keep some of the current view in sight, but advance at least one first-slide width.
  const step = Math.max(scroller.clientWidth - slideWidth * 0.5, slideWidth);
  scroller.scrollBy({left: direction * sign * step, behavior});
};
const click = event => {
  const button = event.target.closest('[data-carousel-step]');
  if (!button || button.parentElement !== root || button.hidden) return;
  scrollStep(button.dataset.carouselStep === 'previous' ? -1 : 1);
};
const scrollToSlide = index => {
  const slide = scroller.children[Math.min(index, scroller.children.length - 1)];
  if (!slide) return;
  const isRtl = rtl();
  const padding = Number.parseFloat(getComputedStyle(scroller).paddingInlineStart) || 0;
  const viewport = scroller.getBoundingClientRect();
  const item = slide.getBoundingClientRect();
  const left = isRtl ? item.right - viewport.right + padding : item.left - viewport.left - padding;
  // Unlike scrollIntoView, this leaves ancestors and the page where they are.
  scroller.scrollBy({left, behavior: scrollBehavior()});
};
const request = event => {
  if (event.target !== root || !event.detail) return;
  const {action, index} = event.detail;
  switch (action) {
    case 'next': scrollStep(1); break;
    case 'previous': scrollStep(-1); break;
    case 'to':
      if (Number.isInteger(index) && index >= 0) scrollToSlide(index);
      break;
    case 'can-next':
    case 'can-previous': {
      const {canScrollStart, canScrollEnd, canWrap} = scrollState();
      event.detail.canScroll = canWrap || (action === 'can-next' ? canScrollEnd : canScrollStart);
      break;
    }
  }
};
const resize = new ResizeObserver(update);
const observe = () => {
  resize.disconnect();
  resize.observe(scroller);
  for (const slide of scroller.children) resize.observe(slide);
  update();
};
const mutations = new MutationObserver(observe);
mutations.observe(scroller, {childList: true, attributeFilter: ['data-loop']});
mutations.observe(root, {childList: true, attributeFilter: ['style']});
scroller.addEventListener('scroll', update, {passive: true});
root.addEventListener('click', click);
const hasHandle = scroller.hasAttribute('data-handle');
if (hasHandle) root.addEventListener('astryx-carousel-request', request);
let isMounted = true;
let detachPaging;
try {
  observe();
  const pagingModule = scroller.getAttribute('data-snap-paging-module');
  if (pagingModule) {
    // Resolve against the document, not the eval bridge's script location.
    void import(new URL(pagingModule, document.baseURI).href).then(({attachSnapPaging}) => {
      if (isMounted) detachPaging = attachSnapPaging(scroller);
    }).catch(error => console.error('Carousel snap paging could not load:', error));
  }
  if (hasHandle) dioxus.send(true);
  await dioxus.recv();
} finally {
  isMounted = false;
  detachPaging?.();
  resize.disconnect();
  mutations.disconnect();
  syncWheelListener(false);
  scroller.removeEventListener('scroll', update);
  root.removeEventListener('click', click);
  if (hasHandle) root.removeEventListener('astryx-carousel-request', request);
}
