// Exercises the production native touch bindings without a showcase server.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/hooks/use_long_press/long_press_detector.js', import.meta.url), 'utf8');

await withTarget(async ({evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {LongPressDetector} = await import(${JSON.stringify(`data:text/javascript,${encodeURIComponent(source)}`)});
    document.body.innerHTML = '<div id="target"><span id="child">Note</span></div><button id="alternative">Details</button>';
    const target = document.querySelector('#target');
    const child = document.querySelector('#child');
    const alternative = document.querySelector('#alternative');
    window.log = [];
    window.bind = () => new LongPressDetector(target, (x, y) => log.push([x, y]));
    window.detector = bind();
    window.configure = (disabled = false, delay = 500, tolerance = 10) => detector.configure(disabled, delay, tolerance);
    window.dispatchTouch = (type, stamp, points = [[24, 32]], node = child) => {
      const touches = points.map(([clientX, clientY], identifier) => new Touch({identifier, target: node, clientX, clientY}));
      const isLift = type === 'touchend' || type === 'touchcancel';
      const event = new TouchEvent(type, {view: window, bubbles: true, cancelable: true,
        touches: isLift ? [] : touches, changedTouches: touches});
      if (stamp !== undefined) Object.defineProperty(event, 'timeStamp', {value: stamp});
      node.dispatchEvent(event);
    };
    child.addEventListener('touchend', () => log.push('lift'));
    child.addEventListener('contextmenu', event => log.push(event.clientX));
    alternative.addEventListener('click', () => log.push('button'));
    configure();
  })()`);

  assert.deepEqual(await evaluate(`(() => {
    log.length = 0;
    const start = performance.now() + 1;
    dispatchTouch('touchstart', start);
    dispatchTouch('touchmove', start + 10, [[34, 42]]);
    dispatchTouch('touchend', start + 500);
    return log;
  })()`), [[24, 32], 'lift'], 'a completed hold reports its original point before lift, even before the timer runs');

  assert.deepEqual(await evaluate(`(() => {
    log.length = 0;
    const start = performance.now() + 1;
    // Process all input before a timer gets a turn, including a short lift handled late.
    dispatchTouch('touchstart', start);
    dispatchTouch('touchend', start + 499);
    for (const moved of [[[35, 32]], [[24, 43]]]) {
      dispatchTouch('touchstart', start);
      dispatchTouch('touchmove', start + 20, moved);
      dispatchTouch('touchend', start + 600);
    }
    dispatchTouch('touchstart', start, [[24, 32], [26, 35]]);
    dispatchTouch('touchend', start + 600);
    dispatchTouch('touchstart', start);
    dispatchTouch('touchstart', start + 20, [[24, 32], [2, 3]], document.querySelector('#alternative'));
    dispatchTouch('touchend', start + 600);
    dispatchTouch('touchstart', start);
    dispatchTouch('touchcancel', start + 20);
    dispatchTouch('touchend', start + 600);
    return log;
  })()`), Array(6).fill('lift'), 'short lift, either-axis movement, multitouch and cancellation end the hold');

  assert.deepEqual(await evaluate(`(() => {
    log.length = 0;
    configure(true);
    const start = performance.now() + 1;
    dispatchTouch('touchstart', start);
    dispatchTouch('touchend', start + 600);
    configure(false, 200, 3);
    dispatchTouch('touchstart', start);
    dispatchTouch('touchmove', start + 20, [[28, 32]]);
    dispatchTouch('touchend', start + 200);
    dispatchTouch('touchstart', start);
    dispatchTouch('touchend', start + 199);
    dispatchTouch('touchstart', start);
    dispatchTouch('touchend', start + 200);
    child.dispatchEvent(new MouseEvent('contextmenu', {bubbles: true, clientX: 80}));
    document.querySelector('#alternative').click();
    return log;
  })()`), ['lift', 'lift', 'lift', [24, 32], 'lift', 80, 'button'], 'disabled and custom options do not replace pointer or button actions');

  assert.deepEqual(await evaluate(`(() => {
    log.length = 0;
    configure();
    const setTimer = window.setTimeout;
    const clearTimer = window.clearTimeout;
    const timers = new Map();
    let next = 0;
    window.setTimeout = (run, delay) => (timers.set(++next, {run, delay}), next);
    window.clearTimeout = id => timers.delete(id);
    try {
      // Model a queued timer running before a queued lift on a busy page.
      const start = Date.now() - 900;
      dispatchTouch('touchstart', start);
      const first = timers.get(1);
      timers.delete(1);
      first.run();
      const retry = timers.get(2);
      dispatchTouch('touchend', start + 300);
      return [first.delay, retry?.delay, timers.size, log];
    } finally {
      window.setTimeout = setTimer;
      window.clearTimeout = clearTimer;
    }
  })()`), [0, 0, 0, ['lift']], 'a late timer yields to queued input, so an early lift still cancels the hold');

  await evaluate(`(() => {
    log.length = 0;
    configure();
    dispatchTouch('touchstart');
  })()`);
  await waitFor('log.length === 1');
  assert.deepEqual(await evaluate(`(() => {
    dispatchTouch('touchend');
    return log;
  })()`), [[24, 32], 'lift'], 'a stationary hold fires without a lift, and lift does not fire it twice');

  assert.deepEqual(await evaluate(`(async () => {
    log.length = 0;
    configure(false, 10);
    dispatchTouch('touchstart');
    configure(true);
    await new Promise(resolve => setTimeout(resolve, 40));
    configure(false, 10);
    dispatchTouch('touchstart');
    detector.disconnect();
    await new Promise(resolve => setTimeout(resolve, 40));
    const start = performance.now() + 1;
    dispatchTouch('touchstart', start);
    dispatchTouch('touchend', start + 100);
    return log;
  })()`), ['lift'], 'disabling and disconnecting drop the pending timer; disconnect also unbinds listeners');

  assert.deepEqual(await evaluate(`(() => {
    log.length = 0;
    detector = bind();
    configure();
    const anchors = [];
    let contextMenus = 0;
    const onContextMenu = event => {
      contextMenus++;
      anchors.push([event.clientX, event.clientY]);
    };
    child.addEventListener('contextmenu', onContextMenu);
    try {
      const start = performance.now() + 1;
      dispatchTouch('touchstart', start, [[81, 93]]);
      dispatchTouch('touchend', start + 500, [[85, 97]]);
      const touchOnly = [log.slice(), contextMenus];
      log.length = 0;
      configure(true);
      const menu = new MouseEvent('contextmenu', {bubbles: true, cancelable: true, clientX: 140, clientY: 160});
      const defaultAllowed = child.dispatchEvent(menu);
      document.querySelector('#alternative').click();
      return [touchOnly, anchors, log, defaultAllowed];
    } finally {
      child.removeEventListener('contextmenu', onContextMenu);
      detector.disconnect();
    }
  })()`), [[[[81, 93], 'lift'], 0], [[140, 160]], [140, 'button'], true],
  'touch opens at its start without contextmenu; pointer coordinates and visible button remain independent with touch disabled');

  assert.deepEqual(exceptions, []);
});
console.log('useLongPress DOM behavior verified');
