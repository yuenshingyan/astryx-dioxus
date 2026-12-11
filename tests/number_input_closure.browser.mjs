import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior only: this suite neither captures nor certifies pinned appearance.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8323'});
  const root = "document.getElementById('number-input-precision')";
  const input = `${root}.querySelector('input')`;
  const changes = "document.getElementById('number-input-precision-changes').textContent";
  // Navigation can resolve before the showcase mounts; keep polling a missing root.
  await waitFor(`${root}?.querySelector('input')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const key = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code});
    }
  };
  const insert = async text => {
    await evaluate(`${input}.focus(); ${input}.select()`);
    await send('Input.insertText', {text});
    await waitFor(`${input}.value === ${JSON.stringify(text)}`);
  };
  const expectValue = async (value, count) => {
    await waitFor(`${input}.getAttribute('aria-valuenow') === ${JSON.stringify(value)} && ${changes} === '${count}'`);
  };
  assert.equal(await evaluate(`${input}.placeholder`), 'Enter weight');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-number-input__units').textContent`), 'kg');
  assert.deepEqual(await evaluate(`[${input}.getAttribute('aria-valuemin'), ${input}.getAttribute('aria-valuemax')]`), ['-0.25', '1.125']);
  await evaluate(`${input}.focus()`);
  await key('ArrowUp', 38);
  await expectValue('0.125', 1);
  await key('ArrowDown', 40);
  await expectValue('0', 2);

  // Ordinary range violations are unaltered drafts, then clamp at commit.
  await insert('-9');
  await expectValue('0', 2);
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  await key('Enter', 13);
  await expectValue('-0.25', 3);
  assert.equal(await evaluate(`${input}.value`), '-0.25');
  await evaluate(`${input}.blur()`);
  await expectValue('-0.25', 3);
  await insert('9');
  await evaluate(`${input}.blur()`);
  await expectValue('1.125', 4);
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  await evaluate(`${input}.focus()`);
  await key('ArrowUp', 38);
  await expectValue('1.125', 4); // No unchanged callback at the bound.

  // Native insertion is not filtered; rejection starts at Enter, not typing.
  await insert('not a number');
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  assert.equal(await evaluate(`${root}.querySelector('.astryx-field-status')`), null);
  await key('Enter', 13);
  await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${input}.value`), 'not a number');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-field-status').textContent.trim()`), 'Enter a valid number.');
  await evaluate(`${input}.blur()`);
  assert.equal(await evaluate(`${input}.value`), 'not a number');
  await expectValue('1.125', 4);
  await insert('0.50');
  await waitFor(`${input}.getAttribute('aria-invalid') === null`);
  await expectValue('1.125', 4);
  await key('Enter', 13);
  await expectValue('0.5', 5);
  assert.equal(await evaluate(`${input}.value`), '0.50');
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.value === '0.5'`);
  await expectValue('0.5', 5); // Enter followed by blur commits only once.

  // Wheel defaults to enabled, but modifiers and horizontal-only input pass through.
  await evaluate(`${input}.focus()`);
  for (const options of [{deltaY: 0, deltaX: 1}, ...['altKey', 'ctrlKey', 'metaKey', 'shiftKey'].map(key => ({deltaY: -1, [key]: true}))]) {
    assert.equal(await evaluate(`${input}.dispatchEvent(new WheelEvent('wheel', {bubbles: true, cancelable: true, ...${JSON.stringify(options)}}))`), true);
    await expectValue('0.5', 5);
  }
  assert.equal(await evaluate(`${input}.dispatchEvent(new WheelEvent('wheel', {bubbles: true, cancelable: true, deltaY: -1}))`), false);
  await expectValue('0.625', 6);
  await evaluate(`${root}.querySelector('button[aria-label="Clear Weight"]').click()`);
  await waitFor(`${input}.value === '' && !${input}.hasAttribute('aria-valuenow') && ${changes} === '7'`);
  assert.deepEqual(exceptions, []);
  console.log('NumberInput closure: fractional steps, commit counts, clamping, native drafts, rejection retention and default wheel passed');
});
