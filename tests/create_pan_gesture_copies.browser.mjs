import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Independent WASM heaps call the real Rust factory. They must join the same
// document arena rather than both recognizing the same drag.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 5});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
    const match = window.matchMedia.bind(window);
    window.matchMedia = query => match(query === '(pointer: coarse)' ? '(min-width:0px)' : query);
  })()`});
  await send('Page.navigate', {url: process.env.PAN_GESTURE_URL ?? 'http://127.0.0.1:8297'});
  await waitFor(`document.getElementById('pan-x')?.dataset.panAttached === 'true'`);
  await evaluate(`(async () => {
    const first = await import('/probe/pan_gesture_contract_probe.js?copy=first');
    const second = await import('/probe/pan_gesture_contract_probe.js?copy=second');
    await Promise.all([first.default(), second.default()]);
    const element = document.createElement('div');
    element.id = 'shared-pan'; document.body.append(element);
    window.copyReports = {first: [], second: []};
    window.copyPans = {
      first: new first.ProbePan(element, 'x', (state, x, y, vx, vy) => copyReports.first.push({state, x, y, vx, vy})),
      second: new second.ProbePan(element, 'x', (state, x, y, vx, vy) => copyReports.second.push({state, x, y, vx, vy})),
    };
    window.copyTouch = (type, x, time) => {
      const target = document.getElementById('shared-pan');
      const touch = new Touch({identifier: 81, target, clientX: x, clientY: 0});
      const event = new TouchEvent(type, {bubbles: true, composed: true, cancelable: true,
        touches: type === 'touchend' ? [] : [touch], changedTouches: [touch]});
      Object.defineProperty(event, 'timeStamp', {value: time}); target.dispatchEvent(event);
    };
    copyTouch('touchstart', 0, 10000);
    copyTouch('touchmove', 14, 10016);
    copyTouch('touchmove', 30, 10032);
    copyTouch('touchend', 30, 10048);
  })()`);
  let reports = await evaluate('copyReports');
  assert.deepEqual(reports.first.map(event => event.state), ['began', 'changed', 'ended']);
  assert.deepEqual(reports.second, [], 'a second WASM copy must not create a competing document arena');
  assert.equal(reports.first.at(-1).x, 20);
  const invalidTarget = await evaluate(`(async () => {
    const module = await import('/probe/pan_gesture_contract_probe.js?copy=first');
    try { new module.ProbePan({}, 'x', () => {}); return null; }
    catch (error) { return String(error); }
  })()`);
  assert.match(invalidTarget, /target is not a DOM element/);
  await evaluate(`copyPans.first.destroy(); copyPans.second.destroy()`);

  await evaluate(`(async () => {
    const module = await import('/probe/pan_gesture_contract_probe.js?copy=first');
    window.reentrantReports = [];
    window.reentrantPan = new module.ProbePan(document.getElementById('shared-pan'), 'x', state => {
      reentrantReports.push(state);
      if (state === 'began') reentrantPan.destroy();
    });
    copyTouch('touchstart', 0, 20000);
    copyTouch('touchmove', 14, 20016);
    copyTouch('touchend', 14, 20032);
    reentrantPan.destroy();
  })()`);
  assert.deepEqual(await evaluate('reentrantReports'), ['began', 'cancelled'], 'foreign callbacks can destroy reentrantly');
  assert.equal(await evaluate(`document.getElementById('shared-pan').hasAttribute('data-astryx-touch-action')`), false);
  assert.deepEqual(exceptions, []);
  console.log('create_pan_gesture_copies: independent WASM copies share arbitration and reentrant destruction');
});
