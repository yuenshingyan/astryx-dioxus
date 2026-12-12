import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8205'});
  const trigger = `document.querySelector('#dropdown-menu-checkbox-item-examples [aria-haspopup="menu"]')`;
  const menu = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const isOpen = `${menu}.matches(':popover-open')`;
  const row = id => `document.getElementById('menu-checkbox-${id}')`;
  const [grid, labels, guides, snapping] = ['grid', 'labels', 'guides', 'snapping'].map(row);
  const rows = `Array.from(${menu}.querySelectorAll('[role="menuitemcheckbox"]'))`;
  const state = `${rows}.map(row => [row.getAttribute('aria-checked'), row.tabIndex, row.getAttribute('aria-disabled')])`;
  const focused = node => `document.activeElement === ${node}`;
  const checked = node => `${node}.getAttribute('aria-checked') === 'true'`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  const down = () => press('ArrowDown', 'ArrowDown', 40);
  const enter = () => press('Enter', 'Enter', 13);
  const space = () => press(' ', 'Space', 32);
  const center = node => evaluate(`(() => {
    const {left, top, width, height} = ${node}.getBoundingClientRect();
    const x = left + width / 2, y = top + height / 2;
    if (!${node}.contains(document.elementFromPoint(x, y))) throw new Error('Menu row is not hit-testable');
    return {x, y};
  })()`);
  const hover = async node => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await center(node)});
  const click = async node => {
    const point = await center(node);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', buttons: 1, clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  };

  await waitFor(`${trigger}?.style.anchorName && ${grid}?.dataset.mountedRoot === 'menu-checkbox-grid'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await down();
  await waitFor(`${isOpen} && ${focused(grid)}`);
  assert.deepEqual(await evaluate(state), [['true', -1, null], ['false', -1, null], ['false', -1, 'true'], ['false', -1, null]]);
  assert.deepEqual(await evaluate(`(() => {
    const row = ${grid};
    const group = row.closest('[role="group"]');
    const marker = row.querySelector(':scope > .astryx-checkbox-indicator');
    return [row.dataset.mountedRoot === row.id, document.getElementById(group.getAttribute('aria-labelledby')).textContent,
      row.querySelector('.astryx-item__label').textContent, row.querySelector('.astryx-item__description').textContent,
      !!row.querySelector('.astryx-item__start svg'), row.querySelector('.astryx-item__end').textContent,
      marker.getAttribute('aria-hidden'), !!row.querySelector('input,button,[role="checkbox"]')];
  })()`), [true, 'Canvas display', 'Show grid', 'Draw a grid behind the canvas', true, 'Canvas', 'true', false]);

  await down();
  await waitFor(focused(labels));
  await space();
  await waitFor(`${isOpen} && ${checked(labels)}`);
  assert.ok(await evaluate(checked(grid)));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Canvas display'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menuitemcheckbox' && node.name?.value === 'Show labels' &&
    node.properties?.some(property => property.name === 'checked' && property.value?.value === 'true')));

  await down();
  await waitFor(focused(guides));
  await enter();
  await space();
  assert.ok(await evaluate(`${isOpen} && !(${checked(guides)})`));
  await press('ArrowUp', 'ArrowUp', 38);
  await waitFor(focused(labels));
  await press('g', 'KeyG', 71);
  await waitFor(focused(guides));

  await hover(grid);
  await waitFor(focused(grid));
  await hover(guides);
  assert.ok(await evaluate(focused(grid)));
  await click(guides);
  assert.ok(await evaluate(`${isOpen} && ${focused(grid)} && !(${checked(guides)})`));
  await click(grid);
  await waitFor(`${isOpen} && !(${checked(grid)}) && ${checked(labels)}`);

  await press('End', 'End', 35);
  await waitFor(focused(snapping));
  await enter();
  await waitFor(`!${isOpen} && ${focused(trigger)} && ${checked(snapping)}`);
  await down();
  await waitFor(`${isOpen} && !(${checked(grid)}) && ${checked(labels)} && ${checked(snapping)}`);
  await hover(snapping);
  await waitFor(focused(snapping));
  await click(snapping);
  await waitFor(`!${isOpen} && ${focused(trigger)} && !(${checked(snapping)})`);
  // The pinned DropdownMenuGroupWithSelectable family uses titled checkbox rows,
  // alongside a separate radio group; the indicators must not add controls.
  const familyTrigger = `document.querySelector('#dropdown-menu-group-with-selectable [aria-haspopup="menu"]')`;
  const familyMenu = `document.getElementById(${familyTrigger}.getAttribute('aria-controls'))`;
  await evaluate(`${familyTrigger}.scrollIntoView({block:'center'}); ${familyTrigger}.focus()`);
  await down();
  await waitFor(`${familyMenu}.matches(':popover-open')`);
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...${familyMenu}.querySelectorAll('[role="menuitemcheckbox"]')];
    return rows.map(row => {
      const group = row.closest('[role="group"]');
      const marker = row.querySelector(':scope > .astryx-checkbox-indicator');
      return [row.querySelector('.astryx-item__label').textContent,
        row.getAttribute('aria-checked'),
        document.getElementById(group.getAttribute('aria-labelledby')).textContent,
        marker?.getAttribute('aria-hidden'), marker?.hasAttribute('role'),
        !!row.querySelector('input,button,[role="checkbox"],[tabindex]')];
    });
  })()`), [
    ['Notify me', 'true', 'On completion', 'true', false, false],
    ['Retry on failure', 'false', 'On completion', 'true', false, false],
  ]);
  const {nodes: familyNodes} = await send('Accessibility.getFullAXTree');
  const exposed = familyNodes.filter(node => !node.ignored);
  assert.ok(exposed.some(node => node.role?.value === 'group' && node.name?.value === 'On completion'));
  for (const [name, checked] of [['Notify me', 'true'], ['Retry on failure', 'false']]) {
    const matches = exposed.filter(node => node.role?.value === 'menuitemcheckbox' && node.name?.value === name);
    assert.equal(matches.length, 1, `one accessible checkbox row for ${name}`);
    assert.ok(matches[0].properties?.some(property => property.name === 'checked' && property.value?.value === checked));
    const descendants = new Set(matches[0].childIds ?? []);
    for (const id of descendants) {
      const child = familyNodes.find(node => node.nodeId === id);
      for (const childId of child?.childIds ?? []) descendants.add(childId);
    }
    assert.ok(!exposed.some(node => descendants.has(node.nodeId) && ['checkbox', 'menuitemcheckbox', 'button'].includes(node.role?.value)),
      `${name} has no nested accessible control`);
  }
  await press('Escape', 'Escape', 27);
  await waitFor(`!${familyMenu}.matches(':popover-open')`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuCheckboxItem: grouped semantics, controlled toggles, disabled navigation and hover, and close policies passed');
});
