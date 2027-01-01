import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// The application attaches Rust's public pan factory. These helpers only deliver
// native browser input and inspect observable reports/default prevention.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 5});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
    const match = window.matchMedia.bind(window);
    window.matchMedia = query => match(query === '(pointer: coarse)' ? '(min-width:0px)' : query);
    let clock = 1000;
    const down = new Map();
    window.hostTouch = (type, identifier, x, y, targetId = 'pan-x', cancelable = true) => {
      const target = document.getElementById(targetId);
      const touch = new Touch({identifier, target, clientX: x, clientY: y});
      if (type === 'touchend' || type === 'touchcancel') down.delete(identifier);
      else down.set(identifier, touch);
      const event = new TouchEvent(type, {bubbles: true, composed: true, cancelable,
        touches: [...down.values()], targetTouches: [...down.values()].filter(t => t.target === target),
        changedTouches: [touch]});
      Object.defineProperty(event, 'timeStamp', {value: clock += 16});
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
    window.hostPointer = (type, pointerId, pointerType, x, y, targetId = 'pan-x', history = []) => {
      const event = new PointerEvent(type, {bubbles: true, composed: true, cancelable: true,
        pointerId, pointerType, button: 0, buttons: type === 'pointerup' ? 0 : 1,
        clientX: x, clientY: y});
      const time = clock += 16;
      Object.defineProperty(event, 'timeStamp', {value: time});
      if (history.length) Object.defineProperty(event, 'getCoalescedEvents', {value: () =>
        [...history.map((x, i) => {
          const sample = new PointerEvent('pointermove', {pointerId, pointerType, clientX: x, clientY: y});
          Object.defineProperty(sample, 'timeStamp', {value: time - history.length + i});
          return sample;
        }), event]});
      document.getElementById(targetId).dispatchEvent(event);
    };
    window.hostMenu = () => {
      const event = new MouseEvent('contextmenu', {bubbles: true, cancelable: true, detail: 1});
      document.getElementById('pan-x').dispatchEvent(event);
      return event.defaultPrevented;
    };
    window.hostClick = detail => {
      const event = new MouseEvent('click', {bubbles: true, cancelable: true, detail});
      document.body.dispatchEvent(event);
      return event.defaultPrevented;
    };
  })()`});
  await send('Page.navigate', {url: process.env.PAN_GESTURE_URL ?? 'http://127.0.0.1:8297'});
  await waitFor(`['pan-x','pan-y','pan-both'].every(id => document.getElementById(id)?.dataset.panAttached === 'true')`);
  const flush = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const reports = id => evaluate(`Array.from(document.querySelectorAll('#${id}-events [data-pan-state]'), e => ({
    state: e.dataset.panState, x: Number(e.dataset.translationX), y: Number(e.dataset.translationY),
    vx: Number(e.dataset.velocityX), vy: Number(e.dataset.velocityY)}))`);
  const clear = async id => { await evaluate(`document.getElementById('${id}-clear').click()`); await flush(); };

  assert.equal(await evaluate(`getComputedStyle(document.getElementById('pan-x')).touchAction`), 'pan-y pinch-zoom');
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('pan-y')).touchAction`), 'pan-x pinch-zoom');
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('pan-both')).touchAction`), 'pinch-zoom');

  assert.equal(await evaluate(`hostTouch('touchstart', 1, 0, 0); hostMenu()`), false);
  assert.equal(await evaluate(`hostTouch('touchmove', 1, 6, 0)`), false, 'unclaimed moves scroll normally');
  assert.equal(await evaluate(`hostTouch('touchmove', 1, 14, 0)`), true, 'claiming cancels the real move');
  assert.equal(await evaluate(`hostMenu()`), true);
  await evaluate(`const other = document.createElement('div'); other.id = 'host-other'; document.body.append(other); hostTouch('touchstart', 90, 100, 100, 'host-other')`);
  assert.equal(await evaluate(`hostTouch('touchmove', 90, 110, 100, 'host-other')`), false, 'a claim never blocks another unowned finger');
  assert.equal(await evaluate(`hostTouch('touchend', 90, 110, 100, 'host-other')`), false);
  assert.equal(await evaluate(`hostTouch('touchend', 1, 14, 0)`), true, 'the claimed lift is cancelled');
  assert.equal(await evaluate(`hostClick(0)`), false, 'keyboard/AT clicks are never swallowed');
  assert.equal(await evaluate(`hostClick(1)`), true, 'the next compatibility click is swallowed even if content moved');
  assert.equal(await evaluate(`hostClick(1)`), false, 'the guard releases on the swallowed click');

  // A paired finger is sampled once: pointer moves, not their touch echoes.
  await clear('pan-x');
  await evaluate(`hostPointer('pointerdown', 11, 'touch', 0, 0); hostTouch('touchstart', 2, 0, 0);
    hostPointer('pointermove', 11, 'touch', 14, 0, 'pan-x', [5, 9]);`);
  await flush();
  let before = await reports('pan-x');
  assert.equal(before.length, 1);
  assert.equal(before[0].state, 'began');
  assert.equal(await evaluate(`hostTouch('touchmove', 2, 14, 0)`), true);
  await flush();
  assert.deepEqual(await reports('pan-x'), before, 'the touch channel performs control duties without feeding another sample');
  await evaluate(`hostPointer('pointermove', 11, 'touch', 30, 0); hostPointer('pointerup', 11, 'touch', 30, 0); hostTouch('touchend', 2, 30, 0)`);
  await flush();
  let events = await reports('pan-x');
  assert.deepEqual(events.map(e => e.state), ['began', 'changed', 'ended']);
  assert.equal(events.at(-1).x, 20);

  // Adding/lifting a contact changes the centroid without jumping translation.
  await clear('pan-both');
  await evaluate(`hostTouch('touchstart', 3, 0, 0, 'pan-both'); hostTouch('touchmove', 3, 20, 0, 'pan-both')`);
  await flush();
  const initial = (await reports('pan-both')).at(-1).x;
  await evaluate(`hostTouch('touchstart', 4, 100, 0, 'pan-both'); hostTouch('touchmove', 4, 110, 0, 'pan-both')`);
  await flush();
  assert.equal((await reports('pan-both')).at(-1).x, initial + 5);
  assert.equal(await evaluate(`hostTouch('touchend', 4, 110, 0, 'pan-both')`), true, 'an added contact is owned too');
  await evaluate(`hostTouch('touchmove', 3, 30, 0, 'pan-both'); hostTouch('touchend', 3, 30, 0, 'pan-both')`);
  await flush();
  events = await reports('pan-both');
  assert.equal(events.at(-1).x, initial + 15);
  assert.equal(events.at(-1).state, 'ended');

  await clear('pan-x');
  await evaluate(`hostTouch('touchstart', 5, 0, 0); hostTouch('touchmove', 5, 20, 0); window.dispatchEvent(new Event('blur'))`);
  await flush();
  events = await reports('pan-x');
  assert.equal(events.at(-1).state, 'cancelled');
  assert.equal(events.at(-1).vx, 0);
  assert.equal(await evaluate(`hostTouch('touchend', 5, 20, 0)`), true, 'a finger kept alive across blur cannot click');

  // A claimed mouse drag keeps the existing selection and restores lock styles.
  await clear('pan-y');
  const selectionBefore = await evaluate(`(() => {
    const target = document.getElementById('pan-y');
    target.style.setProperty('user-select', 'text', 'important');
    const range = document.createRange(); range.selectNodeContents(document.querySelector('h1'));
    const selection = getSelection(); selection.removeAllRanges(); selection.addRange(range);
    return selection.toString();
  })()`);
  await evaluate(`hostPointer('pointerdown', 31, 'mouse', 0, 0, 'pan-y'); hostPointer('pointermove', 31, 'mouse', 0, 20, 'pan-y')`);
  await flush();
  assert.equal((await reports('pan-y')).at(-1).state, 'began');
  assert.equal(await evaluate(`document.getElementById('pan-y').style.getPropertyValue('user-select')`), 'none');
  assert.equal(await evaluate(`getSelection().toString()`), selectionBefore);
  await evaluate(`hostPointer('pointerup', 31, 'mouse', 0, 20, 'pan-y')`);
  await flush();
  assert.deepEqual(await evaluate(`(() => {const s = document.getElementById('pan-y').style; return [s.getPropertyValue('user-select'), s.getPropertyPriority('user-select')];})()`), ['text', 'important']);
  assert.equal(await evaluate(`getSelection().toString()`), selectionBefore);

  // Styles are restored exactly; explicit author restrictions are not widened.
  await evaluate(`document.getElementById('pan-x-destroy').click()`);
  await waitFor(`document.getElementById('pan-x').dataset.panAttached === 'false'`);
  assert.equal(await evaluate(`document.getElementById('pan-x').style.getPropertyValue('touch-action')`), '');
  assert.equal(await evaluate(`document.getElementById('pan-x').hasAttribute('data-astryx-touch-action')`), false);
  await evaluate(`document.getElementById('pan-x').style.setProperty('touch-action', 'none', 'important'); document.getElementById('pan-x-attach').click()`);
  await waitFor(`document.getElementById('pan-x').dataset.panAttached === 'true'`);
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('pan-x')).touchAction`), 'none');
  await evaluate(`document.getElementById('pan-x-destroy').click()`);
  await waitFor(`document.getElementById('pan-x').dataset.panAttached === 'false'`);
  assert.deepEqual(await evaluate(`['touch-action'].map(name => [document.getElementById('pan-x').style.getPropertyValue(name), document.getElementById('pan-x').style.getPropertyPriority(name)])`), [['none', 'important']]);

  await evaluate(`document.getElementById('pan-y-destroy').click(); document.getElementById('pan-both-destroy').click()`);
  await waitFor(`['pan-x','pan-y','pan-both'].every(id => document.getElementById(id).dataset.panAttached === 'false')`);
  assert.equal(await evaluate(`document.querySelectorAll('[data-astryx-touch-action]').length`), 0, 'last detach releases every mark');
  const detachedReports = await reports('pan-both');
  await evaluate(`hostTouch('touchstart', 99, 0, 0, 'pan-both'); hostTouch('touchmove', 99, 40, 0, 'pan-both'); hostTouch('touchend', 99, 40, 0, 'pan-both')`);
  await flush();
  assert.deepEqual(await reports('pan-both'), detachedReports, 'last detach removes input delivery');

  assert.deepEqual(exceptions, []);
  console.log('create_pan_gesture_host: claim control, pairing, contacts, blur and author-style contracts passed');
});
