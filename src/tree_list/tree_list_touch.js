// The implicit touch boundary is the tree itself. Snapshot its resting layout
// after each commit/resize so keyboard and item updates animate like touch clicks.
const createTreeTouchMotion = (root, owned) => {
  const view = root.ownerDocument.defaultView;
  const touch = view.matchMedia(TOUCH_QUERY);
  const reducedMotion = view.matchMedia('(prefers-reduced-motion: reduce)');
  const groupSelector = ':scope > .astryx-tree-list__group';
  const running = new Map();
  let previous = new Map();
  const canMove = () => touch.matches && !reducedMotion.matches && typeof root.animate === 'function';
  const currentValue = (element, fallback) => {
    const motion = running.get(element);
    if (!motion) return fallback;
    const progress = motion.animation.effect.getComputedTiming().progress ?? 0;
    return motion.from + (motion.to - motion.from) * progress;
  };
  const measure = () => {
    const rows = new Map();
    if (!canMove() || !root.getClientRects().length) return rows;
    const origin = root.getBoundingClientRect().top;
    for (const row of root.querySelectorAll('.astryx-tree-list__row')) {
      const item = row.parentElement;
      if (!owned(item) || row.closest('[hidden],[inert]') || !row.getClientRects().length) continue;
      const group = item.querySelector(groupSelector);
      const top = row.getBoundingClientRect().top - origin - currentValue(row, 0);
      rows.set(row, { top, group, isOpen: group != null && !group.hidden });
    }
    return rows;
  };
  const stop = element => {
    const motion = running.get(element);
    if (!motion) return;
    running.delete(element);
    motion.animation.cancel();
    motion.cleanup?.();
    if (!running.size) root.removeAttribute('data-tree-list-moving');
  };
  const play = (element, frame, from, to, timing, cleanup) => {
    const animation = element.animate([frame(from), frame(to)], { ...timing, fill: 'both' });
    running.set(element, { animation, from, to, cleanup });
    root.setAttribute('data-tree-list-moving', '');
    const finish = () => {
      if (running.get(element)?.animation === animation) stop(element);
    };
    animation.finished.then(finish, finish);
  };
  const refresh = () => { previous = measure(); };
  const update = () => {
    const next = measure();
    const changed = [];
    for (const [row, after] of next) {
      const before = previous.get(row);
      // Children newly revealed/hidden by an outer branch move with that group.
      if (!before?.group || before.group !== after.group || before.isOpen === after.isOpen) continue;
      changed.push({ row, ...after });
    }
    for (const element of running.keys()) {
      if (!root.contains(element) ||
          element.parentElement?.closest('[hidden],[inert]')) stop(element);
    }
    const beforeRows = previous;
    previous = next;
    if (!changed.length) return;
    const timing = readThemeTimingTokens(root, '--duration-medium', '--ease-move', {
      duration: '410ms', easing: view.getComputedStyle(root).getPropertyValue('--ease-standard').trim(),
    });
    if (!timing.duration) return;

    for (const [row, after] of next) {
      const before = beforeRows.get(row);
      if (!before || before.top === after.top) continue;
      const delta = before.top + currentValue(row, 0) - after.top;
      stop(row);
      if (delta) play(row, value => ({ translate: `0 ${value}px`, composite: 'add' }), delta, 0, timing);
    }
    for (const { row, group, isOpen } of changed) {
      const chevron = row.querySelector(':scope > .astryx-tree-list__marker > svg');
      if (chevron) {
        const angle = currentValue(chevron, isOpen ? 0 : 90);
        stop(chevron);
        play(chevron, value => ({ transform: `rotate(${value}deg)` }), angle, isOpen ? 90 : 0, timing);
      }
      const opacity = currentValue(group, isOpen ? 0 : 1);
      stop(group);
      if (isOpen) {
        play(group, value => ({ opacity: value }), opacity, 1, timing);
      } else {
        // Keep the paint for exit, but give up its layout and focus immediately.
        group.inert = true;
        group.setAttribute('data-tree-list-exiting', '');
        play(group, value => ({ opacity: value }), opacity, 0, timing, () => {
          group.removeAttribute('data-tree-list-exiting');
          group.inert = false;
        });
      }
    }
  };
  const reset = () => {
    for (const element of running.keys()) stop(element);
    refresh();
  };
  const resize = new view.ResizeObserver(refresh);
  resize.observe(root);
  touch.addEventListener('change', reset);
  reducedMotion.addEventListener('change', reset);
  refresh();
  return {
    update,
    dispose() {
      resize.disconnect();
      touch.removeEventListener('change', reset);
      reducedMotion.removeEventListener('change', reset);
      for (const element of running.keys()) stop(element);
      previous.clear();
    },
  };
};
