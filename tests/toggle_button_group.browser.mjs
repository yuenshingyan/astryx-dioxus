import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8156'});
  const button = key => `document.getElementById('toggle-${key}')`;
  const pressed = key => `${button(key)}.getAttribute('aria-pressed')`;
  await waitFor(`${button('grid')}?.getAttribute('aria-pressed') === 'true'`);
  await evaluate(`${button('list')}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${pressed('list')} === 'true' && ${pressed('grid')} === 'false'`);
  assert.equal(await evaluate(`document.activeElement === ${button('list')}`), true);
  await evaluate(`${button('list')}.click()`);
  await waitFor(`${pressed('list')} === 'false'`);
  await evaluate(`${button('italic')}.click()`);
  await waitFor(`${pressed('bold')} === 'true' && ${pressed('italic')} === 'true'`);
  await evaluate(`${button('bold')}.click()`);
  await waitFor(`${pressed('bold')} === 'false' && ${pressed('italic')} === 'true'`);
  assert.deepEqual(await evaluate(`[
    getComputedStyle(document.getElementById('toggle-view')).flexWrap,
    ${button('grid')}.dataset.size, ${button('table')}.dataset.size,
    getComputedStyle(document.getElementById('toggle-disabled-group')).flexDirection,
    [...document.querySelectorAll('#toggle-disabled-group button')].map(node => node.getAttribute('aria-disabled'))
  ]`), ['wrap', 'sm', 'md', 'column', ['true', 'true']]);
  const members = (example, label) =>
    `document.querySelectorAll('#toggle-button-group-${example} [aria-label="${label}"] button')`;
  const labels = buttons => `[...${buttons}].map(node => node.innerText.trim())`;
  const selection = buttons => `[...${buttons}].map(node => node.getAttribute('aria-pressed') === 'true')`;
  for (const [example, direction] of [['showcase', 'row'], ['vertical', 'column']]) {
    const views = members(example, 'View mode');
    const filters = members(example, 'Status filters');
    assert.deepEqual(await evaluate(labels(views)), ['List', 'Grid', 'Board']);
    assert.deepEqual(await evaluate(labels(filters)), ['Active', 'Pending', 'Closed']);
    assert.deepEqual(await evaluate(selection(views)), [false, true, false]);
    assert.deepEqual(await evaluate(selection(filters)), [true, false, false]);
    for (const buttons of [views, filters]) {
      assert.equal(await evaluate(`getComputedStyle(${buttons}[0].closest('[role="group"]')).flexDirection`), direction);
    }
  }
  // Exercise each named recipe, not just the separate generic sizing fixture.
  for (const example of ['showcase', 'vertical']) {
    const views = members(example, 'View mode');
    const filters = members(example, 'Status filters');
    await evaluate(`${views}[2].click()`);
    await waitFor(`${selection(views)}.join(',') === 'false,false,true'`);
    await evaluate(`${views}[2].click()`);
    await waitFor(`${selection(views)}.every(pressed => !pressed)`);
    await evaluate(`${views}[0].click()`);
    await waitFor(`${selection(views)}.join(',') === 'true,false,false'`);
    assert.deepEqual(await evaluate(selection(filters)), [true, false, false], 'view selection leaves filters unchanged');
    await evaluate(`${filters}[1].click()`);
    await waitFor(`${selection(filters)}.join(',') === 'true,true,false'`);
    await evaluate(`${filters}[2].click()`);
    await waitFor(`${selection(filters)}.join(',') === 'true,true,true'`);
    await evaluate(`${filters}[0].click()`);
    await waitFor(`${selection(filters)}.join(',') === 'false,true,true'`);
    assert.deepEqual(await evaluate(selection(views)), [true, false, false], 'filters leave view selection unchanged');
    if (example === 'showcase') {
      assert.deepEqual(await evaluate(selection(members('vertical', 'View mode'))), [false, true, false], 'recipes own independent view state');
      assert.deepEqual(await evaluate(selection(members('vertical', 'Status filters'))), [true, false, false], 'recipes own independent filter state');
    }
  }

  // Related ToggleButton family metadata points to this distinct icon toolbar.
  const familyMembers = label =>
    `document.querySelectorAll('#toggle-button-examples [role="group"][aria-label="${label}"] button')`;
  const familyViews = familyMembers('View mode');
  const familyFormats = familyMembers('Text formatting');
  assert.equal(await evaluate(`document.querySelector('#toggle-button-group-showcase h3').textContent`), 'Toggle Button Group');
  assert.equal(await evaluate(`document.querySelector('#toggle-button-group-vertical h3').textContent`), 'ToggleButtonGroup — Vertical');
  assert.equal(await evaluate(`[...document.querySelectorAll('#toggle-button-examples h3')].some(node => node.textContent === 'ToggleButton — Group')`), true);
  for (const [buttons, names, initial] of [
    [familyViews, ['List view', 'Grid view', 'Table view'], [true, false, false]],
    [familyFormats, ['Bold', 'Italic', 'Underline', 'Strikethrough'], [true, false, false, false]],
  ]) {
    assert.deepEqual(await evaluate(`[...${buttons}].map(node => node.getAttribute('aria-label'))`), names);
    assert.deepEqual(await evaluate(selection(buttons)), initial);
    assert.equal(await evaluate(`getComputedStyle(${buttons}[0].closest('[role="group"]')).flexDirection`), 'row');
    assert.equal(await evaluate(`[...${buttons}].every(node => node.querySelector('svg') && !node.querySelector('.astryx-toggle-button__label'))`), true, 'family controls are icon-only with artwork');
  }
  await evaluate(`${familyViews}[1].click()`);
  await waitFor(`${selection(familyViews)}.join(',') === 'false,true,false'`);
  await evaluate(`${familyViews}[1].click()`);
  await waitFor(`${selection(familyViews)}.every(pressed => !pressed)`);
  assert.deepEqual(await evaluate(selection(familyFormats)), [true, false, false, false]);
  await evaluate(`${familyFormats}[1].click()`);
  await waitFor(`${selection(familyFormats)}.join(',') === 'true,true,false,false'`);
  await evaluate(`${familyFormats}[0].click()`);
  await waitFor(`${selection(familyFormats)}.join(',') === 'false,true,false,false'`);
  assert.deepEqual(await evaluate(selection(familyViews)), [false, false, false], 'formatting does not choose a view');

  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'View mode'));
  assert.deepEqual(exceptions, []);
  console.log('ToggleButtonGroup: selection, focus, sizing, disabled inheritance, and named examples passed');
});
