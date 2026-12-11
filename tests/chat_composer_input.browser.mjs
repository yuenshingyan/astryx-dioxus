import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8262'});
  const field = "document.querySelector('#chat-composer-input-examples textarea')";
  const output = "document.querySelector('#chat-composer-input-examples output').textContent";
  await waitFor(field);
  const root = "document.querySelector('#chat-composer-input-examples')";
  const sendButton = `${root}.querySelector('.astryx-chat-send-button')`;
  assert.equal(await evaluate(`${root}.querySelector('h2').textContent`), 'Chat Composer Input');
  assert.equal(await evaluate(`${field}.placeholder`), 'Ask me anything about Astryx...');
  assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-chat-composer').length`), 1,
    'named showcase includes the upstream composer shell, not a standalone input');
  assert.equal(await evaluate(`${sendButton}.getAttribute('aria-disabled')`), 'true');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value === 'Message'));
  const enter = async (modifiers = 0) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Enter', code:'Enter', windowsVirtualKeyCode:13, text:'\r', modifiers});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Enter', code:'Enter', windowsVirtualKeyCode:13, modifiers});
  };
  await evaluate(`${field}.focus()`);
  await send('Input.insertText', {text:'   '});
  await enter();
  assert.equal(await evaluate(output), '');
  await send('Input.insertText', {text:'First'});
  await enter(8);
  await send('Input.insertText', {text:'Second  '});
  await waitFor(`${field}.value === '   First\\nSecond  '`);
  await evaluate(`${field}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', isComposing:true, bubbles:true, cancelable:true}))`);
  assert.equal(await evaluate(output), '');
  await enter();
  await waitFor(`${output} === 'First\\nSecond' && ${field}.value === ''`);
  assert.equal(await evaluate(`document.activeElement === ${field}`), true);
  await send('Input.insertText', {text:'  Button submission  '});
  await waitFor(`${sendButton}.getAttribute('aria-disabled') !== 'true'`);
  await evaluate(`${sendButton}.click()`);
  await waitFor(`${output} === 'Button submission' && ${field}.value === ''`);
  await waitFor(`${sendButton}.getAttribute('aria-disabled') === 'true'`);
  assert.deepEqual(exceptions, []);
  console.log('ChatComposerInput: named showcase shell/placeholder, textbox name, blank guard, Shift+Enter, composition guard, keyboard and button submit/clear passed');
});
