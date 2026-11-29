const [scope, ids] = await dioxus.recv();
const outline = document.querySelector(`[data-astryx-outline-spy="${scope}"]`);
if (!outline) return;

// Observe Outline's own scroll scope, not the heading's nearest scroller.
const documentScroller = document.scrollingElement ?? document.documentElement;
const root = scrollingAncestor(outline, documentScroller);
const scrollTarget = root ?? window;

let frame = null;
let active;
function update() {
  frame = null;
  if (!outline.isConnected) return;

  const scrollTop = root ? root.scrollTop : window.scrollY;
  const height = root ? root.clientHeight : window.innerHeight;
  const scrollHeight = (root ?? documentScroller).scrollHeight;
  const rootTop = root ? root.getBoundingClientRect().top : 0;
  let next = ids[0];
  if (scrollTop + height >= scrollHeight - 2) {
    next = ids[ids.length - 1];
  } else {
    for (const id of ids) {
      const heading = document.getElementById(id);
      if (!heading) continue;
      const margin = Number.parseFloat(getComputedStyle(heading).scrollMarginTop) || 0;
      // Match the native landing line; tolerate subpixel rounding at rest.
      if (heading.getBoundingClientRect().top > rootTop + margin + 1) break;
      next = id;
    }
  }
  if (active !== next) {
    active = next;
    dioxus.send(next);
  }
}

function scheduleUpdate() {
  if (frame === null) frame = requestAnimationFrame(update);
}

scrollTarget.addEventListener('scroll', scheduleUpdate, {passive: true});
window.addEventListener('resize', scheduleUpdate, {passive: true});
try {
  update();
  await dioxus.recv();
} finally {
  scrollTarget.removeEventListener('scroll', scheduleUpdate);
  window.removeEventListener('resize', scheduleUpdate);
  if (frame !== null) cancelAnimationFrame(frame);
}
