const id = CSS.escape(await dioxus.recv());
const viewport = document.querySelector(`[data-astryx-scroll-viewport="${id}"]`);
const surface = viewport?.querySelector(`[data-astryx-table-infinite-scroll="${id}"]`);
if (!surface) return;

let observer;
let observation;
let task;
let focusedCommand;
const commandSelector = '.astryx-table-infinite-scroll__command';
const sentinelSelector = '.astryx-table-infinite-scroll__sentinel';
const focusIn = event => {
  focusedCommand = event.target === surface.querySelector(commandSelector) ? event.target : undefined;
};
const focusOut = event => {
  if (event.target !== focusedCommand) return;
  const command = focusedCommand;
  // A renderer removal can emit blur before the node is detached. Preserve
  // that snapshot, but discard an ordinary blur of a command that stays in DOM.
  queueMicrotask(() => {
    if (focusedCommand === command && command.isConnected &&
        document.activeElement !== command && !surface.hidden) focusedCommand = undefined;
  });
};
const clearTask = () => {
  clearTimeout(task);
  task = undefined;
};
const disconnect = () => {
  observer?.disconnect();
  observer = undefined;
  observation = undefined;
  clearTask();
};
const sync = () => {
  if (surface.hidden && focusedCommand) {
    const command = focusedCommand;
    focusedCommand = undefined;
    const active = document.activeElement;
    if (!command.isConnected && (active === document.body || active === command) && viewport.isConnected) {
      // The shared scroll controller restores its usual tab stop policy on blur.
      if (!viewport.hasAttribute('tabindex')) viewport.tabIndex = -1;
      viewport.focus({preventScroll: true});
    }
  }

  const epoch = surface.dataset.readyEpoch;
  const node = surface.querySelector(sentinelSelector);
  // Only a Table-declared block scroll area is an explicit root. Never walk
  // scroll ancestors: native observation already accounts for their clipping.
  const root = ['block', 'both'].includes(viewport.dataset.axis) ? viewport : null;
  if (observation?.epoch === epoch && observation?.node === node && observation?.root === root) return;
  disconnect();
  if (surface.hidden || epoch === undefined || !node || typeof IntersectionObserver !== 'function') return;

  const current = {epoch, node, root};
  observation = current;
  observer = new IntersectionObserver(entries => {
    if (observation !== current) return;
    const latest = entries.findLast(entry => entry.target === node);
    if (!latest) return;
    clearTask();
    if (!latest.isIntersecting) return;
    // Never continue a short-batch series in the settlement stack. Each new
    // epoch gets a fresh native entry after the caller's rows have committed.
    task = setTimeout(() => {
      task = undefined;
      if (observation === current && node.isConnected && !surface.hidden &&
          surface.dataset.readyEpoch === epoch) dioxus.send(Number(epoch));
    }, 0);
  }, {root, rootMargin: '0px', threshold: 0});
  observer.observe(node);
};

const mutations = new MutationObserver(sync);
mutations.observe(surface, {childList: true, attributes: true, attributeFilter: ['hidden', 'data-ready-epoch']});
mutations.observe(viewport, {attributes: true, attributeFilter: ['data-axis']});
document.addEventListener('focusin', focusIn);
surface.addEventListener('focusout', focusOut);
focusIn({target: document.activeElement});
try {
  sync();
  await dioxus.recv();
} finally {
  disconnect();
  mutations.disconnect();
  document.removeEventListener('focusin', focusIn);
  surface.removeEventListener('focusout', focusOut);
}
