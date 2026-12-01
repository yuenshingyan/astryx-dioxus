const scope = await dioxus.recv();
const outline = document.querySelector(`[data-astryx-outline-owner="${scope}"]`);
if (!outline) return;

const SETTLE_TIMEOUT = 1200;
const SCROLL_KEYS = new Set(['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' ', 'Spacebar']);
const documentScroller = document.scrollingElement ?? document.documentElement;
let ids = [];
let isControlled = true;
let offset = 0;
let hasScrollOnClick = true;
let active;
let lastLanding;
let spyTarget;
let frame = null;
let navigation;
let sequence = 0;

function scrollRoot() {
  const explicit = outline.astryxOutlineScrollContainer;
  if (explicit?.isConnected) return explicit === documentScroller ? null : explicit;
  return scrollingAncestor(outline, documentScroller);
}

function restingTop(heading, root) {
  const rootTop = root ? root.getBoundingClientRect().top + root.clientTop : 0;
  const margin = Number.parseFloat(getComputedStyle(heading).scrollMarginTop) || 0;
  return rootTop + offset + margin;
}

function scrollRange(root) {
  return Math.max(0, (root ?? documentScroller).scrollHeight - (root ? root.clientHeight : window.innerHeight));
}

function publish(kind, id, ticket = 0) {
  dioxus.send([kind, id, ticket]);
}

function update() {
  frame = null;
  if (!outline.isConnected || isControlled || navigation || !ids.length) return;

  const root = scrollRoot();
  const range = scrollRange(root);
  let next = ids[0];
  if (range > 2 && (root ? root.scrollTop : window.scrollY) >= range - 2) {
    next = ids[ids.length - 1];
  } else {
    for (const id of ids) {
      const heading = document.getElementById(id);
      if (!heading || (root && !root.contains(heading))) continue;
      // Match the landing line, allowing subpixel rounding at rest.
      if (heading.getBoundingClientRect().top > restingTop(heading, root) + 1) break;
      next = id;
    }
  }
  if (active !== next) {
    active = next;
    publish('active', next);
  }
}

function scheduleUpdate() {
  if (frame === null) frame = requestAnimationFrame(update);
}

function onScroll() {
  const scroller = scrollRoot() ?? documentScroller;
  // An instant jump can dispatch its scroll event after navigation resolves.
  if (lastLanding?.scroller === scroller && lastLanding.top === scroller.scrollTop) return;
  lastLanding = undefined;
  scheduleUpdate();
}

function stopSpy() {
  spyTarget?.removeEventListener('scroll', onScroll);
  window.removeEventListener('resize', scheduleUpdate);
  spyTarget = undefined;
  if (frame !== null) cancelAnimationFrame(frame);
  frame = null;
}

function configure(nextIds, controlled, nextOffset, nextHasScrollOnClick) {
  stopSpy();
  if (isControlled && !controlled) active = undefined;
  ids = nextIds;
  isControlled = controlled;
  offset = nextOffset;
  hasScrollOnClick = nextHasScrollOnClick;
  lastLanding = undefined;
  if (!isControlled && ids.length) {
    spyTarget = scrollRoot() ?? window;
    spyTarget.addEventListener('scroll', onScroll, {passive: true});
    window.addEventListener('resize', scheduleUpdate, {passive: true});
    update();
  }
}

function focusHeading(heading) {
  if (!heading) return;
  // Keep the normal fragment-link focus order without performing a second scroll.
  heading.focus?.({preventScroll: true});
  if (document.activeElement !== heading && !heading.hasAttribute('tabindex')) {
    heading.setAttribute('tabindex', '-1');
    heading.focus?.({preventScroll: true});
  }
}

function finish(current, didSelect, shouldResume) {
  if (navigation !== current) return;
  navigation = undefined;
  current.cleanup?.();
  if (!isControlled && didSelect && ids.includes(current.id)) {
    active = current.id;
    publish('selected', current.id);
  }
  publish('end', current.id, current.ticket);
  if (shouldResume && !didSelect && !isControlled) scheduleUpdate();
}

function begin(id, hash) {
  if (navigation) {
    navigation.stop?.();
    finish(navigation, false, false);
  }
  if (frame !== null) cancelAnimationFrame(frame);
  frame = null;
  lastLanding = undefined;
  navigation = {id, hash, shouldScroll: hasScrollOnClick, ticket: ++sequence};
  publish('start', id, sequence);
}

function commit(ticket) {
  const current = navigation;
  if (!current || current.ticket !== ticket) return;
  const heading = document.getElementById(current.id);
  window.history.pushState(null, '', current.hash);
  focusHeading(heading);
  if (!current.shouldScroll) {
    finish(current, true, false);
    return;
  }

  const root = scrollRoot();
  if (!heading || (root && !root.contains(heading))) {
    finish(current, false, true);
    return;
  }
  const scrollTarget = root ?? window;
  const scrollEndTarget = root ?? document;
  const scroller = root ?? documentScroller;
  const getTop = () => scroller.scrollTop;
  const top = Math.max(0, Math.min(scrollRange(root), getTop() + heading.getBoundingClientRect().top - restingTop(heading, root)));
  const hasLanded = () => Math.abs(getTop() - top) <= 1;
  const resolve = () => {
    const didArrive = hasLanded();
    if (didArrive) lastLanding = {scroller, top: getTop()};
    finish(current, didArrive, !didArrive);
  };
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    scrollTarget.scrollTo({top, behavior: 'instant'});
    resolve();
    return;
  }
  if (hasLanded()) {
    resolve();
    return;
  }

  const onSettle = () => {
    if (hasLanded()) resolve();
  };
  const onManual = () => {
    current.stop();
    finish(current, false, true);
  };
  const onScrollKey = event => {
    if (!event.defaultPrevented && SCROLL_KEYS.has(event.key)) onManual();
  };
  // The timeout also handles engines without scrollend, or a replaced scroll
  // that settles away from the requested landing line.
  const timeout = setTimeout(resolve, SETTLE_TIMEOUT);
  current.cleanup = () => {
    clearTimeout(timeout);
    scrollEndTarget.removeEventListener('scrollend', onSettle);
    scrollTarget.removeEventListener('wheel', onManual);
    scrollTarget.removeEventListener('touchmove', onManual);
    window.removeEventListener('keydown', onScrollKey);
  };
  current.stop = () => scrollTarget.scrollTo({top: getTop(), behavior: 'instant'});
  scrollEndTarget.addEventListener('scrollend', onSettle);
  scrollTarget.addEventListener('wheel', onManual, {passive: true});
  scrollTarget.addEventListener('touchmove', onManual, {passive: true});
  window.addEventListener('keydown', onScrollKey);
  scrollTarget.scrollTo({top, behavior: 'smooth'});
}

function ownedLink(event) {
  if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const link = event.target.closest?.('a[data-astryx-outline-id]');
  if (link?.closest('[data-astryx-outline-owner]') === outline) return link;
}

function activateClick(event) {
  if (event.button !== 0) return;
  const link = ownedLink(event);
  const hash = link?.getAttribute('href');
  if (!hash?.startsWith('#') || link.hasAttribute('download') || (link.target && link.target !== '_self')) return;
  const id = link.dataset.astryxOutlineId;
  const heading = document.getElementById(id);
  const root = scrollRoot();
  // Missing targets keep native click/Enter behavior unless the caller owns scrolling.
  if (hasScrollOnClick && (!heading || (root && !root.contains(heading)))) return;
  event.preventDefault();
  begin(id, hash);
}

function activateSpace(event) {
  if (event.key !== ' ' && event.key !== 'Spacebar') return;
  const link = ownedLink(event);
  if (!link) return;
  event.preventDefault();
  // Route Space through the same renderer and click handler as Enter.
  if (!event.repeat && (!hasScrollOnClick || document.getElementById(link.dataset.astryxOutlineId))) {
    link.click();
  }
}

// Run after the renderer so a consumer's preventDefault on the link wins.
window.addEventListener('click', activateClick);
window.addEventListener('keydown', activateSpace);
try {
  for (let command; (command = await dioxus.recv());) {
    const [kind, ...args] = command;
    if (kind === 'configure') configure(...args);
    else if (kind === 'commit') commit(...args);
  }
} finally {
  stopSpy();
  navigation?.stop?.();
  navigation?.cleanup?.();
  window.removeEventListener('click', activateClick);
  window.removeEventListener('keydown', activateSpace);
  delete outline.astryxOutlineScrollContainer;
}
