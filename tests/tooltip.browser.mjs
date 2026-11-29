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
  const point = selector => evaluate(`(() => {
    const node = ${trigger(selector)};
    node.scrollIntoView({block: 'center', behavior: 'instant'});
    const {left, top, width, height} = node.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  const hover = async selector => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(selector)});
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
  const tap = async selector => {
    const coords = await point(selector);
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...coords, id: 1}]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  };
  const action = '#tooltip-showcase-trigger';
  const disabled = '#tooltip-disabled-control';
  const forced = '#tooltip-tap-trigger';
  const none = '#tooltip-options .astryx-tooltip-text';
  await evaluate(`window.tooltipActionClicks = 0; ${trigger(action)}.addEventListener('click', () => ++window.tooltipActionClicks)`);
  await tap(action);
  await waitFor('window.tooltipActionClicks === 1');
  await new Promise(resolve => setTimeout(resolve, 250));
  assert.equal(await evaluate(shown(action)), false);
  await tap(disabled);
  await waitFor(shown(disabled));
  await tap(forced);
  await waitFor(shown(forced));
  assert.equal(await evaluate(shown(disabled)), false);
  await tap(forced);
  await waitFor(`!(${shown(forced)})`);
  await tap(none);
  await new Promise(resolve => setTimeout(resolve, 250));
  assert.equal(await evaluate(shown(none)), false);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  assert.deepEqual(exceptions, []);
  console.log('Tooltip: controlled requests, RTL geometry, hook commands, and touch policies passed');
});
