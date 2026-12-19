// Adapted from Meta Astryx useFocusTrap at 476a3153417dbf75c565f7df05b0784e94ddd59e.
import {LayerDismissalController} from '../../layer/use_layer_dismissal.js';

const FOCUSABLE = 'button, a[href], area[href], input:not([type="hidden"]), select, textarea, ' +
  '[tabindex], [contenteditable], audio[controls], video[controls], iframe, details > summary:first-child';
const activeRoots = new WeakSet();

function focusableElements(root) {
  const view = root.ownerDocument.defaultView;
  if (!view) return [];
  return [...root.querySelectorAll(FOCUSABLE)].filter(element => {
    if (typeof element.focus !== 'function' || element.matches(':disabled') ||
        element.closest('[hidden], [inert], [aria-hidden="true"]')) return false;
    if (element.hasAttribute('tabindex') && element.tabIndex < 0) return false;
    if (element.matches('[contenteditable]') && !element.matches('[tabindex]') &&
        (!element.isContentEditable || element.parentElement?.isContentEditable)) return false;
    return (element.getClientRects().length > 0 || element.matches('area[href]')) &&
      view.getComputedStyle(element).visibility === 'visible';
  });
}

function tabStops(elements, active) {
  return elements.filter(element => {
    if (!element.matches('input[type="radio"]') || !element.name) return true;
    const sameGroup = other => other.matches('input[type="radio"]') &&
      element.name === other.name && element.form === other.form;
    if (sameGroup(active)) return element === active;
    return element.checked || !elements.some(other => sameGroup(other) && other.checked);
  // Stable sort preserves DOM order within equal priorities, including zero.
  }).sort((a, b) => tabPriority(a) - tabPriority(b));
}

function tabPriority(element) {
  return element.tabIndex > 0 ? element.tabIndex : Number.MAX_SAFE_INTEGER;
}

function focus(element) {
  if (!element?.isConnected || typeof element.focus !== 'function') return false;
  element.focus();
  return element.ownerDocument.activeElement === element;
}

function precedes(a, b) {
  return (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
}

export class FocusTrapController {
  #root;
  #doc;
  #dismissal;
  #activation = null;
  #pendingTab = null;

  constructor(root, onEscape) {
    this.#root = root;
    this.#doc = root.ownerDocument;
    this.#dismissal = new LayerDismissalController({
      getContainer: () => this.#root,
      // Preserve this public hook's focus-inside Escape contract. The shared
      // stack still arbitrates among this trap and layers above its content.
      isPresent: () => this.#root.contains(this.#doc.activeElement),
      onDismiss: onEscape,
    });
  }

  setOptions(isActive, hasEscape, depth = 0) {
    this.#dismissal.setOptions(isActive && hasEscape, depth, 'close', true, this.#root.ownerDocument);
    if (isActive && !this.#activation) {
      const opener = this.#doc.activeElement;
      this.#activation = {opener, hadFocusInside: this.#root.contains(opener)};
      activeRoots.add(this.#root);
      this.#doc.addEventListener('keydown', this.#onKeyDown);
      this.#doc.addEventListener('focusin', this.#onFocusIn, true);
      this.#doc.addEventListener('pointerdown', this.#clearPendingTab, true);
    } else if (!isActive && this.#activation) {
      const {opener, hadFocusInside} = this.#activation;
      this.#activation = null;
      activeRoots.delete(this.#root);
      this.#clearPendingTab();
      this.#doc.removeEventListener('keydown', this.#onKeyDown);
      this.#doc.removeEventListener('focusin', this.#onFocusIn, true);
      this.#doc.removeEventListener('pointerdown', this.#clearPendingTab, true);
      const active = this.#doc.activeElement;
      if (hadFocusInside && (!active || active === this.#doc.body ||
          active === this.#doc.documentElement || this.#root.contains(active))) {
        focus(opener);
      }
    }
  }

  focusFirst() {
    return focusableElements(this.#root).some(focus);
  }

  #clearPendingTab = () => {
    if (!this.#pendingTab) return;
    this.#doc.defaultView?.clearTimeout(this.#pendingTab.timeout);
    this.#pendingTab = null;
  };

  #onFocusIn = event => {
    const pending = this.#pendingTab;
    this.#clearPendingTab();
    if (this.#root.contains(event.target)) {
      this.#activation.hadFocusInside = true;
    } else if (pending) {
      // Only this Tab's native default action can trigger a redirect. A later
      // click or programmatic focus move belongs to the page.
      focus(pending.target) || focus(pending.origin);
    }
  };

  #onKeyDown = event => {
    if (event.key !== 'Tab') return;
    this.#clearPendingTab();
    const active = this.#doc.activeElement;
    if (event.defaultPrevented || !this.#root.contains(active) ||
        !this.#root.contains(event.target)) return;
    for (let node = active; node !== this.#root; node = node.parentElement) {
      if (activeRoots.has(node) || node.matches('dialog[open]')) return;
    }

    if (event.ctrlKey || event.metaKey) return;
    const stops = tabStops(focusableElements(this.#root), active);
    if (!stops.length) {
      event.preventDefault();
      return;
    }
    const backward = event.shiftKey;
    const boundary = backward ? stops[0] : stops.at(-1);
    const target = backward ? stops.at(-1) : stops[0];
    const atEdge = active === boundary || active === this.#root ||
      (!stops.includes(active) && (backward ? precedes(active, boundary) : precedes(boundary, active)));
    if (atEdge && focus(target)) {
      event.preventDefault();
      return;
    }

    // Let the browser handle movement within the region, but recover if its
    // actual next stop falls outside (for example, interleaved tabindex order).
    this.#pendingTab = {
      target, origin: active, timeout: this.#doc.defaultView?.setTimeout(this.#clearPendingTab, 0),
    };
  };
}
