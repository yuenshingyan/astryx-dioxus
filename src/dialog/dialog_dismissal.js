// Dialog-owned native close-request channel. The Layer stack owns Escape.
import {LayerDismissalController} from '../layer/use_layer_dismissal.js';
import {dispatchLayerEscapeKeyDown} from '../layer/layer_stack.js';

export class DialogDismissalController {
  #dialog;
  #requestClose;
  #dismissal;
  #isActive = false;
  #behavior = 'close';

  constructor(dialog, requestClose) {
    this.#dialog = dialog;
    this.#requestClose = requestClose;
    this.#dismissal = new LayerDismissalController({
      getContainer: () => this.#dialog,
      isPresent: () => this.#dialog.open,
      onDismiss: () => this.#requestCancel(),
    });
    dialog.addEventListener('cancel', this.#onCancel);
    dialog.addEventListener('keydown', this.#onKeyDown);
  }

  setOptions(isOpen, isInline, isRequired, depth) {
    this.#isActive = isOpen && !isInline;
    this.#behavior = isRequired ? 'block' : 'close';
    this.#dismissal.setOptions(isOpen, depth, this.#behavior, !isInline, this.#dialog.ownerDocument);
  }

  #requestCancel() {
    // Existing Dialog consumers observe cancel requests as well as controlled
    // state changes. Route the stack's decision through that same owned channel
    // without allowing a second native Escape close-watcher action.
    if (typeof this.#dialog.requestClose === 'function') {
      this.#dialog.requestClose();
    } else {
      const event = this.#dialog.ownerDocument.createEvent('Event');
      event.initEvent('cancel', false, true);
      this.#dialog.dispatchEvent(event);
    }
  }

  #onKeyDown = event => {
    // Preserve required-dialog prevention at its native boundary, but let a
    // registered child above this dialog own the press. The shared dispatcher
    // still makes the decision; there is no second dismissal registry.
    if (this.#isActive && this.#behavior === 'block' && this.#dismissal.isTopmost()) {
      dispatchLayerEscapeKeyDown(event);
    }
  };

  #onCancel = event => {
    // A file picker may emit its own bubbling cancel event.
    if (event.target !== this.#dialog) return;
    event.preventDefault();
    if (this.#isActive && this.#behavior === 'close' && this.#dismissal.shouldDismissOnCloseRequest()) {
      this.#requestClose();
    }
  };

  dispose() {
    this.#dialog.removeEventListener('cancel', this.#onCancel);
    this.#dialog.removeEventListener('keydown', this.#onKeyDown);
    this.#dismissal.dispose();
    this.#isActive = false;
  }
}
