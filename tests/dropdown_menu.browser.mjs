import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8293'});
  const trigger = `document.querySelector('#dropdown-menu-examples [aria-haspopup="menu"]')`;
  const menu = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const divider = `document.getElementById('dropdown-menu-actions-divider')`;
  const output = `document.querySelector('#dropdown-menu-examples output')`;
  const focused = `document.activeElement.textContent.trim()`;
  const after = `document.getElementById('dropdown-menu-after')`;
  const press = async (key, code, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode, modifiers});
  };
  const center = node => evaluate(`(() => {
    const {left, top, width, height} = (${node}).getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const preview = `document.querySelector('#dropdown-menu-showcase [role="menu"]')`;
  await waitFor(`${preview}?.matches(':popover-open')`);
  assert.ok(await evaluate(`!${preview}.contains(document.activeElement)`));
  const previewTrigger = `document.getElementById(${preview}.getAttribute('aria-labelledby'))`;
  await evaluate(`${previewTrigger}.focus()`);
  await press('Escape', 'Escape', 27);
  await waitFor(`!${preview}.matches(':popover-open')`);
  await evaluate(`${previewTrigger}.scrollIntoView({block:'center'}); ${previewTrigger}.click()`);
  await waitFor(`${preview}.matches(':popover-open') && ${focused} === 'Edit'`);
  const previewPoint = await center(previewTrigger);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...previewPoint, button: 'left', buttons: 1, clickCount: 1});
  await waitFor(`!${preview}.matches(':popover-open')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...previewPoint, button: 'left', clickCount: 1});
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.ok(await evaluate(`!${preview}.matches(':popover-open')`));
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${menu}.matches(':popover-open') && ${focused} === 'Edit'`);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'true');
  assert.ok(await evaluate(`Math.abs(${menu}.getBoundingClientRect().top - ${trigger}.getBoundingClientRect().bottom - 4) < 1`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'Actions'));
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${focused} === 'Duplicate'`);
  assert.equal(await evaluate(`document.activeElement.getAttribute('aria-disabled')`), 'true');
  await press('Enter', 'Enter', 13);
  assert.ok(await evaluate(`${menu}.matches(':popover-open') && ${output}.textContent === 'No action selected'`));
  await waitFor(`${divider}?.dataset.mounted === 'true'`);
  assert.deepEqual(await evaluate(`(() => {
    const node = ${divider};
    const css = getComputedStyle(node);
    return [node.parentElement === ${menu}, node.getAttribute('role'),
      node.getAttribute('aria-orientation'), node.hasAttribute('tabindex'),
      ['astryx-divider', 'astryx-dropdown-menu-divider', 'actions-divider'].every(name => node.classList.contains(name)),
      css.marginBlockStart, css.marginBlockEnd];
  })()`), [true, 'separator', 'horizontal', false, true, '8px', '8px']);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${focused} === 'Delete'`);
  await press('ArrowUp', 'ArrowUp', 38);
  await waitFor(`${focused} === 'Duplicate'`);
  const point = await evaluate(`(() => {
    const {left, top, width, height} = ${divider}.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  assert.ok(await evaluate(`${divider}.contains(document.elementFromPoint(${point.x}, ${point.y}))`));
  assert.equal(await evaluate(`${output}.dataset.dividerClicks`), '0');
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', buttons: 1, clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  await waitFor(`${output}.dataset.dividerClicks === '1'`);
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(`${output}.dataset.dividerClicks`), '1');
  assert.ok(await evaluate(`${menu}.matches(':popover-open') && ${output}.textContent === 'No action selected' && document.activeElement !== ${divider}`));
  await evaluate(`${divider}.previousElementSibling.focus()`);
  await press('End', 'End', 35);
  await waitFor(`${focused} === 'Delete'`);
  await press('e', 'KeyE', 69);
  await waitFor(`${focused} === 'Edit'`);
  await press('Enter', 'Enter', 13);
  const closed = `!${menu}.matches(':popover-open')`;
  await waitFor(`${closed} && document.activeElement === ${trigger} && ${output}.textContent === 'Edit'`);
  await press('ArrowUp', 'ArrowUp', 38);
  await waitFor(`${focused} === 'Delete'`);
  await press('Escape', 'Escape', 27);
  await waitFor(`${closed} && document.activeElement === ${trigger}`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${focused} === 'Edit'`);
  await press('Tab', 'Tab', 9);
  await waitFor(`${closed} && document.activeElement === ${after}`);
  const retainedTrigger = `document.querySelector('#dropdown-menu-keep-open [aria-haspopup=menu]')`;
  const retained = `document.getElementById(${retainedTrigger}.getAttribute('aria-controls'))`;
  await evaluate(`${retainedTrigger}.focus()`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${retained}.matches(':popover-open') && ${focused} === 'Pin preview'`);
  await press('Enter', 'Enter', 13);
  await waitFor(`${retained}.matches(':popover-open') && ${focused} === 'Unpin preview'`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${focused} === 'Done'`);
  await press('Enter', 'Enter', 13);
  await waitFor(`!${retained}.matches(':popover-open') && document.activeElement === ${retainedTrigger}`);
  // A mouse opens before the click, then drags to and activates a row.
  await evaluate(`${trigger}.scrollIntoView({block:'center'})`);
  const start = await center(trigger);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...start, button: 'left', buttons: 1, clickCount: 1});
  await waitFor(`${menu}.matches(':popover-open')`);
  const deletion = `${menu}.querySelector('[role=menuitem]:last-child')`;
  const end = await center(deletion);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...end, buttons: 1});
  await waitFor(`${deletion}.hasAttribute('data-menu-held')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...end, button: 'left', clickCount: 1});
  await waitFor(`${closed} && ${output}.textContent === 'Delete'`);

  const dialogTrigger = `document.querySelector('#dropdown-menu-regions button[aria-haspopup=dialog]')`;
  const dialog = `document.getElementById(${dialogTrigger}.getAttribute('aria-controls'))`;
  const field = `${dialog}.querySelector('input')`;
  const done = `${dialog}.querySelector('[data-menu-region=footer] button')`;
  const list = `${dialog}.querySelector('[role=menu]')`;
  await evaluate(`${dialogTrigger}.scrollIntoView({block:'center'}); ${dialogTrigger}.focus()`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${dialog}.matches(':popover-open') && ${focused} === 'Edit'`);
  assert.ok(await evaluate(`${dialog}.getAttribute('role') === 'dialog' && ${dialog}.getAttribute('aria-modal') === 'true' && ${list}.getAttribute('aria-labelledby') === ${dialogTrigger}.id`));
  assert.ok(await evaluate(`${dialog}.contains(${field}) && ${dialog}.contains(${done}) &&
    !${list}.contains(${field}) && !${list}.contains(${done})`),
  'header and footer controls belong to the dialog, not the menu rows');
  await press('Tab', 'Tab', 9);
  await waitFor(`document.activeElement === ${done}`);
  await press('Tab', 'Tab', 9);
  await waitFor(`document.activeElement === ${field}`);
  await press('Tab', 'Tab', 9, 8);
  await waitFor(`document.activeElement === ${done}`);
  await press('Tab', 'Tab', 9, 8);
  await waitFor(`document.activeElement === ${list}`);
  await press('Escape', 'Escape', 27);
  await waitFor(`!${dialog}.matches(':popover-open') && document.activeElement === ${dialogTrigger}`);
  for (const control of [field, done]) {
    await press('ArrowDown', 'ArrowDown', 40);
    await waitFor(`${dialog}.matches(':popover-open') && ${focused} === 'Edit'`);
    await evaluate(`${control}.focus()`);
    await press('Escape', 'Escape', 27);
    await waitFor(`!${dialog}.matches(':popover-open') && document.activeElement === ${dialogTrigger}`);
  }
  const branchTrigger = `document.querySelector('#dropdown-sub-menu-examples button[aria-haspopup=menu]')`;
  const branch = `document.querySelector('#dropdown-sub-menu-examples [data-dropdown-sub-menu-trigger]')`;
  const flyout = `document.getElementById(${branch}.getAttribute('aria-controls'))`;
  await evaluate(`${branchTrigger}.scrollIntoView({block:'center'}); ${branchTrigger}.focus()`);
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${focused} === 'Rename'`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await center(branch)});
  await waitFor(`${flyout}.matches(':popover-open')`);
  assert.deepEqual(await evaluate(`[
    document.querySelector('#dropdown-sub-menu-examples h2').textContent,
    ${branch}.getAttribute('aria-expanded'),
    [...${flyout}.querySelectorAll('[role=menuitem]:not([data-dropdown-back])')].map(row => row.textContent.trim())
  ]`), ['DropdownMenu — Submenu', 'true', ['Projects', 'Archive', 'Trash']],
  'hover opens the named Submenu recipe with its move destinations');
  await press('Escape', 'Escape', 27);
  await waitFor(`!${flyout}.matches(':popover-open') && document.activeElement === ${branch}`);
  assert.equal(await evaluate(`${branchTrigger}.getAttribute('aria-expanded')`), 'true',
    'Escape returns from the child without closing the parent');
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(`${flyout}.matches(':popover-open') && ${focused} === 'Projects'`);
  await press('ArrowLeft', 'ArrowLeft', 37);
  await waitFor(`!${flyout}.matches(':popover-open') && document.activeElement === ${branch}`);
  assert.equal(await evaluate(`${branchTrigger}.getAttribute('aria-expanded')`), 'true',
    'Left returns from the child without closing the parent');
  await press('Escape', 'Escape', 27);
  await waitFor(`document.activeElement === ${branchTrigger}`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenu: placement, naming, controlled open, drag selection, modal Tab cycle and submenu navigation passed');
});
