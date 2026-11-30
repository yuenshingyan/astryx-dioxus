// Adapted from Astryx hooks/useGridFocus.ts. See THIRD_PARTY_NOTICES.md.
const defaultSelector = 'button:not([disabled]), [tabindex]:not([tabindex="-1"])';

export class GridFocusController {
  #root;
  #isFocusable;
  #resolve;
  #onBoundary;
  #columns = 0;
  #selector;
  #observer;
  #managed = new Map();

  constructor(root, isFocusable, resolve, onBoundary) {
    this.#root = root;
    this.#isFocusable = isFocusable;
    this.#resolve = resolve;
    this.#onBoundary = onBoundary;
  }

  configure(columns, selector, hasRoving) {
    this.#columns = Number.isSafeInteger(columns) && columns > 0 ? columns : 0;
    try {
      this.#root.matches(selector);
      this.#selector = selector;
    } catch {
      this.#selector = undefined;
    }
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
    for (const [target, state] of this.#managed) this.#restore(target, state);
    this.#managed.clear();
  }

  #restore(target, {original, written}) {
    if (target.getAttribute('tabindex') !== written || original === written) return;
    if (original === null) target.removeAttribute('tabindex');
    else target.setAttribute('tabindex', original);
  }

  #cells() {
    if (this.#selector === undefined) return [];
    const usesManagedDefault = this.#observer && this.#selector === defaultSelector;
    // The default selector must not eject generic cells merely because roving stamped -1.
    const selector = usesManagedDefault ? 'button:not([disabled]), [tabindex]' : this.#selector;
    const {HTMLElement} = this.#root.ownerDocument.defaultView;
    return Array.from(this.#root.querySelectorAll(selector)).filter(cell => {
      if (!(cell instanceof HTMLElement)) return false;
      if (!usesManagedDefault || cell.matches('button:not([disabled])')) return true;
      const state = this.#managed.get(cell);
      const actual = cell.getAttribute('tabindex');
      const index = state && state.written === actual ? state.original : actual;
      return index !== null && index !== '-1';
    });
  }

  #target(cell) {
    const target = this.#resolve ? this.#resolve(cell) : cell;
    return target && cell.contains(target) ? target : null;
  }

  #eligible(cell) {
    return !this.#isFocusable || this.#isFocusable(cell);
  }

  #sync(preferred) {
    if (!this.#observer) return;
    const targets = new Map();
    for (const cell of this.#cells()) {
      const target = this.#target(cell);
      if (target) targets.set(target, targets.get(target) || this.#eligible(cell));
    }
    for (const [target, state] of this.#managed) {
      if (!targets.has(target)) {
        this.#restore(target, state);
        this.#managed.delete(target);
      }
    }
    const enabled = [...targets.keys()].filter(target => targets.get(target));
    const stop = targets.get(preferred) ? preferred :
      enabled.find(target => target.getAttribute('tabindex') === '0') ?? enabled[0];
    for (const target of targets.keys()) {
      const actual = target.getAttribute('tabindex');
      let state = this.#managed.get(target);
      if (!state || state.written !== actual) {
        state = {original: actual, written: actual};
        this.#managed.set(target, state);
      }
      const value = target === stop ? '0' : '-1';
      if (actual !== value) target.setAttribute('tabindex', value);
      state.written = value;
    }
    this.#observer.takeRecords();
  }

  #active() {
    return this.#root.ownerDocument.activeElement;
  }

  handleFocus() {
    this.#sync(this.#active());
  }

  #focusIn(cells, index, step, min = 0, max = cells.length - 1) {
    for (; index >= min && index <= max; index += step) {
      const cell = cells[index];
      if (!this.#eligible(cell)) continue;
      const target = this.#target(cell);
      if (!target) continue;
      // Generic cells added just before a call may not have been stamped by the observer yet.
      if (this.#observer && !this.#managed.has(target)) this.#sync();
      target.focus();
      if (this.#active() !== target) continue;
      this.#sync(target);
      return true;
    }
    return false;
  }

  focusCell(index) {
    const cells = this.#cells();
    const clamped = Math.min(Math.max(index, 0), cells.length - 1);
    return this.#focusIn(cells, clamped, 1) || this.#focusIn(cells, clamped, -1);
  }

  focusFirst() {
    return this.#focusIn(this.#cells(), 0, 1);
  }

  focusLast() {
    const cells = this.#cells();
    return this.#focusIn(cells, cells.length - 1, -1);
  }

  handleKeyDown(event) {
    const columns = this.#columns;
    if (event.defaultPrevented || !columns) return false;
    const cells = this.#cells();
    const active = this.#active();
    let index = cells.indexOf(active);
    if (index < 0) index = cells.findIndex(cell => cell.contains(active));
    if (index < 0) return false;

    let key = event.key;
    if ((key === 'ArrowLeft' || key === 'ArrowRight') &&
        this.#root.ownerDocument.defaultView.getComputedStyle(this.#root).direction === 'rtl') {
      key = key === 'ArrowLeft' ? 'ArrowRight' : 'ArrowLeft';
    }
    const column = index % columns;
    const rowStart = index - column;
    const rowEnd = Math.min(rowStart + columns, cells.length) - 1;
    const wholeGrid = event.ctrlKey || event.metaKey;
    let step;
    switch (key) {
      case 'ArrowLeft': step = -1; break;
      case 'ArrowRight': step = 1; break;
      case 'ArrowUp': step = -columns; break;
      case 'ArrowDown': step = columns; break;
      case 'Home':
        if (wholeGrid) this.#focusIn(cells, 0, 1);
        else this.#focusIn(cells, rowStart, 1, rowStart, rowEnd);
        return true;
      case 'End':
        if (wholeGrid) this.#focusIn(cells, cells.length - 1, -1);
        else this.#focusIn(cells, rowEnd, -1, rowStart, rowEnd);
        return true;
      case 'PageUp':
      case 'PageDown': return true;
      default: return false;
    }
    if (!this.#focusIn(cells, index + step, step)) {
      const horizontal = key === 'ArrowLeft' || key === 'ArrowRight';
      const destination = horizontal ? (column + step + columns) % columns : column;
      this.#onBoundary?.(step < 0, destination, Math.abs(step));
    }
    return true;
  }
}
