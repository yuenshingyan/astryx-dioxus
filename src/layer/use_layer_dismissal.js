// Adapted from Meta Astryx Layer/useLayerDismissal.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. The component owner calls dispose.
import {isTextComposing, isTopmostLayer, registerLayer} from './layer_stack.js';

// The lifecycle adapter keeps the upstream registration identity separate from
// the DOM host and callback identities. The stack alone owns Escape listeners.
export class LayerDismissalController {
  #callbacks;
  #token;
  #unregister;
  #configuration;

  constructor(callbacks) {
    this.#callbacks = callbacks;
  }

  setCallbacks(callbacks) {
    this.#callbacks = callbacks;
  }

  setOptions(isActive, depth, behavior = 'close', isEnabled = true, registrationKey = null) {
    if (!Number.isSafeInteger(depth) || depth < 0) {
      throw new RangeError('Layer dismissal depth must be a nonnegative safe integer');
    }
    if (behavior !== 'close' && behavior !== 'block') {
      throw new TypeError('Layer dismissal behavior must be close or block');
    }
    const isRegistered = isActive && isEnabled;
    const previous = this.#configuration;
    if (previous && previous.isRegistered === isRegistered && previous.depth === depth &&
        previous.behavior === behavior && previous.registrationKey === registrationKey) return;
    if (!isRegistered) {
      this.#unregister?.();
      this.#unregister = undefined;
      this.#configuration = {isRegistered, depth, behavior, registrationKey};
      this.#token = undefined;
      return;
    }
    const token = previous?.isRegistered ? this.#token : {};
    // Keep the document continuously registered while an active layer changes
    // options. Removing its last entry first would clear a running composition
    // and detach listeners, allowing a native close request through mid-IME.
    const replacement = registerLayer({
      token,
      depth,
      behavior,
      getContainer: () => this.#callbacks.getContainer?.() ?? null,
      isPresent: () => this.#callbacks.isPresent?.() ?? true,
      dismiss: () => this.#callbacks.onDismiss(),
    });
    this.#unregister?.();
    this.#unregister = replacement;
    this.#token = token;
    this.#configuration = {isRegistered, depth, behavior, registrationKey};
  }

  isTopmost() {
    return Boolean(this.#configuration?.isRegistered && isTopmostLayer(this.#token));
  }

  shouldDismissOnCloseRequest() {
    return !isTextComposing() && this.isTopmost();
  }

  dispose() {
    this.#unregister?.();
    this.#unregister = undefined;
    this.#configuration = undefined;
    this.#token = undefined;
  }
}
