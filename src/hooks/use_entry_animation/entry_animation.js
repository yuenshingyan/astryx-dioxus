// Adapted from Astryx useEntryAnimation. See THIRD_PARTY_NOTICES.md.

export class EntryPaintGate {
  #isReady = false;
  #frame = null;

  isReady() {
    return this.#isReady;
  }

  arm() {
    if (this.#isReady || this.#frame !== null) return;
    // The root calls this after its initial commit. In particular a delayed
    // hydration must not infer eligibility from a page that already painted
    // until the original components have taken their snapshots.
    if (window.performance.getEntriesByName('first-paint', 'paint').length) {
      this.#isReady = true;
      return;
    }
    this.#frame = window.requestAnimationFrame(() => {
      this.#frame = window.requestAnimationFrame(() => {
        this.#frame = null;
        this.#isReady = true;
      });
    });
  }

  cancel() {
    if (this.#frame !== null) window.cancelAnimationFrame(this.#frame);
    this.#frame = null;
  }
}

const transforms = {
  slideDown: ['translateY(calc(-1 * var(--spacing-2)))', 'translateY(0)'],
  slideUp: ['translateY(var(--spacing-2))', 'translateY(0)'],
  scaleIn: ['scale(0.95)', 'scale(1)'],
};

export function playEntryAnimation(node, preset) {
  const view = node.ownerDocument.defaultView;
  // Dioxus retains the hydration marker on server-rendered mounted nodes.
  // This also guards streamed nodes that hydrate after the root has armed.
  if (!node.isConnected || !view || node.hasAttribute('data-node-hydration')
      || view.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

  const style = view.getComputedStyle(node);
  const duration = style.getPropertyValue('--duration-fast-max').trim();
  const easing = style.getPropertyValue('--ease-standard').trim();
  const time = /^(\d+(?:\.\d+)?|\.\d+)(ms|s)$/.exec(duration);
  if (!time || !easing) return;

  const keyframes = {opacity: [0, 1]};
  if (preset !== 'fadeIn') keyframes.transform = transforms[preset];
  node.animate(keyframes, {
    duration: Number(time[1]) * (time[2] === 's' ? 1000 : 1),
    easing,
    fill: 'backwards',
  });
}
