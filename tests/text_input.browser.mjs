import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8321'});
  const input = `document.getElementById('name-input')`;
  await waitFor(`${input}?.labels.length === 1`);
  // TextInputShowcase at the pin: TextInput / Text Input, an empty Name field,
  // a 300px field and the exact placeholder. This is not a raster comparison.
  assert.deepEqual(await evaluate(`(() => {
    const section = document.getElementById('text-input-examples');
    return [section.querySelector('h2').textContent, section.querySelector('h3').textContent,
      ${input}.labels[0].textContent, ${input}.value, ${input}.placeholder];
  })()`), ['TextInput', 'Text Input', 'Name', '', 'Enter your name']);
  await evaluate(`${input}.focus()`);
  await send('Input.insertText', {text: 'Sam'});
  await waitFor(`document.getElementById('name-input-preview').textContent === 'Sam'`);
  assert.equal(await evaluate(`${input}.value`), 'Sam');
  assert.ok(await evaluate(`document.activeElement === ${input}`));
  const password = "document.querySelector('#text-input-examples input[type=password]')";
  assert.equal(await evaluate(`${password}.getAttribute('autocomplete')`), 'new-password');
  assert.equal(await evaluate(`${password}.value`), 'hunter42');
  await evaluate(`${password}.focus(); ${password}.select()`);
  await send('Input.insertText', {text: 'Caller accepted password'});
  await waitFor(`${password}.value === 'Caller accepted password'`);
  // A sibling state change rerenders the parent. autocomplete is only a hint;
  // it must neither restore a suggestion nor overwrite the controlled value.
  await evaluate(`document.getElementById('text-input-toggle-loading').click()`);
  await waitFor(`document.getElementById('project-loading-filter').getAttribute('aria-busy') === 'true'`);
  assert.deepEqual(await evaluate(`[${password}.getAttribute('autocomplete'), ${password}.value]`),
    ['new-password', 'Caller accepted password']);
  await evaluate(`document.getElementById('text-input-toggle-loading').click()`);
  await waitFor(`!document.getElementById('project-loading-filter').hasAttribute('aria-busy')`);
  assert.deepEqual(await evaluate(`Array.from(new FormData(document.getElementById('text-input-form')))`), [['reference', 'Reference']]);
  const disabled = "document.getElementById('disabled-text-input')";
  const readOnly = "document.getElementById('read-only-text-input')";
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  // Enter the disabled field through the real tab order, not only .focus().
  await evaluate(`${readOnly}.focus()`);
  await send('Input.insertText', {text: 'blocked'});
  assert.equal(await evaluate(`${readOnly}.value`), 'Reference');
  assert.deepEqual(await evaluate(`Array.from(new FormData(document.getElementById('text-input-form')))`), [['reference', 'Reference']]);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  await waitFor(`document.activeElement === ${disabled}`);
  await send('Input.insertText', {text: 'blocked'});
  assert.deepEqual(await evaluate(`[document.activeElement.id, document.activeElement.value, document.activeElement.getAttribute('aria-disabled')]`), ['disabled-text-input', 'Unavailable', 'true']);
  assert.ok(await evaluate(`${disabled}.readOnly && !${disabled}.disabled && ${readOnly}.readOnly`));
  assert.ok(await evaluate(`getComputedStyle(${readOnly}).color === getComputedStyle(${input}).color && getComputedStyle(${readOnly}).opacity === '1'`));
  const tipOf = control => `document.getElementById(${control}.getAttribute('aria-describedby').split(' ').at(-1))`;
  const disabledTip = tipOf(disabled);
  await waitFor(`${disabledTip}?.matches(':popover-open')`);
  assert.match(await evaluate(`${disabledTip}.textContent`), /managed by your workspace/);
  await evaluate(`${disabled}.blur()`);
  await waitFor(`!${disabledTip}.matches(':popover-open')`);
  await evaluate(`${disabled}.dispatchEvent(new PointerEvent('pointerover', {bubbles: true, pointerType: 'mouse'}))`);
  await waitFor(`${disabledTip}.matches(':popover-open')`);
  await evaluate(`${disabled}.dispatchEvent(new PointerEvent('pointerout', {bubbles: true, pointerType: 'mouse'}))`);
  await waitFor(`!${disabledTip}.matches(':popover-open')`);
  const statusButton = "document.querySelector('#email-input ~ .astryx-text-input__status-button')";
  const statusTip = tipOf(statusButton);
  await evaluate(`${statusButton}.focus()`);
  await waitFor(`${statusTip}.matches(':popover-open')`);
  assert.match(await evaluate(`${statusTip}.textContent`), /Enter a valid email address/);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await waitFor(`!${statusTip}.matches(':popover-open')`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const email = nodes.find(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value === 'Email field');
  assert.match(email?.description?.value ?? '', /Use a work email.*Enter a valid email address/);
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value === 'Name'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value === 'Filter projects'));
  const labelHelp = "document.querySelector('#text-input-examples button[aria-label=\"About Field tooltip\"]')";
  const labelTip = tipOf(labelHelp);
  await evaluate(`${labelHelp}.focus()`);
  await waitFor(`${labelTip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${labelTip}.textContent`), 'Your unique API key for authentication. Keep this secret!');
  await evaluate(`${labelHelp}.blur()`);
  await waitFor(`!${labelTip}.matches(':popover-open')`);
  const filter = "document.getElementById('project-loading-filter')";
  const toggle = "document.getElementById('text-input-toggle-loading')";
  const spinner = `${filter}.parentElement.querySelector('.astryx-spinner')`;
  const clear = `${filter}.parentElement.querySelector('.astryx-input-clear-button')`;
  await evaluate(`${filter}.focus(); ${toggle}.click()`);
  await waitFor(`${filter}.getAttribute('aria-busy') === 'true' && ${spinner}?.getAttribute('aria-hidden') === 'true'`);
  assert.ok(await evaluate(`${spinner}.compareDocumentPosition(${clear}) & Node.DOCUMENT_POSITION_FOLLOWING`));
  await evaluate(`${filter}.select()`);
  await send('Input.insertText', {text: 'Updated filter'});
  await waitFor(`${filter}.value === 'Updated filter' && document.activeElement === ${filter}`);
  await evaluate(`${clear}.click()`);
  await waitFor(`${filter}.value === '' && document.activeElement === ${filter} && !${clear} && ${spinner}`);
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${filter}.hasAttribute('aria-busy') && !${spinner}`);
  assert.ok(await evaluate(`(() => {
    const field = ${input}.closest('.astryx-text-input-field');
    return field.getBoundingClientRect().width === 300 &&
      ${input}.parentElement.getBoundingClientRect().width === 300 &&
      ${input}.labels[0].getBoundingClientRect().width === 300;
  })()`));
  const row = "document.getElementById('text-input-filter-bar')";
  const narrowField = "document.getElementById('narrow-filter').closest('.astryx-text-input-field')";
  await evaluate(`${row}.style.width = '170px'`);
  assert.ok(await evaluate(`${row}.lastElementChild.getBoundingClientRect().top >= ${narrowField}.getBoundingClientRect().bottom`));
  const wrappedWidth = await evaluate(`${narrowField}.getBoundingClientRect().width`);
  await evaluate(`${row}.style.flexWrap = 'nowrap'`);
  assert.ok(await evaluate(`${narrowField}.getBoundingClientRect().width < ${wrappedWidth} && ${row}.scrollWidth <= ${row}.clientWidth`));

  const editor = "document.getElementById('text-input-action')";
  const mount = "document.getElementById('text-input-mount-editor')";
  const finish = "document.getElementById('text-input-finish-action')";
  const events = "document.getElementById('text-input-action-events').textContent";
  const keys = "document.getElementById('text-input-key-events').textContent";
  await evaluate(`${mount}.focus(); ${mount}.click()`);
  await waitFor(`${editor} && document.activeElement === ${editor}`);
  const keydown = async (options, expected) => {
    await evaluate(`${editor}.dispatchEvent(new KeyboardEvent('keydown', {bubbles: true, ...${JSON.stringify(options)}}))`);
    await waitFor(`${keys} === '${expected}'`);
  };
  // Independently test native isComposing, lifecycle state, and Safari's 229
  // fallback; every conversion key must still reach the ordinary callback.
  await keydown({key: 'Enter', isComposing: true}, '0/1');
  await evaluate(`${editor}.dispatchEvent(new CompositionEvent('compositionstart', {bubbles: true}))`);
  await keydown({key: 'Enter'}, '0/2');
  await evaluate(`${editor}.dispatchEvent(new CompositionEvent('compositionend', {bubbles: true}))`);
  await keydown({key: 'Enter', keyCode: 229}, '0/3');
  await keydown({key: 'ArrowDown', code: 'ArrowDown'}, '0/4');
  await keydown({key: 'Enter', code: 'Enter'}, '1/5');

  const replace = async text => {
    await evaluate(`${editor}.focus(); ${editor}.select()`);
    await send('Input.insertText', {text});
  };
  const busy = `${editor}.getAttribute('aria-busy') === 'true'`;
  const actionSpinner = `${editor}.parentElement.querySelector('.astryx-spinner')`;
  await replace('First draft');
  await waitFor(`${events} === 'change;action;' && ${editor}.value === 'First draft' && ${busy} && ${actionSpinner}`);
  await replace('Second draft');
  await waitFor(`${events} === 'change;action;change;action;' && ${editor}.value === 'Second draft'`);
  await evaluate(`${finish}.click()`);
  await waitFor(`${events} === 'change;action;change;action;settled;' && ${editor}.value === 'Second draft' && ${busy}`);
  await evaluate(`${finish}.click()`);
  await waitFor(`${events} === 'change;action;change;action;settled;settled;' && ${editor}.value === 'Saved project' && !(${busy}) && !${actionSpinner}`);
  await evaluate(`document.getElementById('text-input-cancel-action').click()`);
  await waitFor(`document.getElementById('text-input-cancel-action').checked`);
  await replace('Cancelled draft');
  await waitFor(`${events}.endsWith('settled;settled;change;') && ${editor}.value === 'Saved project' && !(${busy}) && !${actionSpinner}`);
  const actionClear = `${editor}.parentElement.querySelector('.astryx-input-clear-button')`;
  await evaluate(`${actionClear}.focus(); ${actionClear}.click()`);
  await waitFor(`${events}.endsWith('settled;settled;change;change;') && ${editor}.value === 'Saved project' && document.activeElement === ${editor} && !(${busy}) && !${actionSpinner}`);
  assert.deepEqual(exceptions, []);
  console.log('TextInput: editing, validation, layout, key guards, and optimistic actions passed');
});
