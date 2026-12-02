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
  const settingsMenu = menu(settingsTrigger);
  const checkboxStates = `[...${settingsMenu}.querySelectorAll('[role=menuitemcheckbox]')]
    .map(row => row.getAttribute('aria-checked'))`;
  const activeLabel = 'document.activeElement.textContent.trim()';
  await openWithKeyboard(settingsTrigger);
  assert.equal(await evaluate(`${settingsTrigger}.textContent.trim()`), 'Run settings');
  assert.deepEqual(await evaluate(`(() => {
    const [models, , completion] = ${settingsMenu}.children;
    const heading = group => {
      const title = group.firstElementChild;
      return [title.textContent.trim(), group.getAttribute('aria-labelledby') === title.id];
    };
    const rows = elements => [...elements].map(row => [row.getAttribute('role'), row.textContent.trim()]);
    return {
      menuRoles: [...${settingsMenu}.children].map(child => child.getAttribute('role')),
      titles: [heading(models), heading(completion)],
      hasNestedModelGroup: models.children.length === 2 && models.lastElementChild === ${model} &&
        ${model}.getAttribute('role') === 'group' && ${model}.getAttribute('aria-label') === 'Model',
      radios: rows(${model}.children),
      checkboxes: rows([...completion.children].slice(1)),
    };
  })()`), {
    menuRoles: ['group', 'separator', 'group'],
    titles: [['Model', true], ['On completion', true]],
    hasNestedModelGroup: true,
    radios: [['menuitemradio', 'Fast'], ['menuitemradio', 'Balanced'], ['menuitemradio', 'Thorough']],
    checkboxes: [['menuitemcheckbox', 'Notify me'], ['menuitemcheckbox', 'Retry on failure']],
  });
  assert.deepEqual(await evaluate(checked(model)), ['Balanced']);
  assert.deepEqual(await evaluate(checkboxStates), ['true', 'false']);
  assert.equal(await evaluate(activeLabel), 'Fast');
  await press('Enter', 'Enter', 13);
  await waitFor(`${open(settingsTrigger)} && ${checked(model)}.join() === 'Fast'`);
  assert.deepEqual(await evaluate(checkboxStates), ['true', 'false']);
  await press('ArrowDown', 'ArrowDown', 40);
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(activeLabel), 'Thorough');
  await press(' ', 'Space', 32);
  await waitFor(`${open(settingsTrigger)} && ${checked(model)}.join() === 'Thorough'`);
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(activeLabel), 'Notify me');
  assert.deepEqual(await evaluate(checkboxStates), ['true', 'false']);
  await press('Enter', 'Enter', 13);
  await waitFor(`${open(settingsTrigger)} && ${checkboxStates}.join() === 'false,false'`);
  await press('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(activeLabel), 'Retry on failure');
  await press(' ', 'Space', 32);
  await waitFor(`${open(settingsTrigger)} && ${checkboxStates}.join() === 'false,true'`);
  assert.deepEqual(await evaluate(checked(model)), ['Thorough']);
  await press('Escape', 'Escape', 27);
  await waitFor(`!${open(settingsTrigger)} && document.activeElement === ${settingsTrigger}`);
  await openWithKeyboard(settingsTrigger);
  assert.deepEqual(await evaluate(checked(model)), ['Thorough']);
  assert.deepEqual(await evaluate(checkboxStates), ['false', 'true']);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuRadioGroup: naming, spacing, controlled selection, close policies, and the selectable family example');
});
