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
  // Pinned CheckboxListShowcase: compare every option, not just the group name.
  const notificationOptions = [
    ['Email', 'Weekly digest every Monday', true],
    ['Push notification', 'Instant alerts on your device', false],
    ['SMS', 'Standard messaging rates apply', false],
  ];
  assert.deepEqual(await evaluate(`[...${group}.querySelectorAll('ul > li')].map(row => [
    row.querySelector('.astryx-item__label').textContent.trim(),
    row.querySelector('.astryx-item__description').textContent.trim(),
    row.querySelector('input').checked,
  ])`), notificationOptions);
  for (const [name, description, checked] of notificationOptions) {
    const option = nodes.find(node => !node.ignored && node.role?.value === 'checkbox' && node.name?.value === name);
    assert.ok(option, `Notification checkbox: ${name}`);
    assert.equal(option.description?.value, description);
    assert.equal(option.properties?.find(prop => prop.name === 'checked')?.value?.value, String(checked));
  }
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
  // Pinned WithEndContent: price/status must remain in each option's trailing slot,
  // with its original semantic variant, not folded into the checkbox name.
  const addOns = `document.getElementById('checkbox-list-add-ons')`;
  const addOnRows = () => evaluate(`[...${addOns}.querySelectorAll('ul > li')].map(row => [
    row.querySelector('.astryx-item__label').textContent.trim(),
    row.querySelector('.astryx-item__description').textContent.trim(),
    row.querySelector('input').checked,
    row.querySelector('.astryx-item__end .astryx-badge__label').textContent.trim(),
    row.querySelector('.astryx-item__end .astryx-badge').dataset.variant,
  ])`);
  const expectedAddOns = [
    ['Free tier', 'Basic features included', true, '$0/mo', 'success'],
    ['Pro tier', 'Advanced analytics and integrations', false, '$9/mo', 'info'],
    ['Enterprise', 'Custom solutions and dedicated support', false, 'Custom', 'purple'],
  ];
  assert.deepEqual(await addOnRows(), expectedAddOns);
  assert.ok(await evaluate(`${addOns}.querySelector('ul').hasAttribute('data-dividers')`));
  const addOnAX = (await send('Accessibility.getFullAXTree')).nodes;
  assert.ok(addOnAX.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Add-on packages'));
  // Resolve these exact inputs: another showcase can also name a checkbox Enterprise.
  const {root} = await send('DOM.getDocument');
  const {nodeIds: addOnInputIds} = await send('DOM.querySelectorAll', {
    nodeId: root.nodeId, selector: '#checkbox-list-add-ons input',
  });
  assert.equal(addOnInputIds.length, expectedAddOns.length);
  for (const [index, [name, description, checked]] of expectedAddOns.entries()) {
    const {nodes: optionNodes} = await send('Accessibility.getPartialAXTree', {
      nodeId: addOnInputIds[index], fetchRelatives: false,
    });
    const option = optionNodes.find(node => !node.ignored && node.role?.value === 'checkbox');
    assert.ok(option, `Add-on checkbox: ${name}`);
    assert.equal(option.name?.value, name, `Add-on checkbox name excludes badge: ${name}`);
    assert.equal(option.description?.value, description);
    assert.equal(property(option, 'checked'), String(checked));
  }
  const addOnInput = index => `${addOns}.querySelectorAll('input')[${index}]`;
  await evaluate(`${addOnInput(1)}.focus()`);
  await space();
  await waitFor(`${addOnInput(1)}.checked`);
  assert.deepEqual(await addOnRows(), expectedAddOns.map((row, index) => index === 1 ? [...row.slice(0, 2), true, ...row.slice(3)] : row));
  await evaluate(`${addOnInput(0)}.focus()`);
  await space();
  await waitFor(`!${addOnInput(0)}.checked`);
  assert.deepEqual(await addOnRows(), expectedAddOns.map((row, index) => [...row.slice(0, 2), index === 1, ...row.slice(3)]));
  // Restore the named example while proving controlled state is reversible.
  for (const index of [0, 1]) {
    await evaluate(`${addOnInput(index)}.focus()`);
    await space();
    await waitFor(`${addOnInput(index)}.checked === ${index === 0}`);
  }
  assert.deepEqual(await addOnRows(), expectedAddOns);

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
