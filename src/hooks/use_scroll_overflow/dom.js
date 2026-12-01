// Adapted from Meta Astryx hooks/useScrollOverflow.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.
export class ScrollOverflowObserver {
  #stop;

  constructor(root, report) {
    const view = root.ownerDocument.defaultView;
    if (!view) {
      report(false, false, false);
      return;
    }
    const tolerance = 1;
    let previous;
    const publish = (start, end, hasOverflow) => {
      const next = [start, end, hasOverflow];
      if (previous && next.every((value, index) => value === previous[index])) return;
      previous = next;
      report(...next);
    };
    const measure = (isScroll = false) => {
      if (!root.isConnected) {
        this.disconnect();
        publish(false, false, false);
        return;
      }
      // Ordinary measurement skips hidden boxes. A native scroll may still
      // change the offset while a box is hidden, so read it on that path.
      if (!isScroll && root.checkVisibility?.() === false) return;
      const range = root.scrollWidth - root.clientWidth;
      if (range <= tolerance) {
        publish(false, false, false);
        return;
      }
      const isRtl = view.getComputedStyle(root).direction === 'rtl';
      // Native RTL offsets are negative. Clamp elastic overscroll at both ends.
      const offset = Math.min(range, Math.max(0, (isRtl ? -1 : 1) * root.scrollLeft));
      publish(offset > tolerance, range - offset > tolerance, true);
    };
    const onScroll = () => measure(true);
    const onResize = () => measure();
    const sizes = view.ResizeObserver ? new view.ResizeObserver(onResize) : null;
    let children = new Set();
    const followChildren = () => {
      if (!sizes) return;
      const next = new Set(root.children);
      for (const child of children) if (!next.has(child)) sizes.unobserve(child);
      for (const child of next) if (!children.has(child)) sizes.observe(child, {box: 'border-box'});
      children = next;
    };
    const mutations = view.MutationObserver ? new view.MutationObserver(records => {
      if (records.some(record => record.target === root && record.type === 'childList')) {
        followChildren();
      }
      if (!root.isConnected || records.some(record => record.target === root || record.type === 'attributes')) {
        measure();
      }
    }) : null;
    this.#stop = () => {
      mutations?.disconnect();
      sizes?.disconnect();
      root.removeEventListener('scroll', onScroll);
      view.removeEventListener('resize', onResize);
    };
    if (mutations) {
      // Dioxus has an onmounted event but no nullable ref callback. Watch the
      // ancestor chain for removal without observing the entire document subtree.
      for (let node = root; node; node = node.parentNode ?? node.host) {
        mutations.observe(node, {
          childList: true, attributes: true, attributeFilter: ['class', 'style', 'dir'],
        });
      }
    }
    sizes?.observe(root);
    followChildren();
    root.addEventListener('scroll', onScroll, {passive: true});
    view.addEventListener('resize', onResize);
    measure();
    if (!previous) publish(false, false, false);
  }

  disconnect() {
    this.#stop?.();
    this.#stop = undefined;
  }
}
