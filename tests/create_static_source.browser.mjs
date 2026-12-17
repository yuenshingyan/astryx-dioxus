import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.STATIC_SOURCE_URL, 'STATIC_SOURCE_URL must identify the compiled example');
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.STATIC_SOURCE_URL});
  await send('Page.bringToFront');
  const input = `document.querySelector('#static-source-example input[role=combobox]')`;
  const list = `document.getElementById(${input}.getAttribute('aria-controls'))`;
  const rows = `${list}?.querySelectorAll('[role=option]')`;
  const press = async (key, code) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: code,
      ...(key === 'Enter' ? {text: '\r'} : {})});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: code});
  };
  const focus = async () => {
    await waitFor(input);
    await evaluate(`${input}.focus()`);
    await waitFor(`${rows}?.length === 3`);
  };
  await focus();
  assert.deepEqual(await evaluate(`Array.from(${rows}, n => [n.textContent.trim(), n.getAttribute('aria-disabled')])`),
    [['Go to Home', null], ['Open Settings', null], ['Unavailable', 'true']]);
  await send('Input.insertText', {text: '  CONFIGURATION  '});
  await waitFor(`${rows}?.length === 1`);
  assert.equal(await evaluate(`${rows}[0].textContent.trim()`), 'Open Settings');
  await press('Enter', 13);
  await waitFor(`document.getElementById('static-source-selection').textContent === 'settings'`);
  await evaluate(`document.getElementById('static-source-render').click()`);
  await waitFor(`document.getElementById('static-source-renders').textContent === '1'`);
  assert.equal(await evaluate(`document.getElementById('static-source-example').dataset.stable`), 'true');
  // Remove the actual hook/callback owner, then create a fresh source and input.
  await evaluate(`document.getElementById('static-source-toggle').click()`);
  await waitFor(`!document.getElementById('static-source-example') && !document.querySelector('[role=option]')`);
  await evaluate(`document.getElementById('static-source-toggle').click()`);
  await focus();
  assert.equal(await evaluate(`document.getElementById('static-source-selection').textContent`), '');
  await send('Input.insertText', {text: 'START SCREEN'});
  await waitFor(`${rows}?.length === 1`);
  assert.equal(await evaluate(`${rows}[0].textContent.trim()`), 'Go to Home');
  const point = await evaluate(`(() => { const r = ${rows}[0].getBoundingClientRect();
    return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  await waitFor(`document.getElementById('static-source-selection').textContent === 'home'`);
  assert.deepEqual(exceptions, []);
  console.log('Static source: bootstrap, disabled metadata, trimmed aliases, trusted input/selection, stable render and real owner remount passed');
});
