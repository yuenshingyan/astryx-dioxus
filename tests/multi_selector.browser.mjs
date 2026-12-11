import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8330'});
  const select = "document.querySelector('#multi-selector-examples select')";
  const output = "document.querySelector('#multi-selector-examples output').textContent";
  const values = `Array.from(${select}.selectedOptions, option => option.value)`;
  await waitFor(select);
  assert.ok(await evaluate(`${select}.multiple && ${select}.validity.valueMissing`));
  assert.match(await evaluate(`${select}.labels[0].textContent`), /Columns/);
  const choose = choices => evaluate(`(() => {
    for (const option of ${select}.options) option.selected = ${JSON.stringify(choices)}.includes(option.value);
    ${select}.dispatchEvent(new Event('change', {bubbles:true}));
  })()`);
  await choose(['Role']);
  await waitFor(`${output} === 'Role'`);
  await choose(['Name', 'Role']);
  await waitFor(`${output} === 'Role, Name'`);
  await choose(['Created']);
  await waitFor(`JSON.stringify(${values}) === '["Name","Role"]' && ${select}.getAttribute('aria-invalid') === 'true'`);
  assert.ok(await evaluate(`${select}.validity.valid`));
  assert.equal(await evaluate("document.getElementById('multi-selector-columns-error').dataset.variant"), 'attached');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'listbox' && node.name?.value.includes('Columns') && /Choose columns for the report\..*Created is not available for this report\./.test(node.description?.value ?? '')));
  assert.deepEqual(await evaluate(`new FormData(${select}.form).getAll('columns')`), ['Name', 'Role']);
  const toggle = "document.getElementById('multi-selector-toggle-loading')";
  const spinner = `${select}.parentElement.querySelector('.astryx-spinner[aria-hidden=true]')`;
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${select}.focus(); ${toggle}.click()`);
  await waitFor(`${select}.getAttribute('aria-busy') === 'true' && ${spinner}`);
  assert.ok(await evaluate(`document.activeElement === ${select} && !${select}.disabled`));
  assert.deepEqual(await evaluate(`new FormData(${select}.form).getAll('columns')`), ['Name', 'Role']);
  await choose(['Name']);
  await waitFor(`${output} === 'Name' && !${select}.hasAttribute('aria-invalid') && !document.getElementById('multi-selector-columns-error')`);
  assert.equal(await evaluate(`document.getElementById(${select}.getAttribute('aria-describedby')).textContent`), 'Choose columns for the report.');
  assert.deepEqual(await evaluate(`new FormData(${select}.form).getAll('columns')`), ['Name']);
  assert.ok(await evaluate(`document.activeElement === ${select} && ${select}.getAttribute('aria-busy') === 'true'`));
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${select}.hasAttribute('aria-busy') && !${spinner}`);
  const issueLabels = "document.getElementById('multi-combobox-issue-labels')";
  const input = `${issueLabels}.querySelector('[role=combobox]')`;
  const options = `${issueLabels}.querySelectorAll('[role=option]')`;
  const active = `document.getElementById(${input}.getAttribute('aria-activedescendant'))`;
  const removeLabel = label => `${issueLabels}.querySelector('button[aria-label="Remove ${label}"]')`;
  const removeDocs = removeLabel('Documentation');
  const key = async (key, windowsVirtualKeyCode, {code = key, text} = {}) => {
    const event = {key, code, windowsVirtualKeyCode};
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...event, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  await waitFor(input);
  assert.equal(await evaluate(`${input}.getAttribute('aria-expanded')`), 'false');
  assert.ok(await evaluate(`!${issueLabels}.querySelector('[role=listbox]') && !${input}.hasAttribute('aria-activedescendant')`));
  assert.ok(await evaluate(`Boolean(${removeLabel('Bug')})`));
  await evaluate(`${input}.focus()`);
  await key('ArrowDown', 40);
  await waitFor(`${active}?.textContent.includes('Bug')`);
  const listbox = `document.getElementById(${input}.getAttribute('aria-controls'))`;
  assert.ok(await evaluate(`${listbox}?.getAttribute('role') === 'listbox' && ${listbox}.getAttribute('aria-multiselectable') === 'true' && ${listbox}.contains(${active})`));
  assert.ok(await evaluate(`document.activeElement === ${input} && ${active}.getAttribute('aria-checked') === 'true'`));
  await key('ArrowDown', 40);
  await waitFor(`${active}?.textContent.includes('Documentation')`);
  assert.ok(await evaluate(`document.activeElement === ${input} && ${active}.getAttribute('aria-checked') === 'false'`));
  await key('ArrowUp', 38);
  await waitFor(`${active}?.textContent.includes('Bug')`);
  assert.ok(await evaluate(`document.activeElement === ${input}`));
  await key('ArrowDown', 40);
  await waitFor(`${active}?.textContent.includes('Documentation')`);
  await key('Enter', 13);
  await waitFor(`${removeDocs} && ${active}?.getAttribute('aria-checked') === 'true'`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-expanded')`), 'true');
  assert.ok(await evaluate(`document.activeElement === ${input}`));
  const documentationId = await evaluate(`${input}.getAttribute('aria-activedescendant')`);
  // Both Enter directions must keep the same active option and open surface.
  for (const isSelected of [false, true]) {
    await key('Enter', 13);
    await waitFor(`${active}?.getAttribute('aria-checked') === '${isSelected}' && Boolean(${removeDocs}) === ${isSelected}`);
    assert.equal(await evaluate(`${input}.getAttribute('aria-activedescendant')`), documentationId);
    assert.ok(await evaluate(`document.activeElement === ${input} && ${input}.getAttribute('aria-expanded') === 'true' && ${listbox}.contains(${active})`));
  }
  const point = await evaluate(`(() => {
    const row = ${options}[1];
    row.scrollIntoView({block: 'center', behavior: 'instant'});
    const {x, y, width, height} = row.getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`);
  // Real pointer presses exercise mousedown focus retention, in both toggle directions.
  for (const isSelected of [false, true, false]) {
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...point, button: 'left', clickCount: 1});
    }
    await waitFor(`${options}[1]?.getAttribute('aria-checked') === '${isSelected}' && Boolean(${removeDocs}) === ${isSelected}`);
    assert.ok(await evaluate(`document.activeElement === ${input} && ${input}.getAttribute('aria-expanded') === 'true' && ${listbox}.contains(${active})`));
  }
  await send('Input.insertText', {text: 'doc'});
  await waitFor(`${options}.length === 1 && ${active}?.textContent.includes('Documentation')`);
  await key('Enter', 13);
  await waitFor(removeDocs);
  await key('Escape', 27);
  await waitFor(`${input}.getAttribute('aria-expanded') === 'false'`);
  await evaluate(`${removeDocs}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${removeDocs}`));
  // Chromium activates a native button from Enter's character event, not just keydown.
  await key('Enter', 13, {text: '\r'});
  await waitFor(`!${removeDocs}`);
  await waitFor(`document.activeElement === ${input}`);
  assert.ok(await evaluate(`${removeLabel('Bug')} && ${input}.value === 'doc' && ${input}.getAttribute('aria-expanded') === 'false'`));

  const removeBug = removeLabel('Bug');
  await evaluate(`${removeBug}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${removeBug}`));
  await key(' ', 32, {code: 'Space', text: ' '});
  await waitFor(`!${removeBug}`);
  await waitFor(`document.activeElement === ${input}`);
  assert.ok(await evaluate(`${input}.value === 'doc' && ${input}.getAttribute('aria-expanded') === 'false'`));
  assert.deepEqual(exceptions, []);
  console.log('MultiSelector: native selection and Issue Labels interaction passed');
});
