import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8144'});
  const trigger = id => `document.querySelector('#${id} [aria-haspopup="menu"]')`;
  const compound = trigger('dropdown-menu-group-showcase');
  const data = trigger('dropdown-menu-sections');
  const selectable = trigger('dropdown-menu-group-with-selectable');
  const menu = control => `document.getElementById(${control}.getAttribute('aria-controls'))`;
  const isOpen = control => `${menu(control)}.matches(':popover-open')`;
  const history = `document.getElementById('menu-group-history')`;
  const focused = `document.activeElement.textContent.trim()`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  const down = () => press('ArrowDown', 'ArrowDown', 40);
  const close = async control => {
    await press('Escape', 'Escape', 27);
    await waitFor(`!${isOpen(control)} && document.activeElement === ${control}`);
  };
  const open = async (control, label) => {
    await waitFor(`${control}?.style.anchorName`);
    await evaluate(`${control}.scrollIntoView({block:'center'}); ${control}.focus()`);
    await down();
    await waitFor(`${isOpen(control)} && ${focused} === ${JSON.stringify(label)}`);
  };
  const headings = control => `Array.from(${menu(control)}.querySelectorAll(':scope > [role=group]'), group => group.firstElementChild)`;
  const layout = control => evaluate(`${headings(control)}.map(heading => {
    const css = getComputedStyle(heading);
    return [heading.className, css.paddingBlockStart, css.paddingInlineStart, css.fontFamily,
      css.fontSize, css.lineHeight, css.color, css.userSelect];
  })`);

  await waitFor(`${history}?.dataset.mountedRoot === 'menu-group-history'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await open(compound, 'Restore this version');
  assert.deepEqual(await evaluate(`(() => {
    const root = ${history};
    const titles = ${headings(compound)};
    return [root.parentElement === ${menu(compound)}, root.dataset.menuGroup,
      titles.map(title => [title.textContent.trim(), title.parentElement.getAttribute('aria-labelledby') === title.id,
        title.getAttribute('role'), title.tabIndex, title.getClientRects().length > 0])];
  })()`), [true, 'history', [['Version history', true, null, -1, true], ['Add to message', true, null, -1, true]]]);
  assert.deepEqual(await evaluate(`${headings(compound)}.map(title => [
    title.hasAttribute('tabindex'), title.querySelectorAll(
      'a,button,input,select,textarea,[tabindex],[contenteditable="true"],[role^="menuitem"]'
    ).length,
  ])`), [[false, 0], [false, 0]], 'titles are noninteractive content, not controls or menu rows');
  assert.equal(await evaluate(`${history}.getAttribute('role')`), 'group',
    'the mounted element and host attributes refer to the group root');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Version history', 'Add to message']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === name), name);
  }
  assert.deepEqual(await evaluate(`Array.from(${menu(compound)}.children, child => ({
    role: child.getAttribute('role'),
    rows: Array.from(child.querySelectorAll('[role^="menuitem"]'), row => row.textContent.trim()),
  }))`), [
    {role: 'group', rows: ['Restore this version', 'Compare with current']},
    {role: 'separator', rows: []},
    {role: 'group', rows: ['As a link', 'As a snippet']},
  ], 'Version preserves both named compound groups, divider, and all four pinned rows');
  const compoundLayout = await layout(compound);
  assert.deepEqual(compoundLayout[0].slice(0, 3), ['astryx-dropdown-menu-section-heading', '4px', '8px']);
  await press('v', 'KeyV', 86); // Only the heading matches.
  assert.equal(await evaluate(focused), 'Restore this version');
  await down();
  assert.equal(await evaluate(focused), 'Compare with current');
  await down();
  assert.equal(await evaluate(focused), 'As a link');
  await press('ArrowUp', 'ArrowUp', 38);
  assert.equal(await evaluate(focused), 'Compare with current');
  await press('End', 'End', 35);
  assert.equal(await evaluate(focused), 'As a snippet');
  await down();
  assert.equal(await evaluate(focused), 'Restore this version', 'wrap skips both headings and divider');
  await press('Home', 'Home', 36);
  assert.equal(await evaluate(focused), 'Restore this version');
  await press('a', 'KeyA', 65); // Matches a heading and a row; only the row is eligible.
  assert.equal(await evaluate(focused), 'As a link');
  await press('Enter', 'Enter', 13);
  await waitFor(`!${isOpen(compound)} && document.activeElement === ${compound} &&
    document.body.innerText.includes('Demo: a link would be added to your message here')`);

  // Compare under the same palette; the two examples have different theme scopes.
  await evaluate(`document.getElementById('dropdown-menu-sections').dataset.astryxTheme =
    document.getElementById('dropdown-menu-group-examples').dataset.astryxTheme`);
  await open(data, 'New document');
  assert.deepEqual(await evaluate(`${headings(data)}.map(heading => heading.textContent.trim())`), ['Create', 'Manage']);
  assert.deepEqual(await layout(data), compoundLayout);
  assert.deepEqual(await evaluate(`${headings(data)}.map(heading => [
    heading.parentElement.getAttribute('role'),
    heading.parentElement.getAttribute('aria-labelledby') === heading.id,
    heading.tabIndex,
    heading.getAttribute('role'),
  ])`), [['group', true, -1, null], ['group', true, -1, null]],
  'data sections use the same non-row heading and group labelling as compound groups');
  await press('c', 'KeyC', 67);
  assert.equal(await evaluate(focused), 'New document');
  await down();
  await down();
  await down();
  assert.equal(await evaluate(focused), 'Share');
  await press('m', 'KeyM', 77);
  assert.equal(await evaluate(focused), 'Move');
  await close(data);

  await open(selectable, 'Fast');
  assert.deepEqual(await evaluate(`${headings(selectable)}.map(heading => heading.textContent.trim())`), ['Model', 'On completion']);
  await press('o', 'KeyO', 79);
  assert.equal(await evaluate(focused), 'Fast');
  await down();
  await down();
  await down();
  assert.equal(await evaluate(focused), 'Notify me');
  assert.equal(await evaluate(`document.activeElement.getAttribute('role')`), 'menuitemcheckbox');
  await close(selectable);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuGroup: accessible names, root forwarding, shared heading treatment, and keyboard navigation passed');
});
