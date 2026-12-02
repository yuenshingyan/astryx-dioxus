import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8191'});
  const group = `document.getElementById('sort-options')`;
  const sortHeading = `document.getElementById('sort-options-heading')`;
  const sortTrigger = `document.querySelector('#dropdown-menu-radio-group-examples [aria-haspopup=menu]')`;
  const settingsTrigger = `document.querySelector('#dropdown-menu-group-with-selectable [aria-haspopup=menu]')`;
  const menu = trigger => `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const open = trigger => `${menu(trigger)}.matches(':popover-open')`;
  const checked = group => `[...${group}.querySelectorAll('[role=menuitemradio][aria-checked=true]')].map(row => row.textContent.trim())`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  const openWithKeyboard = async trigger => {
    await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
    await press('ArrowDown', 'ArrowDown', 40);
    await waitFor(open(trigger));
  };
  const assertSortGroupName = async expected => {
    const {root} = await send('DOM.getDocument');
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#sort-options'});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(node.ignored, false);
    assert.equal(node.role?.value, 'group');
    assert.equal(node.name?.value, expected);
  };
  await waitFor(`${group}?.dataset.mountedRoot === 'sort-options'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await openWithKeyboard(sortTrigger);
  assert.deepEqual(await evaluate(`(() => {
    const group = ${group};
    const css = getComputedStyle(group);
    const rows = [...group.children];
    const rects = rows.map(row => row.getBoundingClientRect());
    return [group.tagName, group.parentElement === ${menu(sortTrigger)}, group.getAttribute('role'),
      group.getAttribute('aria-label'), group.getAttribute('aria-labelledby'), group.hasAttribute('tabindex'),
      css.display, css.flexDirection, css.rowGap, rows.map(row => row.getAttribute('role')),
      rects.slice(1).map((rect, i) => rect.top - rects[i].bottom)];
  })()`), ['DIV', true, 'group', 'Sort by', 'sort-options-heading', false, 'flex', 'column', '2px',
    ['menuitemradio', 'menuitemradio', 'menuitemradio'], [2, 2]]);
  await assertSortGroupName('Sort options');
  // Break the visible reference without changing either naming attribute on the group.
  await evaluate(`${sortHeading}.id = 'sort-options-heading-temporary'`);
  try {
    await assertSortGroupName('Sort by');
  } finally {
    await evaluate(`document.getElementById('sort-options-heading-temporary').id = 'sort-options-heading'`);
  }
  assert.deepEqual(await evaluate(checked(group)), []);
  assert.equal(await evaluate('document.activeElement.id'), 'sort-newest');
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate('document.activeElement.id'), 'sort-oldest');
  assert.deepEqual(await evaluate(checked(group)), []);
  await press('Enter', 'Enter', 13);
  await waitFor(`!${open(sortTrigger)} && document.activeElement === ${sortTrigger} && ${checked(group)}.length === 1`);
  await openWithKeyboard(sortTrigger);
  assert.equal(await evaluate(`document.getElementById('sort-oldest').getAttribute('aria-checked')`), 'true');
  await press('Escape', 'Escape', 27);
  await waitFor(`!${open(sortTrigger)}`);

  const model = `document.getElementById('run-settings-model')`;
  const activeLabel = 'document.activeElement.textContent.trim()';
  await openWithKeyboard(settingsTrigger);
  assert.deepEqual(await evaluate(`(() => {
    const menu = ${menu(settingsTrigger)};
    const [models, divider, completion] = menu.children;
    const heading = group => document.getElementById(group.getAttribute('aria-labelledby')).textContent.trim();
    const checkboxes = [...completion.querySelectorAll('[role=menuitemcheckbox]')];
    return [heading(models), models.contains(${model}), divider.getAttribute('role'), heading(completion),
      checkboxes.map(row => [row.textContent.trim(), row.getAttribute('aria-checked')])];
  })()`), ['Model', true, 'separator', 'On completion', [['Notify me', 'true'], ['Retry on failure', 'false']]]);
  assert.deepEqual(await evaluate(checked(model)), ['Balanced']);
  assert.equal(await evaluate(activeLabel), 'Fast');
  await press('Enter', 'Enter', 13);
  await waitFor(`${checked(model)}.join() === 'Fast'`);
  assert.ok(await evaluate(open(settingsTrigger)));
  await press('ArrowDown', 'ArrowDown', 40);
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(activeLabel), 'Thorough');
  await press(' ', 'Space', 32);
  await waitFor(`${checked(model)}.join() === 'Thorough'`);
  assert.ok(await evaluate(open(settingsTrigger)));
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(activeLabel), 'Notify me');
  await press('Escape', 'Escape', 27);
  await waitFor(`!${open(settingsTrigger)} && document.activeElement === ${settingsTrigger}`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuRadioGroup: root access, accessible naming, spacing, controlled selection, and both close policies');
});
