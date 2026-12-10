import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8207'});
  const group = `document.getElementById('notification-preferences')`;
  await waitFor(`${group}?.querySelectorAll('ul > li').length === 3`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const ax = nodes.find(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Notification preferences');
  assert.ok(ax);
  assert.equal(ax.description?.value, 'Choose how you would like to be notified');
  assert.ok(await evaluate(`${group}.querySelector('ul').hasAttribute('data-dividers')`));
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const key = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  const tab = () => key('Tab', 'Tab', 9);
  const space = () => key(' ', 'Space', 32);
  const input = `${group}.querySelectorAll('input')[1]`;
  await evaluate(`${group}.querySelector('input').focus()`);
  await tab();
  assert.ok(await evaluate(`document.activeElement === ${input}`));
  await space();
  await waitFor(`${input}.dataset.checked === 'true'`);
  assert.ok(await evaluate(`${input} === document.activeElement && ${group}.querySelectorAll(':checked').length === 2`));
  const states = `document.getElementById('checkbox-list-item-states')`;
  await waitFor(`${states}.querySelector('input').indeterminate`);
  const updated = await send('Accessibility.getFullAXTree');
  const checkbox = name => updated.nodes.find(node => !node.ignored && node.role?.value === 'checkbox' && node.name?.value === name);
  const property = (node, name) => node?.properties?.find(prop => prop.name === name)?.value?.value;
  assert.equal(checkbox('Team access')?.description?.value, 'Some teams have access');
  assert.equal(property(checkbox('Team access'), 'checked'), 'mixed');
  assert.equal(checkbox('Guest access')?.description?.value, 'Managed by your administrator');
  assert.equal(property(checkbox('Guest access'), 'disabled'), true);
  assert.equal(property(checkbox('Guest access'), 'checked'), 'true');
  assert.ok(checkbox('Pro plan Recommended option'));

  const guest = `${states}.querySelectorAll('input')[1]`;
  const guestRow = `${guest}.closest('li')`;
  await evaluate(`${states}.querySelector('input').focus()`);
  await tab();
  assert.ok(await evaluate(`document.activeElement === ${guest} && ${guest}.matches(':focus-visible') && !${guest}.disabled`));
  // Computed paint only: the existing indicator owns the outline, not the row.
  assert.ok(await evaluate(`getComputedStyle(${guest}.nextElementSibling).outlineStyle !== 'none' && getComputedStyle(${guestRow}).outlineStyle === 'none'`));
  assert.ok(await evaluate(`(() => {
    const disabledColor = getComputedStyle(${guest}.labels[0]).color;
    return [...${guestRow}.querySelectorAll('.astryx-item__label, .astryx-item__description')]
      .every(slot => getComputedStyle(slot).color === disabledColor);
  })()`));
  assert.equal(await evaluate(`${guestRow}.hasAttribute('data-selected')`), false);
  assert.equal(await evaluate(`${input}.closest('li').dataset.selected`), 'selected');
  await space();
  assert.ok(await evaluate(`document.activeElement === ${guest} && ${guest}.checked`));
  const {x, y} = await evaluate(`(() => {
    ${guest}.scrollIntoView({block: 'center'});
    const r = ${guest}.getBoundingClientRect();
    return {x: r.x + r.width / 2, y: r.y + r.height / 2};
  })()`);
  assert.ok(await evaluate(`document.elementFromPoint(${x}, ${y}) === ${guest}`));
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
  }
  assert.ok(await evaluate(`document.activeElement === ${guest} && ${guest}.checked`));
  assert.match(await evaluate(`document.getElementById('checkbox-list-disabled-requests').textContent`), /: 0$/);
  await tab();
  assert.ok(await evaluate(`document.activeElement === ${states}.querySelectorAll('input')[2]`));
  assert.equal(await evaluate(`${states}.querySelectorAll('li[tabindex]').length`), 0);
  const bulk = `document.getElementById('checkbox-list-select-all')`;
  const selectAll = `${bulk}.querySelector('input')`;
  await waitFor(`${selectAll}.indeterminate`);
  assert.deepEqual(await evaluate(`[...${bulk}.querySelectorAll('input')].map(input => [input.labels[0].textContent, input.checked, input.indeterminate])`), [
    ['Select all', false, true],
    ['Transaction history', true, false],
    ['Account statements', false, false],
    ['Tax documents', false, false],
    ['Invoices', false, false],
  ]);
  const bulkAX = await send('Accessibility.getFullAXTree');
  const allAX = bulkAX.nodes.find(node => !node.ignored && node.role?.value === 'checkbox' && node.name?.value === 'Select all');
  assert.equal(property(allAX, 'checked'), 'mixed');
  assert.equal(await evaluate(`${bulk}.querySelectorAll(':checked').length`), 1);
  await evaluate(`${selectAll}.focus()`);
  await space();
  await waitFor(`!${selectAll}.indeterminate && ${bulk}.querySelectorAll(':checked').length === 5`);
  await space();
  await waitFor(`!${selectAll}.indeterminate && ${bulk}.querySelectorAll(':checked').length === 0`);
  await evaluate(`${bulk}.querySelectorAll('input')[2].focus()`);
  await space();
  await waitFor(`${selectAll}.indeterminate && ${bulk}.querySelectorAll(':checked').length === 1`);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#checkbox-list-add-ons .astryx-item__end')]
    .map(slot => slot.textContent.trim())`), ['$0/mo', '$9/mo', 'Custom']);

  const form = `document.getElementById('checkbox-list-required-form')`;
  const required = `document.getElementById('checkbox-list-required')`;
  const excel = `${required}.querySelector('input')`;
  const csv = `${required}.querySelectorAll('input')[1]`;
  const count = `document.getElementById('checkbox-list-submissions').textContent.trim()`;
  const submit = () => evaluate(`${form}.requestSubmit()`);
  const clickById = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  await waitFor(`${csv}.required`);
  assert.equal(await evaluate(`${required}.querySelectorAll('input[required]').length`), 1);
  assert.equal(await evaluate(`${excel}.required`), false);
  assert.ok(await evaluate(`[...${required}.querySelectorAll('input')].every(input => input.getAttribute('aria-invalid') === 'true')`));
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${csv} && ${count} === '0'`));

  await clickById('checkbox-list-reverse');
  const pdf = `${required}.querySelectorAll('input')[1]`;
  await waitFor(`${pdf}.labels[0].textContent === 'PDF' && ${pdf}.required`);
  assert.equal(await evaluate(`${required}.querySelectorAll('input[required]').length`), 1);
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${pdf} && ${count} === '0'`));
  // Selecting a different option satisfies the whole group.
  const reorderedCsv = `${required}.querySelectorAll('input')[2]`;
  await evaluate(`${reorderedCsv}.focus()`);
  await space();
  await waitFor(`${reorderedCsv}.checked && !${required}.querySelector('input[required]')`);
  await submit();
  await waitFor(`${count} === '1'`);
  await evaluate(`${reorderedCsv}.focus()`);
  await space();
  await waitFor(`!${reorderedCsv}.checked && ${pdf}.required`);

  await clickById('checkbox-list-disable');
  await waitFor(`${required}.getAttribute('aria-disabled') === 'true' && !${pdf}.required`);
  const tooltip = `document.getElementById(${required}.getAttribute('aria-describedby').split(' ').at(-1))`;
  assert.ok(await evaluate(`${tooltip}.getAttribute('role') === 'tooltip'
    && ${pdf}.getAttribute('aria-describedby').split(' ').at(-1) === ${tooltip}.id`));
  await evaluate(`${excel}.focus()`);
  await tab();
  await waitFor(`document.activeElement === ${pdf} && ${tooltip}.matches(':popover-open')`);
  await space();
  await evaluate(`${reorderedCsv}.click()`);
  assert.equal(await evaluate(`${required}.querySelectorAll(':checked').length`), 0);
  await evaluate(`${pdf}.blur()`);
  await waitFor(`!${tooltip}.matches(':popover-open')`);
  const hover = await evaluate(`(() => {
    const row = ${pdf}.closest('li');
    row.scrollIntoView({block: 'center'});
    const rect = row.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...hover});
  await waitFor(`${tooltip}.matches(':popover-open')`);
  await submit();
  await waitFor(`${count} === '2'`);

  await clickById('checkbox-list-read-only');
  await waitFor(`${pdf}.readOnly && !${pdf}.required && !${required}.hasAttribute('aria-disabled')`);
  assert.equal(await evaluate(`${required}.querySelector('[aria-disabled="true"]').labels[0].textContent`), 'Excel');
  await evaluate(`${pdf}.focus()`);
  await space();
  await evaluate(`${pdf}.click()`);
  assert.ok(await evaluate(`!${pdf}.checked && getComputedStyle(${pdf}.nextElementSibling).opacity === '1'
    && !${pdf}.closest('li').classList.contains('astryx-checkbox-list-item--disabled')`));
  assert.ok(await evaluate(`[${required}, ...${required}.querySelectorAll('input')].every(element =>
    (element.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean)
      .every(id => document.getElementById(id)?.getAttribute('role') !== 'tooltip'))`));
  await submit();
  await waitFor(`${count} === '3'`);
  await clickById('checkbox-list-edit');
  await waitFor(`${pdf}.required && !${pdf}.readOnly`);
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${pdf} && ${count} === '3'`));
  assert.deepEqual(exceptions, []);
  console.log('CheckboxList: naming, selection and focus, bulk selection and end content, native group validation, disabled reason and read-only guards passed');
});
