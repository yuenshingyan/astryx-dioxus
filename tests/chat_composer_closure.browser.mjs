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
  // Recipes 10/11: real menu opening/selection, not merely slot markers.
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  for (const id of ['chat-composer-footer-actions', 'chat-composer-full-featured']) {
    const recipe = `document.getElementById('${id}')`;
    const triggers = `${recipe}.querySelectorAll('button[aria-haspopup="menu"]')`;
    assert.equal(await evaluate(`${triggers}.length`), 2);
    for (const [index, labels] of [
      ['Auto', 'Model A', 'Model B', 'Model C'],
      ['Preferences', 'Keyboard shortcuts', 'About'],
    ].entries()) {
      const trigger = `${triggers}[${index}]`;
      const menu = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
      await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
      await press('ArrowDown', 'ArrowDown', 40);
      await waitFor(`${menu}.matches(':popover-open')`);
      assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('[role="menuitem"]')].map(node => node.textContent.trim())`), labels);
      await press('End', 'End', 35);
      await waitFor(`document.activeElement.textContent.trim() === ${JSON.stringify(labels.at(-1))}`);
      await press('Enter', 'Enter', 13);
      await waitFor(`!${menu}.matches(':popover-open') && document.activeElement === ${trigger} && ${recipe}.querySelector('output[data-action]').textContent === ${JSON.stringify(labels.at(-1))}`);
    }
    const mic = `${recipe}.querySelector('button[aria-label="Microphone"]')`;
    assert.equal(await evaluate(`${mic}.disabled`), false);
    assert.ok(await evaluate(`${mic}.closest('.astryx-chat-composer__send-actions') !== null`));
    assert.ok(await evaluate(`Boolean(${mic}.compareDocumentPosition(${recipe}.querySelector('button[aria-label="Send"]')) & Node.DOCUMENT_POSITION_FOLLOWING)`));
    // Pinned mic is a button-only demo. Do not claim speech capture/output.
    await evaluate(`${mic}.focus()`);
    await press('Enter', 'Enter', 13);
    assert.equal(await evaluate(`document.activeElement === ${mic}`), true);
    if (id === 'chat-composer-footer-actions') {
      await evaluate(`${recipe}.querySelector('textarea').focus()`);
      await send('Input.insertText', {text: '  Footer draft  '});
      await evaluate(`${recipe}.querySelector('button[aria-label="Send"]').click()`);
      await waitFor(`${recipe}.querySelector('output[data-submit]').textContent === 'Footer draft' && ${recipe}.querySelector('textarea').value === ''`);
    }
  }

  const full = "document.getElementById('chat-composer-full-featured')";
  const full_editor = `${full}.querySelector('textarea')`;
  assert.equal(await evaluate(`${full}.querySelector('h3').textContent`), 'ChatComposer — Full Featured');
  assert.equal(await evaluate(`${full_editor}.placeholder`), 'Ask me anything...');
  const progress = `${full}.querySelector('[role="progressbar"]')`;
  assert.equal(await evaluate(`${progress}.getAttribute('aria-valuenow')`), '50');
  assert.equal(await evaluate(`document.getElementById(${progress}.getAttribute('aria-labelledby')).textContent`), 'Context window');
  const full_files = ['design-spec.pdf', 'requirements.docx', 'wireframes.fig', 'api-spec.yaml', 'user-research.csv'];
  for (const file of full_files) assert.ok(await evaluate(`${full}.querySelector(${JSON.stringify(`button[aria-label="Remove ${file}"]`)}) !== null`));
  for (const [label, message] of [['Mention', 'Demo: a mention picker would open here'], ['Attach file', 'Demo: a file picker would open here']]) {
    await evaluate(`${full}.querySelector('button[aria-label="${label}"]').click()`);
    await waitFor(`${full}.querySelector('output[data-action]').textContent === ${JSON.stringify(message)}`);
  }
  await evaluate(`${full_editor}.focus()`);
  await send('Input.insertText', {text: '  Full recipe draft  '});
  const full_disclosure = `${full}.querySelector('button[aria-controls]:not([aria-haspopup])')`;
  const full_region = `document.getElementById(${full_disclosure}.getAttribute('aria-controls'))`;
  await evaluate(`${full_disclosure}.click()`);
  await waitFor(`${full_region}.inert`);
  assert.equal(await evaluate(`${full_editor}.value`), '  Full recipe draft  ');
  assert.equal(await evaluate(`${progress}.getAttribute('aria-valuenow')`), '50');
  assert.ok(await evaluate(`${full}.querySelector('button[aria-label="Microphone"]').closest('[inert]') === null`));
  await evaluate(`${full_disclosure}.click()`);
  await waitFor(`!${full_region}.inert`);
  await evaluate(`${full}.querySelector('button[aria-label="Remove design-spec.pdf"]').click()`);
  await waitFor(`${full}.querySelector('.astryx-badge').textContent.trim() === '4'`);
  assert.equal(await evaluate(`${full}.querySelectorAll('button[aria-label^="Remove "]').length`), 4);
  assert.equal(await evaluate(`${full_editor}.value`), '  Full recipe draft  ');
  await evaluate(`${full}.querySelector('button[aria-label="Send"]').click()`);
  await waitFor(`${full}.querySelector('output[data-submit]').textContent === 'Full recipe draft' && ${full_editor}.value === '' && ${full}.querySelector('button[aria-label="Stop"]')`);
  await evaluate(`${full}.querySelector('button[aria-label="Stop"]').click()`);
  await waitFor(`${full}.querySelector('button[aria-label="Send"]')`);
  await evaluate(`${full_editor}.focus()`);
  await send('Input.insertText', {text: '  Custom editor Enter  '});
  await press('Enter', 'Enter', 13);
  await waitFor(`${full}.querySelector('output[data-submit]').textContent === 'Custom editor Enter' && ${full_editor}.value === '' && ${full}.querySelector('button[aria-label="Stop"]')`);

  // Recipe 12 already existed: verify its pin-specific placeholder and framing.
  const showcase = "document.getElementById('chat-composer-showcase')";
  assert.equal(await evaluate(`${showcase}.querySelector('textarea').placeholder`), 'Type a message…');
  assert.equal(await evaluate(`${showcase}.style.inlineSize`), '450px');
  assert.equal(await evaluate(`${showcase}.style.maxInlineSize`), '100%');
  assert.equal(await evaluate(`${showcase}.querySelectorAll('textarea').length`), 1);
  assert.equal(await evaluate(`${showcase}.querySelectorAll('[aria-haspopup="menu"]').length`), 0);
  // Recipes 13/14 exercise existing production behavior, independently of the showcase recipe.
  const simple = "document.getElementById('chat-composer-simple')";
  const simpleEditor = `${simple}.querySelector('textarea')`;
  const simpleSend = `${simple}.querySelector('button[aria-label="Send"]')`;
  assert.equal(await evaluate(`${simple}.querySelector('h3').textContent`), 'ChatComposer — Simple');
  assert.equal(await evaluate(`${simpleEditor}.placeholder`), 'Type a message...');
  assert.equal(await evaluate(`${simpleSend}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${simpleEditor}.scrollIntoView({block:'center'}); ${simpleEditor}.focus()`);
  await send('Input.insertText', {text: '   '});
  assert.equal(await evaluate(`${simpleSend}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${simpleSend}.click()`);
  assert.equal(await evaluate(`${simple}.querySelector('output[data-submit]').textContent`), '');
  await evaluate(`${simpleEditor}.focus(); ${simpleEditor}.select()`);
  await send('Input.insertText', {text: '  Simple button submit  '});
  await waitFor(`${simpleSend}.getAttribute('aria-disabled') !== 'true'`);
  await evaluate(`${simpleSend}.click()`);
  await waitFor(`${simple}.querySelector('output[data-submit]').textContent === 'Simple button submit' && ${simpleEditor}.value === ''`);
  await evaluate(`${simpleEditor}.focus()`);
  await send('Input.insertText', {text: '  Simple Enter submit  '});
  await press('Enter', 'Enter', 13);
  await waitFor(`${simple}.querySelector('output[data-submit]').textContent === 'Simple Enter submit' && ${simpleEditor}.value === ''`);
  assert.equal(await evaluate(`${simpleSend}.getAttribute('aria-disabled')`), 'true');

  const streaming = "document.getElementById('chat-composer-streaming')";
  const streamingEditor = `${streaming}.querySelector('textarea')`;
  const streamingSend = `${streaming}.querySelector('button[aria-label="Send"]')`;
  const streamingStop = `${streaming}.querySelector('button[aria-label="Stop"]')`;
  const streamingState = `${streaming}.querySelector('[data-streaming]').textContent`;
  const stopCount = `${streaming}.querySelector('output[data-stop-count]').textContent`;
  assert.equal(await evaluate(`${streaming}.querySelector('h3').textContent`), 'ChatComposer — Streaming');
  assert.equal(await evaluate(`${streamingEditor}.value`), 'Click the send button to start streaming.');
  assert.equal(await evaluate(`${streamingEditor}.placeholder`), 'Send a message to start streaming...');
  await evaluate(`${streamingSend}.scrollIntoView({block:'center'}); ${streamingSend}.click()`);
  await waitFor(`${streamingStop} && ${streamingEditor}.value === '' && ${streamingState} === 'Streaming — click stop to cancel'`);
  assert.equal(await evaluate(`${streaming}.querySelector('output[data-submit]').textContent`), 'Click the send button to start streaming.');
  assert.equal(await evaluate(`${streamingEditor}.disabled`), false);
  assert.equal(await evaluate(`${streamingSend}`), null);
  assert.equal(await evaluate(`${streamingStop}.disabled`), false);
  await evaluate(`${streamingStop}.click()`);
  await waitFor(`${streamingSend} && !${streamingStop} && ${stopCount} === '1' && ${streamingState} === 'Send a message to start streaming'`);
  assert.equal(await evaluate(`${streamingSend}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${streamingEditor}.focus()`);
  await send('Input.insertText', {text: '  Restart streaming  '});
  await press('Enter', 'Enter', 13);
  await waitFor(`${streamingStop} && ${streaming}.querySelector('output[data-submit]').textContent === 'Restart streaming' && ${streamingEditor}.value === ''`);
  await evaluate(`${streamingStop}.focus()`);
  assert.equal(await evaluate(`document.activeElement === ${streamingStop}`), true);
  // CDP needs Enter's text to generate native button activation, not only a raw key event.
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${streamingSend} && !${streamingStop} && ${stopCount} === '2'`);
  assert.deepEqual(exceptions, []);
  console.log('ChatComposer closure: draft ownership, slots, attachments, menus, showcase, Simple submission and Streaming Stop passed (not visual parity)');
});
