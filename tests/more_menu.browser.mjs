import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8281'});
  const root = "document.getElementById('more-menu-examples')";
  const showcase = `${root}?.querySelector('#more-menu-showcase')`;
  const trigger = `${showcase}?.querySelector('[aria-haspopup=menu][aria-label="More options"]')`;
  const disabled = `${showcase}.querySelector('[aria-haspopup=menu][aria-label="Unavailable options"]')`;
  const controlledPanel = control => `document.getElementById((${control}).getAttribute('aria-controls'))`;
  const panel = controlledPanel(trigger);
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.ok(await evaluate(`${trigger}.querySelectorAll('svg circle').length === 3`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'More options'));
  const press = async (key, code, text) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code:key, windowsVirtualKeyCode:code, text});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code:key, windowsVirtualKeyCode:code});
  };
  await evaluate(`${disabled}.focus(); ${disabled}.click()`);
  for (const [key, code, text] of [['Enter', 13, '\r'], ['ArrowDown', 40], ['ArrowUp', 38]]) {
    await press(key, code, text);
    assert.equal(await evaluate(`${disabled}.getAttribute('aria-expanded')`), 'false');
  }
  await evaluate(`${trigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${panel}.matches(':popover-open') && document.activeElement.textContent.trim() === 'Edit'`);
  await press('ArrowDown', 40);
  await waitFor("document.activeElement.textContent.trim() === 'Duplicate'");
  await press('Enter', 13, '\r');
  await waitFor(`!${panel}.matches(':popover-open') && document.activeElement === ${trigger} && ${showcase}.querySelector('output').textContent === 'Duplicate'`);

  const defaultMenu = controlledPanel(`${root}.querySelector('#more-menu-default button')`);
  assert.deepEqual(await evaluate(`[...${defaultMenu}.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim())`), ['Edit', 'Duplicate', 'Delete']);
  assert.equal(await evaluate(`${defaultMenu}.querySelectorAll('[role=menuitem] svg').length`), 0);

  const dividerMenu = controlledPanel(`${root}.querySelector('#more-menu-with-dividers button')`);
  assert.deepEqual(await evaluate(`[...${dividerMenu}.querySelectorAll('[role=menuitem], [role=separator]')].map(row => row.getAttribute('role'))`), ['menuitem', 'menuitem', 'separator', 'menuitem']);
  assert.equal(await evaluate(`${dividerMenu}.querySelector('[role=menuitem][data-variant=destructive]').textContent.trim()`), 'Delete');

  const sectionMenu = controlledPanel(`${root}.querySelector('#more-menu-with-sections button')`);
  assert.deepEqual(await evaluate(`[...${sectionMenu}.querySelectorAll('[role=group]')].map(group => document.getElementById(group.getAttribute('aria-labelledby')).textContent)`), ['Actions', 'Danger zone']);

  // Exercise the named recipes while open; hidden DOM alone does not prove
  // their keyboard behavior. These are not pinned appearance comparisons.
  for (const [id, heading, variant] of [
    ['more-menu-default', 'MoreMenu — Default', 'ghost'],
    ['more-menu-showcase', 'MoreMenu', 'ghost'],
    ['more-menu-with-dividers', 'MoreMenu — With Dividers', 'secondary'],
    ['more-menu-with-sections', 'MoreMenu — With Sections', 'secondary'],
  ]) {
    const section = `${root}.querySelector('#${id}')`;
    const recipeTrigger = `${section}.querySelector('button[aria-haspopup=menu]:not(:disabled)')`;
    const recipePanel = controlledPanel(recipeTrigger);
    assert.equal(await evaluate(`${section}.querySelector('h2,h3').textContent`), heading);
    assert.equal(await evaluate(`${recipeTrigger}.getAttribute('data-variant')`), variant);
    await evaluate(`${recipeTrigger}.scrollIntoView({block:'center'}); ${recipeTrigger}.focus()`);
    await press('Enter', 13, '\r');
    await waitFor(`${recipePanel}.matches(':popover-open') && ${recipeTrigger}.getAttribute('aria-expanded') === 'true' && document.activeElement.textContent.trim() === 'Edit'`);
    assert.deepEqual(await evaluate(`[...${recipePanel}.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim())`),
      ['Edit', 'Duplicate', 'Delete'], `${id}: ordered overflow actions`);
    if (id === 'more-menu-default' || id === 'more-menu-showcase') {
      assert.equal(await evaluate(`${recipePanel}.querySelectorAll('[role=menuitem] svg, [role=separator], [role=group]').length`), 0,
        `${id}: text-only ungrouped actions`);
    }
    if (id === 'more-menu-with-sections') {
      assert.deepEqual(await evaluate(`[...${recipePanel}.querySelectorAll('[role=group]')].map(group => ({
        title: document.getElementById(group.getAttribute('aria-labelledby')).textContent,
        actions: [...group.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim()),
      }))`), [
        {title: 'Actions', actions: ['Edit', 'Duplicate']},
        {title: 'Danger zone', actions: ['Delete']},
      ], 'titled groups contain their own safe/destructive actions');
    }
    await press('ArrowDown', 40);
    await waitFor("document.activeElement.textContent.trim() === 'Duplicate'");
    await press('ArrowDown', 40);
    await waitFor("document.activeElement.textContent.trim() === 'Delete'");
    assert.equal(await evaluate(`${recipePanel}.contains(document.activeElement)`), true,
      `${id}: keyboard skips separators and section headings`);
    await press('Escape', 27);
    await waitFor(`!${recipePanel}.matches(':popover-open') && ${recipeTrigger}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${recipeTrigger}`);
  }

  const sheetSection = `${root}.querySelector('#more-menu-bottom-sheet')`;
  const sheetTrigger = `${sheetSection}.querySelector('[data-testid=project-actions-trigger]')`;
  const sheet = controlledPanel(sheetTrigger);
  await waitFor(`${sheet}.hasAttribute('data-menu-sheet')`);
  assert.equal(await evaluate(`${sheetSection}.querySelector('h3').textContent`), 'MoreMenu — Bottom Sheet');
  await evaluate(`${sheetTrigger}.scrollIntoView({block:'center'})`);
  assert.equal(await evaluate(`(() => {
    const box = ${sheetTrigger}.getBoundingClientRect();
    return box.width > 0 && box.height > 0 && box.top >= 0 && box.bottom <= innerHeight && getComputedStyle(${sheetTrigger}).visibility === 'visible';
  })()`), true, 'Bottom Sheet has a visible overflow trigger before opening');
  assert.equal(await evaluate(`${sheetTrigger}.getAttribute('aria-haspopup')`), 'dialog');
  assert.equal(await evaluate(`${sheetTrigger}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${sheet}.getAttribute('aria-labelledby') === ${sheetTrigger}.id`), true);
  assert.equal(await evaluate(`${sheetSection}.querySelectorAll('[data-testid=project-actions-trigger]').length`), 1);
  await evaluate(`${sheetTrigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${sheet}.matches(':popover-open') && ${sheetTrigger}.getAttribute('aria-expanded') === 'true' && document.activeElement.textContent.includes('Rename project')`);
  assert.equal(await evaluate(`${sheet}.getAttribute('role')`), 'dialog');
  assert.equal(await evaluate(`${sheet}.getAttribute('aria-modal')`), 'true');
  assert.equal(await evaluate(`${sheet}.querySelectorAll('[role=menuitem]').length`), 4);
  const sheetActions = await evaluate(`[...${sheet}.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim())`);
  for (const [index, label] of ['Rename project', 'Duplicate project', 'Share project', 'Delete project'].entries()) {
    assert.ok(sheetActions[index].startsWith(label), `short sheet action ${index}: ${label}`);
  }
  assert.ok(await evaluate(`Math.abs(${sheet}.getBoundingClientRect().bottom - innerHeight) < 2`));
  await press('Enter', 13, '\r');
  await waitFor(`!${sheet}.matches(':popover-open') && document.activeElement === ${sheetTrigger} && ${sheetTrigger}.getAttribute('aria-expanded') === 'false' && ${sheetSection}.querySelector('output').textContent === 'Rename project'`);

  // A callback is a request, not permission to mutate caller-owned state.
  const requests = `${root}.querySelector('#more-menu-controlled-requests')`;
  const ownedTrigger = `${requests}.querySelector('[data-testid=controlled-request-trigger]')`;
  const ownedPanel = controlledPanel(ownedTrigger);
  const requestOutput = `${requests}.querySelector('[data-testid=menu-request]')`;
  const parentButton = label => `[...${requests}.querySelectorAll('button')].find(button => button.textContent.trim() === ${JSON.stringify(label)})`;
  await evaluate(`${parentButton('Save project')}.click()`);
  await waitFor(`${requests}.querySelector('[data-testid=primary-action]').textContent === 'Saved'`);
  assert.equal(await evaluate(`${ownedPanel}.textContent.includes('Save project')`), false,
    'primary Save action stays outside the secondary menu');
  await evaluate(`${ownedTrigger}.scrollIntoView({block:'center'}); ${ownedTrigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${requestOutput}.textContent === 'Open requested'`);
  assert.equal(await evaluate(`${ownedPanel}.matches(':popover-open')`), false,
    'refused controlled open does not change visibility');
  assert.equal(await evaluate(`${ownedTrigger}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${parentButton('Open from parent')}.click()`);
  await waitFor(`${ownedPanel}.matches(':popover-open') && ${ownedTrigger}.getAttribute('aria-expanded') === 'true'`);
  await evaluate(`${ownedPanel}.querySelector('[role=menuitem]').focus()`);
  await press('Escape', 27);
  await waitFor(`${requestOutput}.textContent === 'Close requested'`);
  assert.equal(await evaluate(`${ownedPanel}.matches(':popover-open')`), true,
    'refused controlled close leaves the menu open');
  assert.equal(await evaluate(`${ownedTrigger}.getAttribute('aria-expanded')`), 'true');
  await evaluate(`${parentButton('Close from parent')}.click()`);
  await waitFor(`!${ownedPanel}.matches(':popover-open') && ${ownedTrigger}.getAttribute('aria-expanded') === 'false'`);

  assert.deepEqual(exceptions, []);
  console.log('MoreMenu: trigger semantics, data examples, keyboard selection and controlled sheet passed');
});
