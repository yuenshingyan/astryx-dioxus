import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 5});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
    const original = window.matchMedia.bind(window), queries = [];
    let coarse = false;
    window.matchMedia = query => {
      if (query !== '(pointer: coarse)') return original(query);
      const result = original('(max-width:0px)');
      Object.defineProperty(result, 'matches', {get: () => coarse});
      queries.push(result); return result;
    };
    window.setPanPointerProfile = next => {
      coarse = next;
      for (const query of queries) query.dispatchEvent(new MediaQueryListEvent('change', {matches: next, media: query.media}));
    };
    const moving = new Set(), add = EventTarget.prototype.addEventListener, remove = EventTarget.prototype.removeEventListener;
    EventTarget.prototype.addEventListener = function(type, listener, options) {
      if (this === window && type === 'pointermove') moving.add(listener);
      return add.call(this, type, listener, options);
    };
    EventTarget.prototype.removeEventListener = function(type, listener, options) {
      if (this === window && type === 'pointermove') moving.delete(listener);
      return remove.call(this, type, listener, options);
    };
    window.panPageMoveListeners = () => moving.size;
    let clock = 10000;
    window.profilePointer = (type, pointerType, x) => {
      const event = new PointerEvent(type, {bubbles: true, composed: true, cancelable: true,
        pointerId: 19, pointerType, button: 0, buttons: type === 'pointerup' ? 0 : 1, clientX: x, clientY: 0});
      Object.defineProperty(event, 'timeStamp', {value: clock += 16});
      (type === 'pointerdown' ? document.getElementById('pan-x') : document).dispatchEvent(event);
    };
    window.profileTouch = (type, x) => {
      const target = document.getElementById('pan-x'), touch = new Touch({identifier: 41, target, clientX: x, clientY: 0});
      const event = new TouchEvent(type, {bubbles: true, composed: true, cancelable: true,
        touches: type === 'touchend' ? [] : [touch], changedTouches: [touch]});
      Object.defineProperty(event, 'timeStamp', {value: clock += 16}); target.dispatchEvent(event);
      return event.defaultPrevented;
    };
  })()`});
  await send('Page.navigate', {url: process.env.PAN_GESTURE_URL ?? 'http://127.0.0.1:8297'});
  await waitFor(`document.getElementById('pan-x')?.dataset.panAttached === 'true'`);
  const flush = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const states = () => evaluate(`Array.from(document.querySelectorAll('#pan-x-events [data-pan-state]'), e => e.dataset.panState)`);
  assert.equal(await evaluate('panPageMoveListeners()'), 0, 'fine-pointer idle attachments do not retain page movement listeners');
  for (const kind of ['mouse', 'pen']) {
    await evaluate(`document.getElementById('pan-x-clear').click(); profilePointer('pointerdown', '${kind}', 0)`);
    assert.ok(await evaluate('panPageMoveListeners()') > 0);
    await evaluate(`profilePointer('pointermove', '${kind}', 14); profilePointer('pointermove', '${kind}', 30); profilePointer('pointerup', '${kind}', 30)`);
    await flush();
    assert.deepEqual(await states(), ['began', 'changed', 'ended']);
    assert.equal(await evaluate('panPageMoveListeners()'), 0, 'the completed press releases page movement listeners');
  }
  await evaluate(`document.getElementById('pan-x-clear').click(); setPanPointerProfile(true)`);
  assert.ok(await evaluate('panPageMoveListeners()') > 0, 'coarse-primary mode listens while enabled attachments exist');
  await evaluate(`profileTouch('touchstart', 0); profileTouch('touchmove', 20); setPanPointerProfile(false)`);
  await flush();
  assert.deepEqual(await states(), ['began', 'cancelled'], 'switching to a fine primary pointer cancels an active finger');
  assert.equal(await evaluate(`profileTouch('touchend', 20)`), true, 'the cancelled finger cannot activate content at its lift');
  await flush();
  assert.equal(await evaluate('panPageMoveListeners()'), 0);
  assert.deepEqual(exceptions, []);
  console.log('create_pan_gesture_pointer_profile: fine-pointer activation, page-listener lifetime and live profile changes');
});
