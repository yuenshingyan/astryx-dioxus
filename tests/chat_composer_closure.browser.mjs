import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8263'});
  const controlled = "document.getElementById('chat-composer-controlled')";
  const editor = `${controlled}.querySelector('textarea')`;
  const action = `${controlled}.querySelector('button[aria-label="Send"]')`;
  const change = `${controlled}.querySelector('output[data-change]').textContent`;
  const submitted = `${controlled}.querySelector('output[data-submit]').textContent`;
  await waitFor(`${controlled}?.querySelector('textarea')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${editor}.value`), 'Initial draft');
  assert.equal(await evaluate(`${editor}.disabled`), false);
  await evaluate(`${editor}.focus(); ${editor}.select()`);
  await send('Input.insertText', {text: '  Changed by editor  '});
  await waitFor(`${change} === '  Changed by editor  '`);
  assert.equal(await evaluate(`${editor}.value`), '  Changed by editor  ');
  await evaluate(`${action}.click()`);
  await waitFor(`${submitted} === 'Changed by editor' && ${editor}.value === '' && ${change} === ''`);
  assert.equal(await evaluate(`${action}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${controlled}.querySelector('button:not([aria-label])').click()`);
  await waitFor(`${editor}.value === 'Replaced by owner' && ${action}.getAttribute('aria-disabled') !== 'true'`);
  await evaluate(`${editor}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${submitted} === 'Replaced by owner' && ${editor}.value === ''`);

  // A supplied value remains authoritative if its owner declines the clear request.
  const fixed = "document.getElementById('chat-composer-fixed')";
  await evaluate(`${fixed}.querySelector('button[aria-label="Send"]').click()`);
  await waitFor(`${fixed}.querySelector('output[data-submit]').textContent === 'Fixed draft' && ${fixed}.querySelector('output[data-change]').textContent === ''`);
  assert.equal(await evaluate(`${fixed}.querySelector('textarea').value`), '  Fixed draft  ');
  assert.notEqual(await evaluate(`${fixed}.querySelector('button').getAttribute('aria-disabled')`), 'true');
  assert.deepEqual(exceptions, []);
  console.log('ChatComposer closure: controlled edits, owner replacement, trimmed button/Enter submit, clear requests and deferred owner clearing passed');
});
