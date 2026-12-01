// Adapted from Astryx useMenuPress and menuPressGesture. See THIRD_PARTY_NOTICES.md.

const ROOT = '[data-astryx-menu-press]';
const CONTENT_TOUCH_DELAY_MS = 150;
const TRIGGER_DRIFT_PX = 13;
const HANDOFF_PX = 10;
const SETTLE_MS = 300;
const EDGE_PX = 24;
const CLICK_GUARD_MS = 400;
const guards = new WeakMap();
const claimedDowns = new WeakSet();
let activationDepth = 0;

export function isMenuPressActivation() {
  return activationDepth > 0;
}

function insideScrollView(node) {
  const doc = node.ownerDocument;
  const view = doc.defaultView;
  const scrollable = value => /^(auto|scroll|overlay)$/.test(value);
  let pansX = true;
  let pansY = true;
  for (; node; node = node.assignedSlot ?? node.parentElement ?? node.getRootNode().host) {
    const style = view.getComputedStyle(node);
    const action = style.touchAction || 'auto';
    pansX &&= /auto|manipulation|pan-x|pan-left|pan-right/.test(action);
    pansY &&= /auto|manipulation|pan-y|pan-up|pan-down/.test(action);
    if (node === doc.documentElement || node === doc.scrollingElement) {
      const scroll = doc.scrollingElement ?? node;
      const body = doc.body && view.getComputedStyle(doc.body);
      const allows = axis => ![style[axis], body?.[axis]].some(value => /^(hidden|clip)$/.test(value));
      return (pansX && allows('overflowX') && scroll.scrollWidth > scroll.clientWidth + 1) ||
        (pansY && allows('overflowY') && scroll.scrollHeight > scroll.clientHeight + 1);
    }
    if ((pansX && scrollable(style.overflowX) && node.scrollWidth > node.clientWidth + 1) ||
        (pansY && scrollable(style.overflowY) && node.scrollHeight > node.clientHeight + 1)) return true;
    if (style.position === 'fixed') return false;
  }
  return false;
}

