const sentinel = document.getElementById(await dioxus.recv());
if (!sentinel || typeof IntersectionObserver !== 'function') return;

let observer;
try {
  while (true) {
    const target = await dioxus.recv();
    observer?.disconnect();
    observer = undefined;
    if (target === false) break;
    const [mode, id] = target;
    const root = mode === 'layout'
      ? sentinel.closest(`[data-astryx-chat-scroll="${CSS.escape(id)}"]`)
      : mode === 'ancestor' ? document.getElementById(id) : null;
    if (mode !== 'viewport' && !root?.contains(sentinel)) continue;

    const current = new IntersectionObserver(entries => {
      if (current === observer && sentinel.isConnected && entries.some(entry => entry.isIntersecting)) {
        dioxus.send(true);
      }
    }, {root, threshold: 0});
    observer = current;
    observer.observe(sentinel);
  }
} finally {
  observer?.disconnect();
  observer = undefined;
}
