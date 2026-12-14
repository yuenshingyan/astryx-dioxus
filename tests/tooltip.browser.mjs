import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8195'});
  const trigger = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const tip = selector => `(${trigger(selector)}?.getAttribute('aria-describedby') ?? '').split(/\\s+/).map(id => document.getElementById(id)).find(el => el?.classList.contains('astryx-tooltip--component'))`;
  const shown = selector => `!!(${tip(selector)})?.matches(':popover-open')`;
  const key = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code});
  };
  await waitFor(`document.getElementById('tooltip-examples')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const prepare = selector => evaluate(`(async () => {
    await document.fonts.ready;
    ${trigger(selector)}.scrollIntoView({block: 'center', behavior: 'instant'});
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  })()`);
  // Scrolling is a real hold/tap dismissal. Never scroll between the two taps.
  const point = selector => evaluate(`(() => {
    const node = ${trigger(selector)};
    const {left, top, width, height} = node.getBoundingClientRect();
    const x = left + width / 2, y = top + height / 2;
    const hit = document.elementFromPoint(x, y);
    if (hit !== node && !node.contains(hit)) throw new Error('Pointer target is obscured: ' + JSON.stringify({
      selector:${JSON.stringify(selector)}, target:{left,top,width,height},
      hit:hit && {tag:hit.tagName,id:hit.id,class:hit.className,rect:hit.getBoundingClientRect().toJSON(),
        placement:hit.dataset.placement,area:getComputedStyle(hit).positionArea,anchor:getComputedStyle(hit).positionAnchor},
      anchorName:getComputedStyle(node).anchorName,
      viewport:{width:innerWidth,height:innerHeight,scrollY,visualScale:visualViewport?.scale,visualTop:visualViewport?.offsetTop},
    }));
    return {x, y};
  })()`);
  const hover = async selector => {
    await prepare(selector);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(selector)});
  };
  const clickInPage = selector => evaluate(`${trigger(selector)}.click()`);

  const controlled = '#tooltip-controlled-trigger';
  await waitFor(`!!(${tip(controlled)})`);
  await evaluate(`document.querySelector('#tooltip-options').open = true; document.querySelector('#tooltip-options summary').focus()`);
  await key('Tab', 9);
  await waitFor(`document.activeElement === ${trigger(controlled)} && document.querySelector('#tooltip-controlled-request').textContent.includes('Open requested')`);
  assert.equal(await evaluate(shown(controlled)), false);
  await clickInPage('#tooltip-controlled-open');
  await waitFor(shown(controlled));
  await key('Escape', 27);
  await waitFor(`document.querySelector('#tooltip-controlled-request').textContent.includes('Close requested')`);
  assert.equal(await evaluate(shown(controlled)), true);
  assert.equal(await evaluate(`document.activeElement === ${trigger(controlled)}`), true);
  await clickInPage('#tooltip-controlled-close');
  await waitFor(`!(${shown(controlled)})`);

  const logical = '#tooltip-logical-trigger';
  await hover(logical);
  await waitFor(shown(logical));
  const geometry = await evaluate(`(() => {
    const tip = ${tip(logical)};
    const anchor = ${trigger(logical)}.getBoundingClientRect();
    const box = tip.getBoundingClientRect();
    return {direction: getComputedStyle(tip).direction, onRight: box.left >= anchor.right,
      aligned: Math.abs(box.bottom - anchor.bottom) < 2};
  })()`);
  assert.deepEqual(geometry, {direction: 'rtl', onRight: true, aligned: true});
  await key('Escape', 27);

  const hook = 'button[id^="astryx-tooltip-trigger-"]';
  await clickInPage('#tooltip-hook-show');
  await waitFor(shown(hook));
  assert.equal(await evaluate(`(${tip(hook)}).textContent`), 'Tooltip via hook');
  await clickInPage('#tooltip-hook-hide');
  await waitFor(`!(${shown(hook)})`);

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  const tap = async (selector, shouldScroll = true) => {
    if (shouldScroll) await prepare(selector);
    const coords = await point(selector);
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...coords, id: 1}]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  };
  const action = '#tooltip-showcase-trigger';
  const disabled = '#tooltip-disabled-control';
  const forced = '#tooltip-tap-trigger';
  const none = '#tooltip-options .astryx-tooltip-text';
  await evaluate(`window.tooltipActionClicks = 0; ${trigger(action)}.addEventListener('click', () => ++window.tooltipActionClicks);
    window.tooltipForcedClicks = 0; window.tooltipForcedEvents = [];
    for (const type of ['pointerdown','pointerup','pointercancel','click']) {
      ${trigger(forced)}.addEventListener(type, event => {
        window.tooltipForcedEvents.push({type, trusted:event.isTrusted, pointerType:event.pointerType ?? null});
        if (type === 'click') ++window.tooltipForcedClicks;
      });
    }`);
  await tap(action);
  await waitFor('window.tooltipActionClicks === 1');
  await new Promise(resolve => setTimeout(resolve, 250));
  assert.equal(await evaluate(shown(action)), false);
  await tap(disabled);
  await waitFor(shown(disabled));
  await tap(forced);
  await waitFor(shown(forced));
  await waitFor('window.tooltipForcedClicks === 1');
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert.equal(await evaluate(shown(disabled)), false);
  assert.equal(await evaluate(shown(forced)), true, 'first completed tap remains open before the second');
  await tap(forced, false);
  try {
    await waitFor('window.tooltipForcedClicks === 2');
    await waitFor(`!(${shown(forced)})`);
  } catch (error) {
    console.error('Forced-tap delivery:', await evaluate('window.tooltipForcedEvents'));
    throw error;
  }
  assert.deepEqual(await evaluate('window.tooltipForcedEvents.map(event => event.type)'),
    ['pointerdown','pointerup','click','pointerdown','pointerup','click']);
  assert.equal(await evaluate('window.tooltipForcedEvents.every(event => event.trusted)'), true);
  await tap(none);
  await new Promise(resolve => setTimeout(resolve, 250));
  assert.equal(await evaluate(shown(none)), false);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  assert.deepEqual(exceptions, []);
  console.log('Tooltip: controlled requests, RTL geometry, hook commands, and touch policies passed');
});
