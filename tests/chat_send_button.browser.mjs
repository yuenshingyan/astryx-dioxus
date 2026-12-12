import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8182'});
  await waitFor(`!!document.getElementById('chat-send-action')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#chat-send-states button'), b => [b.getAttribute('aria-label'), b.getAttribute('aria-disabled') === 'true', b.dataset.variant, b.dataset.size])`), [
    ['Send', true, 'primary', 'sm'], ['Send', false, 'primary', 'sm'], ['Stop', false, 'secondary', 'sm'],
    ['Send', true, 'primary', 'md'], ['Send', false, 'primary', 'md'], ['Stop', false, 'secondary', 'md'],
  ]);
  // These are recipe/content assertions, not visual-parity comparisons.
  const recipeButtons = heading => `Array.from(Array.from(document.querySelectorAll('#chat-send-button-examples h3')).find(h => h.textContent === ${JSON.stringify(heading)}).nextElementSibling.querySelectorAll('button'))`;
  const customButtons = recipeButtons('ChatSendButton — Custom Icon');
  assert.deepEqual(await evaluate(`${customButtons}.map(b => [b.getAttribute('aria-label'), b.getAttribute('aria-disabled') === 'true', b.querySelector('svg path').getAttribute('d')])`), [
    ['Send', false, 'm3 3 18 9-18 9 4-9zm4 9h14'],
    ['Send', false, 'm5 12 4 4L19 6'],
    ['Send', false, 'm12 3 2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5z'],
    ['Stop', false, 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9 9l6 6m0-6-6 6'],
  ]);
  const showcaseButtons = recipeButtons('Showcase');
  assert.deepEqual(await evaluate(`${showcaseButtons}.map(b => [b.getAttribute('aria-label'), b.getAttribute('aria-disabled') === 'true', b.dataset.variant])`), [
    ['Send', false, 'primary'], ['Send', false, 'primary'], ['Stop', false, 'secondary'],
  ]);
  assert.equal(await evaluate(`${showcaseButtons}[1].querySelector('svg path').getAttribute('d')`), 'm12 3 2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5z');
  const action = `document.getElementById('chat-send-action')`;
  await evaluate(`${action}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${action}.getAttribute('aria-label') === 'Stop'`);
  assert.ok(await evaluate(`document.activeElement === ${action} && !${action}.hasAttribute('aria-disabled') && ${action}.querySelector('svg rect') !== null`));
  assert.equal(await evaluate(`document.getElementById('chat-send-result').textContent`), 'Send action ran first');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Stop'));
  await evaluate(`${action}.click()`);
  await waitFor(`${action}.getAttribute('aria-disabled') === 'true' && ${action}.getAttribute('aria-label') === 'Send'`);
  await evaluate(`${action}.click()`);
  assert.equal(await evaluate(`document.getElementById('chat-send-result').textContent`), 'Stop action ran first');
  assert.equal(await evaluate(`${action}.getAttribute('aria-label')`), 'Send');
  const composer = `document.getElementById('chat-send-composer')`;
  const editor = `${composer}.querySelector('textarea')`;
  const composerAction = `${composer}.querySelector('button.astryx-chat-send-button')`;
  const result = `${composer}.querySelector('output').textContent`;
  const isDisabled = `${composerAction}.getAttribute('aria-disabled') === 'true'`;
  assert.equal(await evaluate(isDisabled), false);
  await evaluate(`${composerAction}.focus(); ${composerAction}.click()`);
  await waitFor(`${composerAction}.getAttribute('aria-label') === 'Stop' && ${editor}.value === ''`);
  assert.equal(await evaluate(result), 'Sent: Hello, how can you help?');
  assert.equal(await evaluate(isDisabled), false);
  assert.ok(await evaluate(`document.activeElement === ${composerAction}`));
  await evaluate(`${composerAction}.click()`);
  await waitFor(`${isDisabled} && ${composerAction}.getAttribute('aria-label') === 'Send' && ${result} === 'Stopped'`);

  await evaluate(`${editor}.focus()`);
  await send('Input.insertText', {text: '   '});
  await waitFor(`${editor}.value === '   '`);
  assert.equal(await evaluate(isDisabled), true);
  await evaluate(`${composerAction}.click()`);
  assert.equal(await evaluate(result), 'Stopped');
  await send('Input.insertText', {text: 'Follow'});
  await waitFor(`!(${isDisabled})`);
  await send('Input.insertText', {text: ' up '});
  await waitFor(`${editor}.value === '   Follow up '`);
  await evaluate(`${composerAction}.click()`);
  await waitFor(`${result} === 'Sent: Follow up' && ${editor}.value === ''`);
  const overrides = `document.getElementById('chat-send-overrides')`;
  const overrideActions = `${overrides}.querySelectorAll('button.astryx-chat-send-button')`;
  assert.deepEqual(await evaluate(`Array.from(${overrideActions}, b => [b.id, b.dataset.variant, b.getAttribute('aria-disabled') === 'true'])`), [
    ['chat-send-explicit', 'primary', false],
    ['chat-send-explicit-disabled', 'primary', true],
    ['chat-stop-explicit', 'secondary', false],
    ['', 'secondary', false],
  ]);
  const overrideResult = `${overrides}.querySelector('output').textContent`;
  await evaluate(`document.getElementById('chat-send-explicit-disabled').click(); document.getElementById('chat-send-explicit').click()`);
  await waitFor(`${overrideResult} === 'Explicit send'`);
  await evaluate(`document.getElementById('chat-stop-explicit').click()`);
  await waitFor(`${overrideResult} === 'Explicit send, Explicit stop'`);
  assert.equal(await evaluate(`${overrides}.querySelector('textarea').value`), 'Draft');
  assert.deepEqual(exceptions, []);
  console.log('ChatSendButton: both sizes, standalone callbacks, composer defaults, and explicit overrides passed');
});
