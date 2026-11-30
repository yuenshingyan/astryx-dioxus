// Adapted from Astryx hooks/useTreeFocus.ts. See THIRD_PARTY_NOTICES.md.
const treeSelector = '[role="tree"]';
const defaultItemSelector = '[role="treeitem"]';
const navigationKeys = new Set(['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'Enter', ' ']);

let createTypeahead;
export function createTreeFocus(root, typeaheadSource) {
  // Reuse the classic scripts bundled by TreeList. Only static library source
  // is compiled here, never selector, label, or key data from the caller.
  createTypeahead ??= new Function(`${typeaheadSource}\nreturn createTreeTypeahead;`)();
  return new TreeFocusController(root);
}

class TreeFocusController {
  #root;
  #selector = defaultItemSelector;
  #hasRoving = false;
  #hasTypeahead = true;
  #observer;
  #tabStop;
  #originalTabs = new Map();
  #typeahead;
  #disabledOverride;
  #levelOverride;
  #onToggleExpand;
  #onActivate;
  #onActiveChange;

  constructor(root) {
    this.#root = root;
    this.#resetTypeahead();
  }

  setCallbacks(isDisabled, getLevel, onToggleExpand, onActivate, onActiveChange) {
    this.#disabledOverride = isDisabled;
    this.#levelOverride = getLevel;
    this.#onToggleExpand = onToggleExpand;
    this.#onActivate = onActivate;
    this.#onActiveChange = onActiveChange;
  }

  configure(selector = defaultItemSelector, hasRoving = false, hasTypeahead = true) {
    if (selector !== this.#selector || hasTypeahead !== this.#hasTypeahead) this.#resetTypeahead();
    try {
      this.#root.matches(selector);
      this.#selector = selector;
    } catch {
      this.#selector = null;
    }
    this.#hasTypeahead = hasTypeahead;
    this.#hasRoving = hasRoving;
    if (!hasRoving) {
      this.disconnect();
      return;
    }
    if (!this.#observer) {
      const {MutationObserver} = this.#root.ownerDocument.defaultView;
      this.#observer = new MutationObserver(() => this.#sync());
      this.#observer.observe(this.#root, {subtree: true, childList: true, attributes: true});
    }
    this.#sync();
  }

  disconnect() {
    this.#observer?.disconnect();
    this.#observer = undefined;
    this.#tabStop = undefined;
    for (const [item, value] of this.#originalTabs) this.#setTabIndex(item, value);
    this.#originalTabs.clear();
  }

  #resetTypeahead() {
    this.#typeahead = createTypeahead({
      isDisabled: item => this.#isDisabled(item),
      getLabel: item => item.textContent ?? '',
    });
  }

  #owns(target) {
    return target?.closest?.(treeSelector) === this.#root;
  }

  #items() {
    if (!this.#selector) return [];
    const {HTMLElement} = this.#root.ownerDocument.defaultView;
    return [...this.#root.querySelectorAll(this.#selector)]
      .filter(item => item instanceof HTMLElement && this.#owns(item));
  }

  #visible(items) {
    const {defaultView} = this.#root.ownerDocument;
    return items.filter(item => !item.closest('[hidden], [inert]') && item.getClientRects().length &&
      defaultView.getComputedStyle(item).visibility === 'visible');
  }

  #isDisabled(item) {
    return this.#disabledOverride?.(item) ??
      (item.hasAttribute('data-tree-disabled') || item.getAttribute('aria-disabled') === 'true');
  }

  #level(item) {
    const level = this.#levelOverride?.(item) ?? Number(item.getAttribute('aria-level'));
    return Number.isInteger(level) && level > 0 ? level : 1;
  }

  #current(target, items) {
    if (!this.#selector || !this.#owns(target)) return -1;
    return items.indexOf(target.closest(this.#selector));
  }

  #setTabIndex(item, value) {
    if (item.getAttribute('tabindex') === value) return;
    if (value === null) item.removeAttribute('tabindex');
    else item.setAttribute('tabindex', value);
  }

  #sync(preferred) {
    const items = this.#items();
    const owned = new Set(items);
    for (const [item, value] of this.#originalTabs) {
      if (owned.has(item)) continue;
      this.#setTabIndex(item, value);
      this.#originalTabs.delete(item);
    }
    const enabled = this.#visible(items).filter(item => !this.#isDisabled(item));
    this.#tabStop = [preferred, this.#tabStop].find(item => enabled.includes(item)) ??
      enabled.find(item => item.getAttribute('tabindex') === '0') ?? enabled[0];
    for (const item of items) {
      if (!this.#originalTabs.has(item)) this.#originalTabs.set(item, item.getAttribute('tabindex'));
      this.#setTabIndex(item, item === this.#tabStop ? '0' : '-1');
    }
    this.#observer?.takeRecords();
  }

  handleFocus() {
    if (!this.#hasRoving) return;
    const items = this.#visible(this.#items());
    const index = this.#current(this.#root.ownerDocument.activeElement, items);
    if (index >= 0) this.#sync(items[index]);
  }

  #focus(item) {
    if (!item || this.#isDisabled(item)) return false;
    if (this.#hasRoving) this.#sync(); // New generic elements may not yet have a tabindex.
    const doc = this.#root.ownerDocument;
    const previous = doc.activeElement;
    item.focus();
    if (doc.activeElement !== item) return false;
    if (this.#hasRoving) this.#sync(item);
    if (previous !== item) this.#onActiveChange?.(item.dataset.treeId);
    return true;
  }

  #focusFrom(items, index, step) {
    for (; index >= 0 && index < items.length; index += step) {
      if (this.#focus(items[index])) return true;
    }
    return false;
  }

  focusFirst() { return this.#focusFrom(this.#visible(this.#items()), 0, 1); }

  focusLast() {
    const items = this.#visible(this.#items());
    return this.#focusFrom(items, items.length - 1, -1);
  }

  #toggle(id) {
    if (id !== undefined) this.#onToggleExpand?.(id);
  }

  handleKeyDown(event) {
    if (event.defaultPrevented || event.isComposing || event.ctrlKey || event.altKey || event.metaKey ||
        !this.#owns(event.target)) return false;
    const items = this.#visible(this.#items());
    if (!items.length) return false;
    const index = this.#current(this.#root.ownerDocument.activeElement, items);
    const current = items[index];
    let {key} = event;
    if (!navigationKeys.has(key)) {
      const match = this.#hasTypeahead ? this.#typeahead(event, items, index) : undefined;
      if (!match) return false;
      event.preventDefault();
      this.#focus(match);
      return true;
    }
    if ((key === 'ArrowLeft' || key === 'ArrowRight') &&
        this.#root.ownerDocument.defaultView.getComputedStyle(this.#root).direction === 'rtl') {
      key = key === 'ArrowLeft' ? 'ArrowRight' : 'ArrowLeft';
    }
    switch (key) {
      case 'ArrowUp':
        event.preventDefault();
        this.#focusFrom(items, index < 0 ? items.length - 1 : index - 1, -1);
        break;
      case 'ArrowDown':
        event.preventDefault();
        this.#focusFrom(items, index + 1, 1);
        break;
      case 'Home':
        event.preventDefault();
        this.#focusFrom(items, 0, 1);
        break;
      case 'End':
        event.preventDefault();
        this.#focusFrom(items, items.length - 1, -1);
        break;
      default: {
        if (!current || this.#isDisabled(current)) return false;
        event.preventDefault();
        const expanded = current.getAttribute('aria-expanded');
        const id = current.dataset.treeId;
        if ((key === 'ArrowRight' && expanded === 'false') || (key === 'ArrowLeft' && expanded === 'true')) {
          this.#toggle(id);
        } else if (key === 'ArrowRight' && expanded === 'true') {
          const level = this.#level(current);
          for (const candidate of items.slice(index + 1)) {
            const depth = this.#level(candidate);
            if (depth <= level) break;
            if (depth === level + 1 && this.#focus(candidate)) break;
          }
        } else if (key === 'ArrowLeft') {
          // A disabled parent is not a reason to jump to a different branch.
          const level = this.#level(current);
          this.#focus(items.slice(0, index).findLast(item => this.#level(item) < level));
        } else if (key === 'Enter' || key === ' ') {
          if (this.#onActivate?.(current, id) !== true && expanded !== null) this.#toggle(id);
        }
        break;
      }
    }
    return true;
  }
}