// This guard can briefly outlive the hook so a row that unmounts its menu on
// activation cannot redirect the browser's click to the newly exposed UI.
function guardRelease(press, triggerClick) {
  const {view, pointerType, touchId} = press;
  guards.get(view)?.();
  const listeners = new AbortController();
  const signal = listeners.signal;
  const timer = view.setTimeout(stop, CLICK_GUARD_MS);
  function stop() {
    listeners.abort();
    view.clearTimeout(timer);
    guards.delete(view);
  }
  guards.set(view, stop);
  view.addEventListener('pointerdown', stop, {capture: true, signal});
  view.addEventListener('click', event => {
    if (event.detail === 0 || isMenuPressActivation()) return;
    stop();
    if (triggerClick?.(event)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
  }, {capture: true, signal});
  if (pointerType === 'touch') {
    view.addEventListener('touchend', event => {
      if (touchId != null && !Array.from(event.changedTouches).some(touch => touch.identifier === touchId)) return;
      if (event.cancelable) {
        event.preventDefault();
        stop();
      }
    }, {capture: true, passive: false, signal});
  }
}

function focusPointerTarget(menu, row) {
  const focusable = '[tabindex],a[href],button,input,select,textarea,[contenteditable]';
  const target = row ? (row.matches(focusable) ? row : row.querySelector(focusable)) : menu;
  if (!target) return;
  // Prevent a programmatic focus move from inheriting the previous keyboard ring.
  if (target.matches(':focus-visible')) target.blur();
  target.focus({preventScroll: true, focusVisible: false});
}

export class MenuPressController {
  #menu;
  #trigger;
  #menuBinding;
  #triggerBinding;
  #press;
  #ignoredDown;
  #spentTriggerId;
  #triggerClickEvent;
  #selector;
  #enabled;
  #delay;
  #open;
  #highlight;
  #activate;
  #dismiss;
  #scroller;

  configure(selector, enabled, delay) {
    this.#selector = selector;
    this.#enabled = enabled;
    this.#delay = delay == null ? undefined : Math.min(delay, 0x7fffffff);
    if (!enabled) this.cancel();
  }

  setCallbacks(open, highlight, activate, dismiss, scroller) {
    this.#open = open;
    this.#highlight = highlight;
    this.#activate = activate;
    this.#dismiss = dismiss;
    this.#scroller = scroller;
  }

  setMenu(menu) {
    if (menu === this.#menu) return;
    // A conditional menu can mount after the trigger has started a press.
    if (this.#menu?.isConnected || this.#press?.origin === 'menu') this.cancel();
    this.#menuBinding?.abort();
    this.#menu = menu;
    this.#menuBinding = new AbortController();
    menu.addEventListener('pointerdown', this.#downMenu, {signal: this.#menuBinding.signal});
  }

  setTrigger(trigger) {
    if (trigger === this.#trigger) return;
    if (this.#press?.origin === 'trigger') this.cancel();
    this.#triggerBinding?.abort();
    this.#trigger = trigger;
    this.#spentTriggerId = undefined;
    this.#triggerBinding = new AbortController();
    const signal = this.#triggerBinding.signal;
    const reset = () => { this.#spentTriggerId = undefined; };
    const view = trigger.ownerDocument.defaultView;
    view.addEventListener('pointerdown', reset, {capture: true, signal});
    view.addEventListener('keydown', reset, {capture: true, signal});
    view.addEventListener('pointercancel', event => {
      if (event.pointerId === this.#spentTriggerId) reset();
    }, {capture: true, signal});
    trigger.addEventListener('pointerdown', this.#downTrigger, {signal});
    trigger.addEventListener('click', event => {
      if (this.#spentTriggerId != null && event.detail !== 0) {
        this.#triggerClickEvent = new WeakRef(event);
        reset();
      }
    }, {capture: true, signal});
    trigger.addEventListener('contextmenu', event => {
      if (this.#press?.origin === 'trigger' && this.#press.pointerType !== 'mouse') event.preventDefault();
    }, {signal});
  }

  isTriggerClickFromPress() {
    return (this.#triggerClickEvent?.deref()?.eventPhase ?? 0) !== 0;
  }

  cancel() {
    const press = this.#press;
    if (!press) return;
    this.#press = undefined;
    this.#stopScrolling(press);
    press.listeners.abort();
    press.view.clearTimeout(press.timer);
    press.touchLock?.abort();
  }

  disconnect() {
    this.cancel();
    this.#menuBinding?.abort();
    this.#triggerBinding?.abort();
    this.#menu = this.#trigger = undefined;
    this.#spentTriggerId = undefined;
    this.setCallbacks();
  }

  #canStart(event) {
    return this.#enabled && !this.#press && this.#ignoredDown?.deref() !== event &&
      !claimedDowns.has(event) && !event.defaultPrevented && event.isPrimary && event.button === 0 &&
      ['mouse', 'touch', 'pen'].includes(event.pointerType);
  }

  #downMenu = event => {
    if (!this.#canStart(event) || event.target.closest?.(ROOT) !== this.#menu) return;
    // Only the model (or its custom highlight) should move focus for this press.
    // Cancelling pointerdown does not change the browser's touch-action decision.
    event.preventDefault();
    const press = this.#start(event, this.#menu, 'menu', 'tracking');
    this.#track(press, event, this.#point(event));
  };

  #downTrigger = event => {
    if (!this.#open || !this.#canStart(event) || (event.pointerType === 'mouse' && event.ctrlKey)) return;
    const isMouse = event.pointerType === 'mouse';
    const delay = isMouse ? 0 : this.#delay ?? (insideScrollView(this.#trigger) ? CONTENT_TOUCH_DELAY_MS : 0);
    const press = this.#start(event, this.#trigger, 'trigger', 'pending');
    press.needsHandoff = !isMouse && this.#delay == null;
    if (delay > 0) {
      const {signal} = press.listeners;
      press.doc.addEventListener('scroll', scroll => {
        if (press.phase === 'pending' && (scroll.target === press.doc || scroll.target.contains?.(press.source))) this.cancel();
      }, {capture: true, passive: true, signal});
      press.timer = press.view.setTimeout(() => this.#openFromPress(press), delay);
    } else {
      if (!isMouse) event.preventDefault();
      this.#openFromPress(press);
    }
  };

  #openFromPress(press) {
    if (this.#press !== press) return;
    if (!press.source.isConnected) {
      this.cancel();
      return;
    }
    // Keep the click mark even if the open callback closes the menu and cancels
    // tracking synchronously. The same press still must not reopen the menu.
    this.#spentTriggerId = press.id;
    const opened = this.#open?.(press.pointerType) === true;
    if (this.#press !== press) return;
    press.openedAt = press.view.performance.now();
    press.phase = opened ? 'open' : 'closed';
    if (opened && press.pointerType === 'touch') {
      // Only a trigger that has already opened takes over its own touch. A
      // touch starting in the menu uses the caller's touch-action instead.
      press.touchLock = new AbortController();
      press.doc.addEventListener('touchmove', event => {
        if (event.touches.length === 1 && event.cancelable &&
            (press.touchId == null || event.touches[0].identifier === press.touchId)) event.preventDefault();
      }, {capture: true, passive: false, signal: press.touchLock.signal});
    }
  }

  #start(event, source, origin, phase) {
    claimedDowns.add(event);
    const doc = source.ownerDocument;
    const view = doc.defaultView;
    const listeners = new AbortController();
    const {signal} = listeners;
    const press = {id: event.pointerId, pointerType: event.pointerType, source, origin, phase, doc, view, listeners, last: event};
    this.#press = press;
    const owns = event => event.pointerId === press.id;
    if (press.pointerType === 'touch') {
      view.addEventListener('touchstart', event => {
        const changed = Array.from(event.changedTouches);
        press.touchId = changed.find(touch => touch.identifier === press.id)?.identifier ??
          (changed.length === 1 ? changed[0].identifier : undefined);
      }, {capture: true, passive: true, once: true, signal});
    }
    doc.addEventListener('pointermove', event => { if (owns(event)) this.#move(press, event); }, {capture: true, signal});
    doc.addEventListener('pointerup', event => { if (owns(event)) this.#release(press, event); }, {capture: true, signal});
    doc.addEventListener('pointercancel', event => { if (owns(event)) this.#interrupt(press); }, {capture: true, signal});
    doc.addEventListener('pointerdown', event => {
      if (press.phase === 'withdrawn') this.cancel();
      else if (!owns(event)) {
        this.#ignoredDown = new WeakRef(event);
        this.#interrupt(press);
      }
    }, {capture: true, signal});
    view.addEventListener('blur', () => this.#interrupt(press, true), {signal});
    return press;
  }

  #point(event) {
    const menu = this.#menu;
    const doc = event.target?.ownerDocument ?? this.#press?.doc;
    const tree = menu?.getRootNode();
    const scope = typeof tree?.elementFromPoint === 'function' ? tree : doc;
    const element = scope?.elementFromPoint(event.clientX, event.clientY);
    const isOnTrigger = !!this.#trigger?.contains(element);
    if (!menu?.isConnected || !element) return {row: null, isInMenu: false, isOnTrigger};
    const selector = this.#selector;
    let root = menu;
    for (let parent; (parent = root.parentElement?.closest(ROOT));) root = parent;
    const isInMenu = root.contains(element);
    let row = null;
    if (isInMenu && selector) {
      try {
        const match = element.closest(selector);
        if (match instanceof doc.defaultView.HTMLElement && root.contains(match)) row = match;
      } catch (error) {
        // A malformed public selector is inert rather than breaking the input stream.
        if (error.name !== 'SyntaxError') throw error;
      }
    }
    return {row, isInMenu, isOnTrigger};
  }

  #move(press, event) {
    if (!press.source.isConnected) return this.cancel();
    if (press.phase === 'withdrawn' || press.phase === 'closed') return;
    if (press.phase === 'pending') {
      if (Math.abs(event.clientX - press.last.clientX) > TRIGGER_DRIFT_PX ||
          Math.abs(event.clientY - press.last.clientY) > TRIGGER_DRIFT_PX) this.cancel();
      return;
    }
    const point = this.#point(event);
    if (press.phase === 'open') {
      if (press.needsHandoff) {
        const from = press.handoff ??= event;
        if (Math.hypot(event.clientX - from.clientX, event.clientY - from.clientY) < HANDOFF_PX) return;
      } else if (!point.isInMenu) return;
    }
    this.#track(press, event, point);
  }

  #setHighlight(row) {
    if (this.#highlight) this.#highlight(row);
    else focusPointerTarget(this.#menu, row);
  }

  #track(press, event, point) {
    press.phase = 'tracking';
    press.last = event;
    if (press.row !== point.row) {
      press.row = point.row;
      this.#setHighlight(point.row);
    }
    if (this.#press === press) this.#updateScrolling(press);
  }

  #interrupt(press, isBlur = false) {
    const row = press.row;
    const isFinger = press.pointerType !== 'mouse';
    if (isBlur && isFinger) {
      if (press.phase === 'withdrawn') return;
      press.allowsTap = press.phase === 'pending';
      press.phase = 'withdrawn';
      press.row = null;
      press.view.clearTimeout(press.timer);
      press.touchLock?.abort();
      this.#stopScrolling(press);
    } else this.cancel();
    if (isFinger && row) this.#setHighlight(null);
  }

  #release(press, event) {
    if (!press.source.isConnected) return this.cancel();
    const {phase, origin, view, pointerType} = press;
    const point = this.#point(event);
    const canPick = phase === 'tracking' || (phase === 'open' && !press.needsHandoff &&
      view.performance.now() - press.openedAt >= SETTLE_MS);
    const row = canPick ? point.row : null;
    this.cancel();
    if (phase === 'pending' || press.allowsTap) return;
    const dismiss = canPick && !row && !point.isInMenu && !point.isOnTrigger && pointerType === 'mouse';
    const trigger = this.#trigger;
    guardRelease(press, origin === 'trigger' && !row && !dismiss && phase !== 'withdrawn' ?
      click => trigger?.contains(click.target) : null);
    if (row) this.#activateRow(row, event);
    else if (dismiss) this.#dismiss?.();
  }

  #activateRow(row, release) {
    activationDepth++;
    try {
      if (this.#activate) this.#activate(row, release);
      else {
        const {button, clientX, clientY, screenX, screenY, ctrlKey, shiftKey, altKey, metaKey} = release;
        const {MouseEvent} = row.ownerDocument.defaultView;
        row.dispatchEvent(new MouseEvent('click', {
          bubbles: true, cancelable: true, composed: true, detail: 0,
          button, clientX, clientY, screenX, screenY, ctrlKey, shiftKey, altKey, metaKey,
        }));
      }
    } finally {
      activationDepth--;
    }
  }

  #stopScrolling(press) {
    press.view.clearInterval(press.scroll?.timer);
    press.scroll = undefined;
  }

  #updateScrolling(press) {
    const menu = this.#menu;
    const scroller = this.#scroller ? this.#scroller() :
      menu && menu.scrollHeight > menu.clientHeight + 1 ? menu : null;
    const rect = scroller?.getBoundingClientRect();
    const y = press.last.clientY;
    const direction = !rect?.height ? 0 : y <= rect.top + EDGE_PX ? -1 : y >= rect.bottom - EDGE_PX ? 1 : 0;
    if (press.scroll?.scroller === scroller && press.scroll?.direction === direction) return;
    this.#stopScrolling(press);
    if (!direction || this.#press !== press) return;
    const step = () => {
      if (!scroller.isConnected || !press.source.isConnected) return this.#stopScrolling(press);
      const before = scroller.scrollTop;
      scroller.scrollTop += direction * 6;
      if (scroller.scrollTop === before) return this.#stopScrolling(press);
      const {row} = this.#point(press.last);
      if (row !== press.row) {
        press.row = row;
        this.#setHighlight(row);
      }
    };
    press.scroll = {scroller, direction, timer: press.view.setInterval(step, 16)};
    step();
  }
}
