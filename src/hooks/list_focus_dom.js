// Adapted from Astryx hooks/useListFocus.ts. See THIRD_PARTY_NOTICES.md.
const textInputTypes = new Set(['text', 'search', 'url', 'tel', 'email', 'password', 'number']);

function isDisabled(item) {
  return item.matches(':disabled,[disabled],[aria-disabled="true"]');
}

function stepFor(root, orientation, key) {
  if (orientation !== 'horizontal') {
    if (key === 'ArrowDown') return 1;
    if (key === 'ArrowUp') return -1;
  }
  if (orientation !== 'vertical' && (key === 'ArrowLeft' || key === 'ArrowRight')) {
    const isRtl = root.ownerDocument.defaultView.getComputedStyle(root).direction === 'rtl';
    return (key === 'ArrowLeft') === isRtl ? 1 : -1;
  }
  return 0;
}

function defersToEditor(target, event) {
  if (!target) return false;
  // Protect even empty editors; there is no reliable visual boundary for rich text.
  if (target.isContentEditable) return true;
  if (target.tagName !== 'TEXTAREA' &&
      !(target.tagName === 'INPUT' && textInputTypes.has(target.type))) return false;
  const {selectionStart, selectionEnd, value} = target;
  if (event.shiftKey || selectionStart === null || selectionStart !== selectionEnd) return true;
  switch (event.key) {
    case 'ArrowUp': case 'Home': return selectionStart > 0;
    case 'ArrowDown': case 'End': return selectionStart < value.length;
    case 'ArrowLeft': case 'ArrowRight': {
      const isRtl = target.ownerDocument.defaultView.getComputedStyle(target).direction === 'rtl';
      const towardsEnd = (event.key === 'ArrowLeft') === isRtl;
      return towardsEnd ? selectionStart < value.length : selectionStart > 0;
    }
    default: return false;
  }
}

function adjacent(items, start, step, wrap) {
  for (let i = 0, index = start; i < items.length; ++i, index += step) {
    if (index < 0 || index >= items.length) {
      if (!wrap) break;
      index = (index + items.length) % items.length;
    }
    if (!isDisabled(items[index])) return index;
  }
  return -1;
}

function pageTarget(root, items, current, step) {
  const enabled = items.map((item, index) => isDisabled(item) ? -1 : index).filter(index => index >= 0);
  if (!enabled.length) return -1;
  const first = enabled[0];
  const last = enabled[enabled.length - 1];
  if (root.scrollHeight <= root.clientHeight ||
      ['visible', 'clip'].includes(root.ownerDocument.defaultView.getComputedStyle(root).overflowY)) {
    return step === 1 ? last : first;
  }
  if (current === -1 && step === -1) return first;

  const visible = () => {
    const top = root.getBoundingClientRect().top + root.clientTop;
    const bottom = top + root.clientHeight;
    return enabled.filter(index => {
      const rect = items[index].getBoundingClientRect();
      return rect.height > 0 && rect.top >= top - 0.5 && rect.bottom <= bottom + 0.5;
    });
  };
  const edge = indices => step === 1 ? indices[indices.length - 1] : indices[0];
  const isAhead = index => index !== undefined && (current === -1 || (index - current) * step > 0);
  let indices = visible();
  if (isAhead(edge(indices))) return edge(indices);
  if (current === (step === 1 ? last : first)) return current;

  // Measure the next viewport in this key event, even with CSS smooth scrolling.
  root.scrollTo({top: root.scrollTop + step * root.clientHeight, behavior: 'instant'});
  indices = visible();
  if (isAhead(edge(indices))) return edge(indices);
  // Tall or variable-height rows may leave no fully visible candidate after scrolling.
  const ahead = enabled.filter(isAhead);
  return (step === 1 ? ahead : ahead.reverse())[Math.max(0, indices.length - 1)] ??
    (step === 1 ? last : first);
}

export class ListFocusController {
  #root;
  #items;
  #boundary;
  #orientation;
  #wrap;
  #hasHomeEnd;
  #hasPaging;
  #hasRoving;
  #hasCaretGuard;
  #observer;
  #tabStop;
  #saved = new Map();

  constructor(root) {
    this.#root = root;
  }

  setNavigation(orientation, wrap, hasHomeEnd, hasPaging, hasCaretGuard) {
    this.#orientation = orientation;
    this.#wrap = wrap;
    this.#hasHomeEnd = hasHomeEnd;
    this.#hasPaging = hasPaging;
    this.#hasCaretGuard = hasCaretGuard;
  }

