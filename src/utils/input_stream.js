// Meta Astryx utils/inputStream.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md. Requires shared_realm.js; adapter also uses node_type.js.
// Copies share channels and history, but never adopt an unrelated registry shape.
const inputStreamState = realmValue(sharedKey('input-stream', 1), () => ({
  streams: new WeakMap(),
  lastPointerTypes: new WeakMap(),
  lastMousePoints: new WeakMap(),
  downPresses: new WeakMap(),
}), value => value !== null && typeof value === 'object' &&
  ['streams', 'lastPointerTypes', 'lastMousePoints', 'downPresses']
    .every(name => value[name] instanceof WeakMap));
const INPUT_STREAM_NO_PRESSES = new Map();

// History reads never install listeners. Only delivered events update history.
function getLastPointerType(view) {
  return inputStreamState.lastPointerTypes.get(view) ?? null;
}

function getLastMousePoint(view) {
  return inputStreamState.lastMousePoints.get(view) ?? null;
}

// Read-only by contract, as in upstream; callers must not mutate this map.
function getDownPresses(view) {
  return inputStreamState.downPresses.get(view) ?? INPUT_STREAM_NO_PRESSES;
}

// One native window-capture channel per type. Only a first subscriber may claim
// by returning true. Unsubscribing is idempotent, including during dispatch.
function subscribeInput(view, type, listener, {cancels = false, first = false} = {}) {
  let channels = inputStreamState.streams.get(view);
  if (channels == null) {
    channels = new Map();
    inputStreamState.streams.set(view, channels);
  }
  let channel = channels.get(type);
  if (channel == null) {
    channel = {subscribers: [], native: null, lifetime: null};
    channels.set(type, channel);
  }
  const subscriber = {listener, cancels, isFirst: first};
  const firstLater = first ? channel.subscribers.findIndex(other => !other.isFirst) : -1;
  if (firstLater === -1) channel.subscribers.push(subscriber);
  else channel.subscribers.splice(firstLater, 0, subscriber);
  registerInputChannel(view, type, channel);
  let isSubscribed = true;
  return () => {
    if (!isSubscribed) return;
    isSubscribed = false;
    const current = inputStreamState.streams.get(view)?.get(type);
    if (current == null) return;
    const index = current.subscribers.indexOf(subscriber);
    if (index !== -1) current.subscribers.splice(index, 1);
    registerInputChannel(view, type, current);
    if (current.subscribers.length === 0) {
      inputStreamState.streams.get(view)?.delete(type);
      // Without an end channel, recorded presses may already have ended.
      if (type === 'pointerup' || type === 'pointercancel') {
        inputStreamState.downPresses.delete(view);
      }
    }
  };
}

function registerInputChannel(view, type, channel) {
  const wanted = channel.subscribers.length === 0
    ? null : channel.subscribers.some(subscriber => subscriber.cancels);
  const native = channel.native;
  if (native != null && native.cancels === wanted) return;
  if (native != null) {
    view.removeEventListener(type, native.listener, {capture: true});
    channel.native = null;
  }
  if (wanted == null) {
    channel.lifetime?.abort();
    channel.lifetime = null;
    return;
  }
  // The channel owns its lease across passivity switches. Individual consumer
  // aborts only unsubscribe; the last one ends this shared native lifetime.
  channel.lifetime ??= new view.AbortController();
  const listener = event => dispatchInputChannel(view, channel, event);
  view.addEventListener(type, listener, {capture: true, passive: !wanted, signal: channel.lifetime.signal});
  channel.native = {listener, cancels: wanted};
}

function dispatchInputChannel(view, channel, event) {
  // Record before even a claiming subscriber, so an opening hold sees this press.
  const {pointerType, clientX, clientY} = event;
  if (typeof pointerType === 'string' && pointerType !== '') {
    inputStreamState.lastPointerTypes.set(view, pointerType);
  }
  if (pointerType === 'mouse' && typeof clientX === 'number' && typeof clientY === 'number') {
    inputStreamState.lastMousePoints.set(view, {x: clientX, y: clientY});
  }
  if (pointerType === 'touch' || pointerType === 'pen') recordInputPress(view, event);
  // Additions wait for the next event; removals take effect immediately.
  for (const subscriber of [...channel.subscribers]) {
    if (!channel.subscribers.includes(subscriber)) continue;
    try {
      if (subscriber.listener(event) === true && subscriber.isFirst) return;
    } catch (error) {
      reportInputError(error);
    }
  }
}

function recordInputPress(view, event) {
  const {pointerId, clientX, clientY} = event;
  if (typeof pointerId !== 'number') return;
  let presses = inputStreamState.downPresses.get(view);
  if (event.type === 'pointerup' || event.type === 'pointercancel') {
    presses?.delete(pointerId);
    return;
  }
  if ((event.type !== 'pointerdown' &&
      !(event.type === 'pointermove' && presses?.has(pointerId) === true)) ||
      typeof clientX !== 'number' || typeof clientY !== 'number') return;
  if (presses == null) {
    presses = new Map();
    inputStreamState.downPresses.set(view, presses);
  }
  presses.set(pointerId, {x: clientX, y: clientY});
}

function reportInputError(error) {
  if (typeof globalThis.reportError === 'function') {
    globalThis.reportError(error);
    return;
  }
  queueMicrotask(() => { throw error; });
}

// Private compatibility adapter. Document callbacks retain their native phase:
// target cancellation and existing Window entrance guards must still precede
// them. A scoped shared-channel lease records history before those guards and
// lets Layer's first subscribers claim input. Window capture callbacks use the
// shared channel directly; Window bubble and element callbacks remain native.
// passive:true declares no cancellation; omitted/false permits preventDefault.
// The original Event and native currentTarget are retained. Return is ignored.
function listenInput(target, type, listener, options = {}) {
  const {capture = false, passive = false, once = false, signal} =
    typeof options === 'boolean' ? {capture: options} : options;
  let isListening = false;
  let stop = () => {};
  const cleanup = () => {
    if (!isListening) return;
    isListening = false;
    stop();
    signal?.removeEventListener('abort', cleanup);
  };
  if (signal?.aborted || listener == null) return cleanup;
  const isDoc = isDocument(target);
  const isWindow = target?.window === target;
  const view = isDoc ? target.defaultView : isWindow && capture ? target : null;
  const callback = event => {
    if (!isListening) return;
    // A Window blur/focus observer must not mistake a descendant's synthetic
    // bubbling event for window loss. Document boundaries stay native.
    if (isWindow && !capture && event.target !== target &&
        (type === 'blur' || type === 'focus')) return;
    if (once) cleanup();
    if (typeof listener === 'function') listener.call(target, event);
    else listener.handleEvent(event);
  };
  isListening = true;
  if (view != null && !isDoc) {
    stop = subscribeInput(view, type, callback, {cancels: !passive});
  } else {
    const stopHistory = view != null ? subscribeInput(view, type, () => {}) : () => {};
    try {
      target.addEventListener(type, callback, {capture, passive, signal});
    } catch (error) {
      stopHistory();
      isListening = false;
      throw error;
    }
    stop = () => {
      target.removeEventListener(type, callback, {capture});
      stopHistory();
    };
  }
  signal?.addEventListener('abort', cleanup, {once: true});
  return cleanup;
}
