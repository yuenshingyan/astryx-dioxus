// Presentation-only adaptation of meta/astryx
// 476a3153417dbf75c565f7df05b0784e94ddd59e, Layer/holdEntranceInput.ts.
// Copyright (c) Meta Platforms, Inc. and affiliates.

/**
 * Hold touch/pen input until every finite running entrance finishes, rejection,
 * a caller cap, or manual release. Returns null without a coarse-primary entrance.
 * Callers release on close/unmount and before reopening; release is idempotent.
 */
function holdEntranceInput(layer, {isModal = true, entrance = layer, capMs} = {}) {
  if (!isElement(layer)) {
    throw new TypeError('An entrance input hold requires a layer Element');
  }
  if (typeof isModal !== 'boolean' ||
      (capMs != null && (typeof capMs !== 'number' || !Number.isFinite(capMs) || capMs < 0))) {
    throw new TypeError('Entrance input hold requires a boolean isModal and a finite nonnegative capMs');
  }
  if (entrance == null || typeof entrance.getAnimations !== 'function') return null;
  // Flush styles before selecting this opening's animations, not a later reopen.
  const animations = entrance.getAnimations().filter(animation => {
    if (animation.playState !== 'running') return false;
    const end = animation.effect?.getComputedTiming().endTime;
    return typeof end === 'number' && Number.isFinite(end);
  });
  if (animations.length === 0 || !isCoarsePointer(layer.ownerDocument.defaultView)) {
    return null;
  }
  const ended = Promise.all(animations.map(async animation => animation.finished));
  let timer;
  let finishCap;
  const capped = capMs == null ? ended : Promise.race([
    ended,
    new Promise(resolve => {
      finishCap = resolve;
      timer = setTimeout(resolve, capMs);
    }),
  ]);
  const releaseHold = holdInput(layer, {
    until: capped,
    scope: isModal ? 'viewport' : 'surface',
  });
  let isReleased = false;
  const release = () => {
    if (isReleased) return;
    isReleased = true;
    if (timer !== undefined) clearTimeout(timer);
    releaseHold();
    // Also settle the cap branch after early release; late animation settlement
    // is still observed, but cannot release a subsequent hold.
    finishCap?.();
  };
  void capped.then(release, release);
  return release;
}
