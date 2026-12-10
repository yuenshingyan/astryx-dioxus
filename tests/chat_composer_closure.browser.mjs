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
  // Slot structure is a composition assertion, not a visual-parity comparison.
  const slots = "document.getElementById('chat-composer-custom-slots')";
  assert.deepEqual(await evaluate(`[...${slots}.querySelectorAll('[data-slot]')].map(node => node.dataset.slot)`),
    ['drawer', 'header-actions', 'header-context', 'input', 'footer-actions', 'send-actions', 'send-button']);
  assert.equal(await evaluate(`${slots}.querySelector('textarea, button[aria-label="Send"]')`), null);

  // The pinned ChatComposerAttachments recipe is distinct from the drawer's image recipe.
  const attachments = "document.getElementById('chat-composer-attachments')";
  const files = ['feature-prd.docx', '2026-roadmap.pdf', 'user-flow.fig', 'launch-plan.docx', 'user-feedback.csv', 'analytics-kpis.csv'];
  const removeButton = file => `${attachments}.querySelector(${JSON.stringify(`button[aria-label="Remove ${file}"]`)})`;
  const disclosure = `${attachments}.querySelector('button[aria-controls]')`;
  const region = `document.getElementById(${disclosure}.getAttribute('aria-controls'))`;
  const badge = `${attachments}.querySelector('.astryx-badge')`;
  await waitFor(`${disclosure}?.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${attachments}.querySelector('textarea').placeholder`), 'Type a message...');
  for (const file of files) assert.ok(await evaluate(`!!${removeButton(file)}`), file);
  // Real keyboard activation removes one file, not its siblings or the draft.
  await evaluate(`${attachments}.querySelector('textarea').value = 'Retained draft'; ${attachments}.querySelector('textarea').dispatchEvent(new Event('input', {bubbles: true})); ${removeButton(files[0])}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`!${removeButton(files[0])} && ${badge}.textContent.trim() === '5'`);
  assert.equal(await evaluate(`${attachments}.querySelector('textarea').value`), 'Retained draft');
  await evaluate(`${disclosure}.click()`);
  await waitFor(`${region}.inert && ${disclosure}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`${badge}.textContent.trim()`), '5');
  await evaluate(`${disclosure}.click()`);
  await waitFor(`!${region}.inert`);
  for (const [index, file] of files.slice(1).entries()) {
    await evaluate(`${removeButton(file)}.click()`);
    await waitFor(`!${removeButton(file)} && ${badge}.textContent.trim() === '${4 - index}'`);
  }
  assert.equal(await evaluate(`${attachments}.querySelectorAll('button[aria-label^="Remove "]').length`), 0);
  assert.equal(await evaluate(`${attachments}.querySelector('textarea').value`), 'Retained draft');
  assert.deepEqual(exceptions, []);
  console.log('ChatComposer closure: draft ownership, seven-slot composition, and removable six-file attachment drawer passed');
});
