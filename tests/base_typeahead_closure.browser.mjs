import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Partial contract evidence only: this is not a pinned visual comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8271'});
  const root = "document.getElementById('base-typeahead-controlled')";
  const input = `${root}?.querySelector('input[role=combobox]')`;
  const list = `document.getElementById(${input}.getAttribute('aria-controls'))`;
  const selected = "document.getElementById('base-typeahead-selected')?.textContent";
  const requested = "document.getElementById('base-typeahead-requested')?.textContent";
  const press = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code});
    }
  };
  await waitFor(input);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${input}.getAttribute('aria-label')`), 'Controlled framework');
  assert.equal(await evaluate(selected), 'react');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-token')`), null);
  await evaluate(`${input}.focus(); ${input}.select()`);
  await send('Input.insertText', {text: 'Next'});
  await waitFor(`${input}.getAttribute('aria-expanded') === 'true' && ${list}.querySelectorAll('[role=option]').length === 1`);
  await press('ArrowDown', 40);
  await waitFor(`document.getElementById(${input}.getAttribute('aria-activedescendant'))?.textContent.includes('Next.js')`);
  assert.equal(await evaluate(`document.activeElement === ${input}`), true);
  await press('Enter', 13);
  await waitFor(`${requested} === 'next' && ${input}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(selected), 'react', 'declined on_change must not replace caller selection');
  // The legacy input restores the caller's label, not the declined request.
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.value === 'React'`);
  await evaluate(`${root}.querySelector('button').click()`);
  await waitFor(`${selected} === '' && ${input}.value === ''`);
  assert.equal(await evaluate(requested), 'next', 'external value change must not emit on_change');
  assert.deepEqual(exceptions, []);
  console.log('BaseTypeahead partial closure: declined selection, caller clear, name and input-focus navigation');
});
