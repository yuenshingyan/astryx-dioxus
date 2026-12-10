import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Deterministic controller/DOM tests complement dropdown_menu's trusted mouse/key
// input and dropdown_menu_link_rows' actual browser-created destination tabs.
// Synthetic touch/pen events do not attest to physical-device gesture arbitration.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8293'});
  await waitFor("document.querySelector('#dropdown-menu-actions [aria-haspopup=menu]')");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  // Close the initially-open preview through its controller.
  await waitFor("document.querySelector('#dropdown-menu-showcase [role=menu]')?.matches(':popover-open')");
  await evaluate(`document.querySelector('#dropdown-menu-showcase [role=menu]')?.dispatchEvent(
    new KeyboardEvent('keydown', {key: 'Escape', bubbles: true, cancelable: true}))`);
  await waitFor("!document.querySelector('#dropdown-menu-showcase [role=menu]')?.matches(':popover-open')");

  const results = await evaluate(`(() => {
    const region = document.getElementById('dropdown-menu-actions');
    const trigger = region.querySelector('button');
    const menu = document.getElementById(trigger.getAttribute('aria-controls'));
    trigger.scrollIntoView({block: 'center'});
    const rect = node => {
      const r = node.getBoundingClientRect();
      return {x: r.left + r.width / 2, y: r.top + r.height / 2};
    };
    let pointerId = 800;
    const pointer = (type, node, point, pointerType) => node.dispatchEvent(new PointerEvent(type, {
      bubbles: true, cancelable: true, isPrimary: true, pointerId, pointerType,
      button: 0, buttons: type === 'pointerup' || type === 'pointercancel' ? 0 : 1,
      clientX: point.x, clientY: point.y,
    }));
    const open = () => menu.matches(':popover-open');
    const close = () => menu.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Escape', bubbles: true, cancelable: true,
    }));
    const first = menu.querySelector('[role=menuitem]');
    const last = menu.querySelector('[role=menuitem]:last-child');
    let firstClicks = 0;
    let lastClicks = 0;
    const countFirst = () => firstClicks++;
    const countLast = () => lastClicks++;
    first.addEventListener('click', countFirst);
    last.addEventListener('click', countLast);

    // Clock seam: execute the real controller's scheduled callback only at its
    // deadline. Other page timers retain their native implementation.
    const nativeSet = window.setTimeout;
    const nativeClear = window.clearTimeout;
    const timers = new Map();
    let now = 0;
    let serial = -1;
    window.setTimeout = (callback, delay, ...args) => {
      if (delay !== 150 && delay !== 500) return nativeSet(callback, delay, ...args);
      const id = serial--;
      timers.set(id, {at: now + delay, callback: () => callback(...args)});
      return id;
    };
    window.clearTimeout = id => timers.delete(id) || nativeClear(id);
    const advance = ms => {
      now += ms;
      for (const [id, timer] of [...timers]) {
        if (timer.at <= now) { timers.delete(id); timer.callback(); }
      }
    };
    const result = {immediate: [], handoff: [], scroller: [], explicit: []};
    const savedStyle = region.getAttribute('style');
    const savedPresentation = menu.dataset.menuPresentation;
    const spacer = document.createElement('div');
    spacer.style.height = '600px';
    try {
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        result.immediate.push(open());
        const at = rect(first);
        pointer('pointermove', first, at, kind); // first delivered sample
        pointer('pointermove', first, {x: at.x + 9, y: at.y}, kind);
        const below = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, {x: at.x + 9, y: at.y}, kind);
        result.handoff.push([below, firstClicks, open()]);
        close();

        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        const next = rect(first);
        pointer('pointermove', first, next, kind);
        pointer('pointermove', first, {x: next.x + 10, y: next.y}, kind);
        const atThreshold = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, {x: next.x + 10, y: next.y}, kind);
        result.handoff.push([atThreshold, firstClicks, open()]);
      }

      region.style.cssText += ';overflow-y:auto;max-height:160px';
      region.append(spacer);
      trigger.scrollIntoView({block: 'center'});
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        const before = open();
        advance(149);
        const early = open();
        advance(1);
        result.scroller.push([before, early, open()]);
        pointer('pointercancel', trigger, rect(trigger), kind);
        close();
        // A scroll-sized drift before the deadline cancels the pending open.
        ++pointerId;
        const at = rect(trigger);
        pointer('pointerdown', trigger, at, kind);
        pointer('pointermove', trigger, {x: at.x, y: at.y + 14}, kind);
        advance(150);
        result.scroller.push([open(), timers.size]);
        pointer('pointercancel', trigger, at, kind);
      }
      spacer.remove();
      if (savedStyle === null) region.removeAttribute('style');
      else region.setAttribute('style', savedStyle);

      // Change only the controller input; SSR separately verifies that an
      // explicit Popover prop publishes this value, unlike the omitted prop.
      menu.dataset.menuPresentation = 'popover';
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        advance(499);
        const early = open();
        advance(1);
        const held = open();
        const at = rect(first);
        pointer('pointermove', first, at, kind);
        const highlighted = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, at, kind);
        result.explicit.push([early, held, highlighted, firstClicks, open()]);
      }
      menu.dataset.menuPresentation = savedPresentation;

      // Release hit testing, not the last highlighted row, determines action.
      ++pointerId;
      pointer('pointerdown', trigger, rect(trigger), 'mouse');
      pointer('pointermove', first, rect(first), 'mouse');
      const litFirst = first.hasAttribute('data-menu-held');
      pointer('pointermove', last, rect(last), 'mouse');
      result.mouse = [litFirst, !first.hasAttribute('data-menu-held'), last.hasAttribute('data-menu-held')];
      pointer('pointerup', first, rect(first), 'mouse');
      result.mouse.push(firstClicks, lastClicks, open());

      const outside = document.getElementById('dropdown-menu-after');
      let outsideClicks = 0;
      const countOutside = () => outsideClicks++;
      outside.addEventListener('click', countOutside);
      try {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), 'mouse');
        pointer('pointermove', first, rect(first), 'mouse');
        pointer('pointerup', outside, rect(outside), 'mouse');
        const dismissed = !open();
        outside.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail: 1}));
        const trailing = outsideClicks;
        ++pointerId;
        pointer('pointerdown', outside, rect(outside), 'mouse');
        pointer('pointerup', outside, rect(outside), 'mouse');
        outside.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail: 1}));
        result.dismissal = [dismissed, trailing, outsideClicks];
      } finally { outside.removeEventListener('click', countOutside); }
      return result;
    } finally {
      pointer('pointercancel', trigger, rect(trigger), 'mouse');
      close();
      window.setTimeout = nativeSet;
      window.clearTimeout = nativeClear;
      spacer.remove();
      menu.dataset.menuPresentation = savedPresentation;
      if (savedStyle === null) region.removeAttribute('style');
      else region.setAttribute('style', savedStyle);
      first.removeEventListener('click', countFirst);
      last.removeEventListener('click', countLast);
    }
  })()`);
  assert.deepEqual(results.immediate, [true, true], 'omitted presentation opens touch and pen on down');
  assert.deepEqual(results.handoff, [
    [false, 0, true], [true, 1, false], [false, 1, true], [true, 2, false],
  ], '9px does not highlight or select; 10px highlights and selects on release');
  assert.deepEqual(results.scroller, [
    [false, false, true], [false, 0], [false, false, true], [false, 0],
  ], 'scroll-view opens at 150ms, not 149ms; pre-open drift cancels timer');
  assert.deepEqual(results.explicit, [
    [false, true, true, 3, false], [false, true, true, 4, false],
  ], 'explicit popover opens at 500ms, not 499ms; entering menu tracks without 10px handoff');
  assert.deepEqual(results.mouse, [true, true, true, 5, 0, false],
    'held highlight follows movement, but release selects the hit-tested row');
  assert.deepEqual(results.dismissal, [true, 0, 1],
    'outside drag release dismisses; trailing click is swallowed; new press is not');
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenu closure: touch/pen scheduler, handoff, release hit test and trailing-click guard');
});
