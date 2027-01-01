import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// The fixture attaches the public Rust factory. JavaScript supplies native
// browser events and reads the application's rendered reports only.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 5});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
    const original = window.matchMedia.bind(window);
    window.matchMedia = query => original(query === '(pointer: coarse)' ? '(min-width: 0px)' : query);
    const live = new Map();
    const add = EventTarget.prototype.addEventListener;
    const remove = EventTarget.prototype.removeEventListener;
    const tracked = target => target === window || target === document ||
      (target instanceof Element && ['pan-x', 'pan-y', 'pan-both'].includes(target.id));
    const key = (type, options) => type + ':' + (typeof options === 'boolean' ? options : options?.capture === true);
    EventTarget.prototype.addEventListener = function(type, listener, options) {
      if (tracked(this) && listener != null) {
        if (!live.has(this)) live.set(this, new Map());
        const entries = live.get(this), id = key(type, options);
        if (!entries.has(id)) entries.set(id, new Set());
        entries.get(id).add(listener);
      }
      return add.call(this, type, listener, options);
    };
    EventTarget.prototype.removeEventListener = function(type, listener, options) {
      live.get(this)?.get(key(type, options))?.delete(listener);
      return remove.call(this, type, listener, options);
    };
    window.panLiveListeners = () => [...live.values()].reduce((sum, entries) =>
      sum + [...entries.values()].reduce((count, listeners) => count + listeners.size, 0), 0);
    window.panTestClock = 10000;
    window.panTouch = (type, id, target, x, y, time, isLift = false) => {
      const contact = new Touch({identifier: id, target, clientX: x, clientY: y});
      const event = new TouchEvent(type, {
        bubbles: true, cancelable: true, composed: true,
        touches: isLift ? [] : [contact], targetTouches: isLift ? [] : [contact],
        changedTouches: [contact],
      });
      Object.defineProperty(event, 'timeStamp', {value: time});
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
    window.panDrag = (id, dx, dy, lift = true) => {
      const target = document.getElementById(id);
      const start = window.panTestClock += 10000;
      panTouch('touchstart', 1, target, 10, 10, start);
      for (let step = 1; step <= 4; step++) {
        panTouch('touchmove', 1, target, 10 + dx * step / 4, 10 + dy * step / 4, start + step * 16);
      }
      if (lift) panTouch('touchend', 1, target, 10 + dx, 10 + dy, start + 80, true);
      return start;
    };
    window.panPointerDrag = (id, pointerType) => {
      const target = document.getElementById(id);
      const start = window.panTestClock += 10000;
      const dispatch = (type, x, time, buttons) => {
        const event = new PointerEvent(type, {
          bubbles: true, cancelable: true, composed: true,
          pointerId: 7, pointerType, clientX: x, clientY: 10, button: 0, buttons,
        });
        Object.defineProperty(event, 'timeStamp', {value: time});
        target.dispatchEvent(event);
      };
      dispatch('pointerdown', 10, start, 1);
      for (let step = 1; step <= 4; step++) dispatch('pointermove', 10 + 15 * step, start + step * 16, 1);
      dispatch('pointerup', 70, start + 80, 0);
    };
  })()`});
  await send('Page.navigate', {url: process.env.PAN_GESTURE_URL ?? 'http://127.0.0.1:8297'});
  await waitFor(`document.querySelector('#pan-x[data-pan-attached="true"]') && document.querySelector('#pan-y[data-pan-attached="true"]') && document.querySelector('#pan-both[data-pan-attached="true"]')`);
  const flush = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const reports = id => evaluate(`Array.from(document.querySelectorAll('#${id}-events [data-pan-state]'), element => ({
    state: element.dataset.panState,
    translation: {x: Number(element.dataset.translationX), y: Number(element.dataset.translationY)},
    velocity: {x: Number(element.dataset.velocityX), y: Number(element.dataset.velocityY)},
  }))`);
  const clear = async id => { await evaluate(`document.getElementById('${id}-clear').click()`); await flush(); };
  await evaluate(`['pan-x','pan-y','pan-both'].forEach(id => document.getElementById(id + '-destroy').click())`);
  await waitFor(`['pan-x','pan-y','pan-both'].every(id => document.getElementById(id).dataset.panAttached === 'false')`);
  const listenerBaseline = await evaluate('panLiveListeners()');
  await evaluate(`['pan-x','pan-y','pan-both'].forEach(id => document.getElementById(id + '-attach').click())`);
  await waitFor(`['pan-x','pan-y','pan-both'].every(id => document.getElementById(id).dataset.panAttached === 'true')`);
  const phases = events => events.map(event => event.state).filter((state, i, all) => i === 0 || state !== all[i - 1]);

  await evaluate(`panDrag('pan-x', 40, 0)`);
  await flush();
  let events = await reports('pan-x');
  assert.deepEqual(phases(events), ['began', 'changed', 'ended']);
  assert.equal(events[0].translation.x, 0, 'claim travel is excluded');
  assert.equal(events.at(-1).translation.x, 30);
  assert.ok(events.at(-1).velocity.x > 0);
  assert.ok(events.every(event => event.translation.y === 0 && event.velocity.y === 0));

  for (const pointerType of ['mouse', 'pen']) {
    await clear('pan-x');
    await evaluate(`panPointerDrag('pan-x', '${pointerType}')`);
    await flush();
    assert.deepEqual(phases(await reports('pan-x')), ['began', 'changed', 'ended'], pointerType);
  }

  await evaluate(`panDrag('pan-y', 4, 40)`);
  await flush();
  events = await reports('pan-y');
  assert.deepEqual(phases(events), ['began', 'changed', 'ended']);
  assert.equal(events.at(-1).translation.y, 30);
  assert.ok(events.at(-1).velocity.y > 0);
  assert.ok(events.every(event => event.translation.x === 0 && event.velocity.x === 0));

  await clear('pan-x');
  await evaluate(`panDrag('pan-x', 0, 40)`);
  await flush();
  assert.deepEqual(await reports('pan-x'), [], 'off-axis movement does not report a pan');

  await evaluate(`panDrag('pan-both', 40, 20)`);
  await flush();
  events = await reports('pan-both');
  assert.equal(events.at(-1).state, 'ended');
  assert.ok(events.at(-1).translation.x > 0 && events.at(-1).translation.y > 0);

  await clear('pan-x');
  const cancelledStart = await evaluate(`panDrag('pan-x', 40, 0, false)`);
  await evaluate(`panTouch('touchcancel', 1, document.getElementById('pan-x'), 50, 10, ${cancelledStart + 96}, true)`);
  await flush();
  events = await reports('pan-x');
  assert.deepEqual(phases(events), ['began', 'changed', 'cancelled']);
  assert.deepEqual(events.at(-1).velocity, {x: 0, y: 0});

  await clear('pan-x');
  await evaluate(`(() => {
    const target = document.getElementById('pan-x');
    let start = window.panTestClock += 10000;
    panTouch('touchstart', 1, target, 10, 10, start);
    panTouch('touchend', 1, target, 10, 10, start + 80, true);
    start = window.panTestClock += 10000;
    panTouch('touchstart', 2, target, 10, 10, start);
    panTouch('touchend', 2, target, 11, 10, start + 1000, true);
  })()`);
  await flush();
  assert.deepEqual(await reports('pan-x'), [], 'presses and long presses are not pans');

  await evaluate(`panDrag('pan-x', 40, 0, false)`);
  await flush();
  await evaluate(`document.getElementById('pan-x-destroy').click()`);
  await waitFor(`document.getElementById('pan-x').dataset.panAttached === 'false'`);
  events = await reports('pan-x');
  assert.deepEqual(phases(events), ['began', 'changed', 'cancelled']);
  const eventCount = events.length;
  await evaluate(`document.getElementById('pan-x-destroy').click(); panDrag('pan-x', 40, 0)`);
  await flush();
  assert.equal((await reports('pan-x')).length, eventCount, 'destroy is idempotent and detaches the factory');

  await evaluate(`['pan-y','pan-both'].forEach(id => document.getElementById(id + '-destroy').click())`);
  await waitFor(`['pan-x','pan-y','pan-both'].every(id => document.getElementById(id).dataset.panAttached === 'false')`);
  // A claimed release owns its click guard for up to 400ms, even after detach.
  await evaluate('new Promise(resolve => setTimeout(resolve, 450))');
  assert.equal(await evaluate('panLiveListeners()'), listenerBaseline, 'destroy removes every document, window and surface listener');
  assert.deepEqual(exceptions, []);
  console.log('create_pan_gesture: public factory pointer, axis, threshold, cancel, press and destroy cases passed');
});
