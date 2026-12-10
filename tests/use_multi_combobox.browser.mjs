import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8330'});
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  const press = async (key, windowsVirtualKeyCode, {code = key, text} = {}) => {
    const event = {key, code, windowsVirtualKeyCode};
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...event, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const active = control => `document.getElementById(${control}.getAttribute('aria-activedescendant'))`;
  const isOpen = control => `${control}.getAttribute('aria-expanded') === 'true'`;
  const input = "document.querySelector('#multi-combobox-issue-labels input[role=combobox]')";
  const live = "document.querySelector('[data-astryx-live-region=polite]')";
  await waitFor(input);
  await evaluate(`${input}.focus(); ${input}.click()`);
  await waitFor(isOpen(input));
  assert.ok(await evaluate(`!${active(input)}`));
  await press('Escape', 27);
  await waitFor(`!(${isOpen(input)})`);
  assert.ok(await evaluate(`document.activeElement === ${input}`), 'Escape retains input focus for Enter reopening');
  await press('Enter', 13);
  await waitFor(isOpen(input));
  assert.ok(await evaluate(`!${input}.hasAttribute('aria-activedescendant')`));
  assert.ok(await evaluate(`document.activeElement === ${input} && ${input}.value === ''`), 'Enter reopens without moving focus or editing the query');
  await press('PageDown', 34);
  await waitFor(`${active(input)}?.textContent.includes('Good first issue')`);
  await press('PageUp', 33);
  await waitFor(`${active(input)}?.textContent.includes('Bug')`);
  await send('Input.insertText', {text: 'a'});
  await waitFor(`${input}.value === 'a' && ${live}?.textContent === '3 labels'`);
  assert.equal(await evaluate("document.querySelectorAll('#multi-combobox-issue-labels [role=option]').length"), 3,
    'plural announcement matches the changed query result count');
  assert.ok(await evaluate(`${live}.getAttribute('role') === 'status' && ${live}.getAttribute('aria-live') === 'polite' && ${live}.getAttribute('aria-atomic') === 'true'`),
    'result counts use the shared useAnnounce polite atomic channel');
  await evaluate(`${input}.select()`);
  await send('Input.insertText', {text: 'doc'});
  await waitFor(`${active(input)}?.textContent.includes('Documentation')`);
  await waitFor(`${live}?.textContent === '1 label'`);
  assert.equal(await evaluate("document.querySelectorAll('#multi-combobox-issue-labels [role=option]').length"), 1,
    'singular announcement matches the changed query result count');
  await press(' ', 32, {code: 'Space', text: ' '});
  await waitFor(`${input}.value === 'doc '`);
  assert.equal(await evaluate(`${active(input)}.getAttribute('aria-checked')`), 'false');
  await press('Backspace', 8);
  await waitFor(`${input}.value === 'doc'`);
  const beforeCaretKeys = await evaluate(`${input}.getAttribute('aria-activedescendant')`);
  await press('Home', 36);
  await waitFor(`${input}.selectionStart === 0`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-activedescendant')`), beforeCaretKeys);
  await press('Delete', 46);
  await waitFor(`${input}.value === 'oc' && ${active(input)}?.textContent.includes('Documentation')`);
  await press('End', 35);
  await waitFor(`${input}.selectionStart === 2`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-activedescendant')`), beforeCaretKeys);
  await press('Enter', 13);
  await waitFor(`${active(input)}?.getAttribute('aria-checked') === 'true'`);
  assert.ok(await evaluate(`${isOpen(input)} && document.activeElement === ${input}`));
  const toggledId = await evaluate(`${input}.getAttribute('aria-activedescendant')`);
  for (const checked of ['false', 'true']) {
    await press('Enter', 13);
    await waitFor(`${active(input)}?.getAttribute('aria-checked') === '${checked}'`);
    assert.ok(await evaluate(`${isOpen(input)} && document.activeElement === ${input}`),
      'both removal and addition keep the multiselect open and focused');
    assert.equal(await evaluate(`${input}.getAttribute('aria-activedescendant')`), toggledId,
      'toggling retains the active option');
  }
  await send('Input.insertText', {text: 'zzz'});
  await waitFor(`${live}?.textContent === 'No labels match'`);
  assert.equal(await evaluate("document.querySelectorAll('#multi-combobox-issue-labels [role=option]').length"), 0,
    'empty announcement matches the changed query result count');
  await waitFor(`!${input}.hasAttribute('aria-activedescendant')`);
  assert.ok(await evaluate(isOpen(input)), 'open with no results has no active descendant');
  await press('Escape', 27);
  await waitFor(`!(${isOpen(input)})`);
  assert.ok(await evaluate(`!${input}.hasAttribute('aria-activedescendant')`),
    'closed control omits the attribute rather than rendering an empty ID');
  await evaluate(`${input}.click()`);
  assert.ok(await evaluate(`!(${isOpen(input)}) && !${input}.hasAttribute('aria-activedescendant')`));

  const section = "document.getElementById('multi-combobox-grid')";
  const trigger = `${section}.querySelector('[role=combobox]')`;
  const grid = "document.getElementById('multi-combobox-columns-grid')";
  const selection = `${section}.querySelector('output').textContent`;
  const detail = `${section}.querySelector('[role=status]')?.textContent`;
  const itemId = (index, action = false) => `multi-combobox-columns-grid-item-${index}${action ? '-action' : ''}`;
  const haveActive = (index, action) => waitFor(`${active(trigger)}?.id === '${itemId(index, action)}'`);
  const hover = (index, action) => evaluate(`document.getElementById('${itemId(index, action)}')
    .dispatchEvent(new MouseEvent('mousemove', {bubbles: true}))`);
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await haveActive(1);
  await press('ArrowRight', 39);
  await haveActive(1, true);
  await press('Enter', 13);
  await waitFor(`${detail} === 'Name displays the full column title.'`);
  assert.equal(await evaluate(selection), '');
  await press('ArrowLeft', 37);
  await haveActive(1);
  await press(' ', 32, {code: 'Space', text: ' '});
  await waitFor(`${selection} === 'Name'`);
  assert.ok(await evaluate(`${isOpen(trigger)} && document.activeElement === ${trigger}`));
  await press('Delete', 46);
  assert.equal(await evaluate(selection), 'Name');
  await press('ArrowDown', 40);
  await haveActive(2);
  assert.equal(await evaluate(`document.getElementById('${itemId(2, true)}')`), null);
  await press('ArrowRight', 39);
  assert.equal(await evaluate(`${active(trigger)}.id`), itemId(2));

  await evaluate(`${section}.style.direction = 'rtl'`);
  await press('Home', 36);
  await haveActive(1);
  await press('ArrowLeft', 37);
  await haveActive(1, true);
  await press('ArrowRight', 39);
  await haveActive(1);
  await press('End', 35);
  await haveActive(4);
  await waitFor(`${grid}.scrollTop > 0`);
  const scrollTop = await evaluate(`${grid}.scrollTop`);
  await hover(0);
  assert.equal(await evaluate(`${active(trigger)}.id`), itemId(4));
  await hover(1);
  await haveActive(1);
  assert.equal(await evaluate(`${grid}.scrollTop`), scrollTop, 'option hover does not scroll');
  assert.ok(await evaluate(`document.activeElement === ${trigger}`), 'option hover retains control focus');
  assert.equal(await evaluate(`${active(trigger)}.getAttribute('role')`), 'gridcell');
  await hover(0, true);
  await haveActive(0, true);
  assert.equal(await evaluate(`${active(trigger)}.getAttribute('role')`), 'gridcell');
  assert.equal(await evaluate(`${grid}.scrollTop`), scrollTop);
  assert.ok(await evaluate(`document.activeElement === ${trigger}`));
  await press('Enter', 13);
  await waitFor(`${detail} === 'Archived columns are managed by your administrator.'`);
  assert.equal(await evaluate(selection), 'Name');
  await press('Home', 36);
  await haveActive(1);
  await press('ArrowLeft', 37);
  await haveActive(1, true);
  await press('Enter', 13);
  await waitFor(`${detail} === 'Name displays the full column title.'`);
  assert.equal(await evaluate(selection), 'Name', 'RTL action activation does not toggle selection');
  assert.ok(await evaluate(`${isOpen(trigger)} && document.activeElement === ${trigger}`));
  await press('ArrowRight', 39);
  await haveActive(1);
  await press('Tab', 9);
  await waitFor(`!(${isOpen(trigger)}) && document.activeElement !== ${trigger}`);
  assert.ok(await evaluate(`!${trigger}.hasAttribute('aria-activedescendant')`));
  await evaluate(`${trigger}.focus()`);
  await press('Backspace', 8);
  await waitFor(`${selection} === ''`);
  assert.deepEqual(exceptions, []);
  console.log('useMultiCombobox: search, listbox, LTR/RTL grid, focus and scrolling passed');
});
