// Adapted from Astryx useAnnounce. See THIRD_PARTY_NOTICES.md.
const announceRuntimeKey = Symbol.for('astryx.dioxus.use-announce.v2');
const isOpenModal = dialog => dialog?.isConnected && dialog.open && dialog.matches(':modal');
const enclosingModalDialog = element => {
  for (let dialog = element?.closest('dialog'); dialog; dialog = dialog.parentElement?.closest('dialog')) {
    if (isOpenModal(dialog)) return dialog;
  }
  return null;
};
const installAnnounce = () => {
  if (document[announceRuntimeKey]) return document[announceRuntimeKey];
  const hiddenStyle = 'position:absolute;width:1px;height:1px;margin:-1px;padding:0;'
    + 'overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;'
    + 'inset-block-start:0;inset-inline-start:0;pointer-events:none;user-select:none;';
  const states = new WeakMap();
  const route = element => {
    if (!element.isConnected) return null;
    const modal = enclosingModalDialog(element);
    const open = [...document.querySelectorAll('dialog')].filter(isOpenModal);
    if (!open.length) return document.body;
    if (!modal || modal.closest('[inert],[aria-hidden="true"],[hidden]')) return null;
    // Native showModal keeps focus in the active modal. With multiple native
    // modals and no provider presentation order, fail closed if focus cannot
    // identify it; never guess from document order or announce behind a modal.
    const focused = enclosingModalDialog(document.activeElement);
    if (open.length > 1 && focused !== modal) return null;
    if (focused && focused !== modal) return null;
    return modal;
  };
  const stateFor = (container, priority) => {
    let channels = states.get(container);
    if (!channels) states.set(container, channels = new Map());
    let state = channels.get(priority);
    if (state) {
      if (!state.target.isConnected) container.appendChild(state.target);
      return state;
    }
    const target = document.createElement('div');
    target.setAttribute(container === document.body
      ? 'data-astryx-live-region' : 'data-astryx-modal-live-region', priority);
    target.setAttribute('role', priority === 'assertive' ? 'alert' : 'status');
    target.setAttribute('aria-live', priority);
    target.setAttribute('aria-atomic', 'true');
    target.style.cssText = hiddenStyle;
    // Initially empty, persistent, and outside the caller's rendered content.
    container.appendChild(target);
    state = { target, container, shares: new Set(), frame: null, settleFrame: null, timer: null };
    channels.set(priority, state);
    return state;
  };
  const held = new Set();
  let observer = null;
  let sequence = 0;
  const wordsIn = state => [...new Set([...state.shares]
    .sort((a, b) => a.order - b.order).map(share => share.text))].join(' ');
  const detach = share => {
    if (share.state) share.state.shares.delete(share);
    else if (held.delete(share) && !held.size) {
      observer.disconnect();
      observer = null;
      document.removeEventListener('focusin', flushHeld);
    }
    share.state = null;
  };
  const release = share => {
    share.owner.delete(share);
    detach(share);
  };
  const cancelFrame = state => {
    if (state.frame !== null) cancelAnimationFrame(state.frame);
    if (state.settleFrame !== null) cancelAnimationFrame(state.settleFrame);
    state.frame = state.settleFrame = null;
  };
  const clearState = state => {
    cancelFrame(state);
    if (state.timer !== null) clearTimeout(state.timer);
    state.timer = null;
    for (const share of state.shares) release(share);
    state.target.textContent = '';
  };
  const updateText = state => {
    const text = wordsIn(state);
    if (state.target.textContent !== text) state.target.textContent = text;
  };
  const withdraw = share => {
    if (share.exposed || !share.owner.has(share)) return;
    const state = share.state;
    release(share);
    if (!state) return;
    if (!state.shares.size) clearState(state);
    else if (state.frame === null) updateText(state);
  };
  const schedule = state => {
    if (state.frame !== null) return;
    if (state.settleFrame !== null) cancelAnimationFrame(state.settleFrame);
    state.settleFrame = null;
    for (const share of state.shares) {
      if (share.exposed) release(share);
    }
    if (state.timer !== null) clearTimeout(state.timer);
    state.timer = null;
    state.target.textContent = '';
    state.frame = requestAnimationFrame(() => {
      state.frame = null;
      for (const share of [...state.shares]) recheck(share);
      if (!state.shares.size) return;
      updateText(state);
      // Explicit page announcements are exposed at the write. In-dialog
      // words remain withdrawable until the next frame, when exposure settles.
      if (state.container === document.body) {
        for (const share of state.shares) {
          if (share.delivery) share.exposed = true;
        }
      }
      state.settleFrame = requestAnimationFrame(() => {
        state.settleFrame = null;
        const count = state.shares.size;
        for (const share of [...state.shares]) {
          if (share.delivery && !share.exposed) recheck(share);
        }
        if (!state.shares.size) clearState(state);
        else if (state.shares.size !== count) updateText(state);
        for (const share of state.shares) release(share);
      });
      state.timer = setTimeout(() => {
        state.timer = null;
        state.target.textContent = '';
      }, 2000);
    });
  };
  const destination = share => {
    if (!share.isEligible()) return null;
    return share.delivery ? share.delivery.resolve() : route(share.element);
  };
  const recheck = share => {
    const container = destination(share);
    if (container === share.state?.container || (container === 'hold' && held.has(share))) return;
    // Existing internal writers intentionally discard rather than forward
    // their transient text if the route changes before the write.
    if (!container || !share.delivery) release(share);
    else {
      detach(share);
      enqueue(share, container);
    }
  };
  const flushHeld = () => {
    for (const share of [...held]) recheck(share);
  };
  const joinRepeats = (share, repeats) => {
    // A duplicate retains the first occurrence's place if one holder withdraws.
    for (const other of repeats) share.order = Math.min(share.order, other.order);
    for (const other of repeats) other.order = share.order;
  };
  const enqueue = (share, container) => {
    if (container === 'hold') {
      joinRepeats(share, [...held].filter(other => other.text === share.text &&
        other.priority === share.priority && other.delivery.origin === share.delivery.origin));
      held.add(share);
      if (!observer) {
        observer = new MutationObserver(flushHeld);
        observer.observe(document.body, {subtree: true, childList: true, attributes: true,
          attributeFilter: ['open', 'inert', 'aria-hidden', 'hidden', 'data-open']});
        document.addEventListener('focusin', flushHeld);
      }
      return;
    }
    const state = stateFor(container, share.priority);
    joinRepeats(share, [...state.shares].filter(other => other.text === share.text));
    share.state = state;
    state.shares.add(share);
    schedule(state);
  };
  const clear = (delivery, priority) => {
    const origin = delivery.origin;
    const container = origin?.matches(':modal') ? origin : delivery.resolve();
    const state = states.get(container)?.get(priority);
    if (state) clearState(state);
    for (const share of [...held]) {
      if (share.delivery.origin === origin && share.priority === priority) release(share);
    }
  };
  const runtime = {
    createAnnouncer(deliveryFor) {
      const shares = new Set();
      let isDisposed = false;
      let previous = null;
      const withdrawPending = () => {
        for (const share of shares) withdraw(share);
      };
      return {
        prepare(element, priority = 'polite') {
          if (isDisposed) return;
          const container = deliveryFor ? deliveryFor(element).resolve() : route(element);
          if (container && container !== 'hold') stateFor(container, priority);
        },
        announce(element, text, isEligible, priority = 'polite', hasReplace = false) {
          if (isDisposed || !isEligible()) return;
          if (hasReplace && previous) withdraw(previous);
          previous = null;
          const delivery = deliveryFor?.(element);
          if (!text) {
            if (delivery) clear(delivery, priority);
            return;
          }
          const share = { element, text, isEligible, delivery, priority, owner: shares,
            order: ++sequence, state: null, exposed: false };
          const container = destination(share);
          if (!container) return;
          shares.add(share);
          if (hasReplace) previous = share;
          enqueue(share, container);
        },
        withdrawPending,
        dispose() {
          isDisposed = true;
          previous = null;
          for (const share of shares) {
            // A dismissal can remove the caller before its explicit outcome
            // reaches the exposed channel. Retain only those modal receipts.
            if (!share.delivery?.origin) withdraw(share);
          }
        },
      };
    },
  };
  document[announceRuntimeKey] = runtime;
  return runtime;
};
