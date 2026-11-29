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

  const sheetSection = `${root}.querySelector('#more-menu-bottom-sheet')`;
  const sheetTrigger = `${sheetSection}.querySelector('[data-testid=project-actions-trigger]')`;
  const sheet = controlledPanel(sheetTrigger);
  await waitFor(`${sheet}.hasAttribute('data-menu-sheet')`);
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
  assert.ok(await evaluate(`Math.abs(${sheet}.getBoundingClientRect().bottom - innerHeight) < 2`));
  await press('Enter', 13, '\r');
  await waitFor(`!${sheet}.matches(':popover-open') && document.activeElement === ${sheetTrigger} && ${sheetTrigger}.getAttribute('aria-expanded') === 'false' && ${sheetSection}.querySelector('output').textContent === 'Rename project'`);

  assert.deepEqual(exceptions, []);
  console.log('MoreMenu: trigger semantics, data examples, keyboard selection and controlled sheet passed');
});