  setItems(items, boundary, hasRoving) {
    const valid = selector => {
      try { this.#root.matches(selector); return true; }
      catch { return false; }
    };
    this.#items = valid(items) ? items : null;
    // An invalid boundary must not silently broaden ownership to a nested level.
    this.#boundary = boundary == null || valid(boundary) ? boundary : false;
    this.#hasRoving = hasRoving;
    if (!hasRoving) {
      this.disconnect();
      return;
    }
    if (!this.#observer) {
      this.#observer = new MutationObserver(() => this.#sync());
      this.#observer.observe(this.#root, {childList: true, subtree: true, attributes: true});
    }
    this.#sync();
  }

  disconnect() {
    this.#observer?.disconnect();
    this.#observer = undefined;
    this.#tabStop = undefined;
    for (const [item, value] of this.#saved) this.#restore(item, value);
    this.#saved.clear();
  }

  #restore(item, value) {
    if (value === null) item.removeAttribute('tabindex');
    else item.setAttribute('tabindex', value);
  }

  #owns(target) {
    return this.#boundary == null || (this.#boundary !== false &&
      target?.closest?.(this.#boundary) === this.#root);
  }

  ownsEvent(event) {
    return this.#owns(event.target);
  }

  getItems() {
    if (this.#items == null) return [];
    const {defaultView} = this.#root.ownerDocument;
    return [...this.#root.querySelectorAll(this.#items)].filter(item => {
      if (!(item instanceof defaultView.HTMLElement) || !this.#owns(item)) return false;
      const hidden = item.closest('[hidden],[inert]');
      return !hidden || hidden === this.#root || !this.#root.contains(hidden);
    });
  }

  #sync(preferred) {
    const items = this.getItems();
    const owned = new Set(items);
    for (const [item, value] of this.#saved) {
      if (!owned.has(item)) {
        this.#restore(item, value);
        this.#saved.delete(item);
      }
    }
    const enabled = items.filter(item => !isDisabled(item));
    this.#tabStop = [preferred, this.#tabStop].find(item => enabled.includes(item)) ??
      enabled.find(item => item.getAttribute('tabindex') === '0') ?? enabled[0];
    for (const item of items) {
      if (!this.#saved.has(item)) this.#saved.set(item, item.getAttribute('tabindex'));
      const value = item === this.#tabStop ? '0' : '-1';
      if (item.getAttribute('tabindex') !== value) item.setAttribute('tabindex', value);
    }
    // Our own writes should not schedule more repairs, even if a selector tests tabindex.
    this.#observer?.takeRecords();
  }

  #active() { return this.#root.ownerDocument.activeElement; }

  #current(items) {
    const active = this.#active();
    if (!this.#owns(active)) return -1;
    const index = items.indexOf(active);
    return index >= 0 ? index : items.findIndex(item => item.contains(active));
  }

  handleFocus() {
    if (!this.#hasRoving || !this.#owns(this.#active())) return;
    const items = this.getItems();
    this.#sync(items[this.#current(items)]);
  }

  #focus(target) {
    if (!target) return false;
    if (this.#hasRoving) this.#sync(); // A freshly mounted generic target needs a tabindex before focus.
    target.focus();
    const focused = this.#active() === target;
    if (focused && this.#hasRoving) this.#sync(target);
    return focused;
  }

  focusItem(index) {
    const items = this.getItems();
    this.#focus(items[Math.max(0, Math.min(index, items.length - 1))]);
  }

  #focusEdge(step) {
    const items = this.getItems();
    let index = step === 1 ? 0 : items.length - 1;
    for (; index >= 0 && index < items.length; index += step) {
      if (!isDisabled(items[index]) && this.#focus(items[index])) return true;
    }
    return false;
  }

  focusFirst() { return this.#focusEdge(1); }
  focusLast() { return this.#focusEdge(-1); }

  handleKeyDown(event, hasEscape) {
    if (event.defaultPrevented || event.isComposing || event.ctrlKey || event.altKey || event.metaKey ||
        !this.ownsEvent(event)) return false;
    const {key} = event;
    if (key === 'Escape') {
      if (hasEscape) event.preventDefault();
      return hasEscape;
    }
    const step = stepFor(this.#root, this.#orientation, key);
    const homeEnd = this.#hasHomeEnd && (key === 'Home' || key === 'End');
    const paging = this.#hasPaging && (key === 'PageUp' || key === 'PageDown');
    if (!step && !homeEnd && !paging) return false;
    if (this.#hasCaretGuard &&
        (defersToEditor(event.target, event) || defersToEditor(this.#active(), event))) return false;

    event.preventDefault();
    const items = this.getItems();
    const current = this.#current(items);
    if (step) {
      const start = current < 0 ? (step === 1 ? 0 : items.length - 1) : current + step;
      this.#focus(items[adjacent(items, start, step, this.#wrap)]);
    } else if (paging) {
      const target = pageTarget(this.#root, items, current, key === 'PageDown' ? 1 : -1);
      if (target !== current) this.#focus(items[target]);
    } else {
      this.#focusEdge(key === 'Home' ? 1 : -1);
    }
    return true;
  }
}
