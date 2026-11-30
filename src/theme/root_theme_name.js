// Adapted from Meta Astryx theme/useTheme.ts at 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md.
const root = globalThis.document?.documentElement;
const attribute = 'data-astryx-theme';
if (root) {
  // All context-free consumers in this document read the same attribute.
  const key = Symbol.for('astryx.dioxus.rootThemeName');
  let store = root[key];
  if (!store) {
    const listeners = new Set();
    const observer = typeof MutationObserver === 'undefined' ? null : new MutationObserver(() => {
      const name = root.getAttribute(attribute);
      for (const listener of listeners) listener(name);
    });
    observer?.observe(root, {attributeFilter: [attribute]});
    store = root[key] = {listeners, observer};
  }
  const publish = name => dioxus.send(name);
  store.listeners.add(publish);
  try {
    publish(root.getAttribute(attribute));
    await dioxus.recv();
  } finally {
    store.listeners.delete(publish);
    if (store.listeners.size === 0) {
      store.observer?.disconnect();
      delete root[key];
    }
  }
}
