import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1200, height: 900, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8277'});
  // Keep native focus and autofocus assertions on this suite's foreground target.
  await send('Page.bringToFront');
  const root = "document.querySelector('#power-search-closure')";
  const control = `${root}.querySelector('[data-testid="closure-control"]')`;
  const log = `${root}.querySelector('[data-testid="closure-changes"]')`;
  const button = (scope, text) => `Array.from(${scope}.querySelectorAll('button')).find(node => node.textContent.trim() === ${JSON.stringify(text)})`;
  const toggle = name => evaluate(`Array.from(${root}.querySelectorAll('label')).find(node => node.textContent.trim() === ${JSON.stringify(name)}).querySelector('input').click()`);
  const presentation = value => evaluate(`(() => { const select = ${root}.querySelector('select'); select.value = ${JSON.stringify(value)}; select.dispatchEvent(new Event('change', {bubbles:true})); })()`);
  const events = () => evaluate(`Array.from(${log}.children, node => node.textContent)`);
  await waitFor(root);
  await waitFor(control);
  assert.equal(await evaluate(`${control}.getAttribute('role')`), 'combobox');
  assert.equal(await evaluate(`${control}.readOnly || ${control}.disabled`), false);
  assert.equal(await evaluate(`${root}.querySelector('.astryx-field').dataset.labelHidden`), 'true');
  assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-token__remove').length`), 1);
  assert.ok(await evaluate(`!!${button(root, 'Clear all')}`));
  await toggle('Has clear');
  await waitFor(`!${button(root, 'Clear all')}`);
  await toggle('Has clear');
  await toggle('Hidden label');
  await waitFor(`!${root}.querySelector('.astryx-field').hasAttribute('data-label-hidden')`);

  // Controlled add/edit/remove: each callback publishes the whole next list and affected index.
  await evaluate(`${control}.focus()`);
  await waitFor(`document.hasFocus() && document.activeElement === ${control}`);
  const title = `Array.from(${root}.querySelectorAll('[role="option"]')).find(node => node.textContent === 'Title')`;
  await waitFor(`${control}.getAttribute('aria-expanded') === 'true' && ${title}`);
  await evaluate(`${title}.click()`);
  const editor = `${root}.querySelector('.astryx-popover[aria-label="Filter editor"]:popover-open')`;
  const value = `${editor}?.querySelector('input[aria-label="Value"]')`;
  const applyValue = async text => {
    await waitFor(value);
    assert.ok(await evaluate(`${root}.contains(document.getElementById(${editor}.dataset.popoverAnchor))`));
    await evaluate(`(() => {
      const input = ${value};
      input.value = ${JSON.stringify(text)};
      input.dispatchEvent(new Event('input', {bubbles:true}));
    })()`);
    await waitFor(`${button(editor, 'Apply')}?.disabled === false`);
    await evaluate(`${button(editor, 'Apply')}.click()`);
  };
  await applyValue('added');
  await waitFor(`${log}.children.length === 1`);
  assert.deepEqual(await events(), ['add:2:3']);
  const added = `Array.from(${root}.querySelectorAll('.astryx-token__action')).find(node => node.textContent.includes('added'))`;
  await waitFor(added);
  await evaluate(`${added}.click()`);
  await applyValue('edited');
  await waitFor(`${log}.children.length === 2`);
  assert.deepEqual(await events(), ['add:2:3', 'edit:2:3']);
  const editedToken = `Array.from(${root}.querySelectorAll('.astryx-token')).find(node => node.textContent.includes('edited'))`;
  await waitFor(editedToken);
  await evaluate(`${editedToken}.querySelector('.astryx-token__remove').click()`);
  await waitFor(`${log}.children.length === 3`);
  assert.deepEqual(await events(), ['add:2:3', 'edit:2:3', 'remove:2:2']);

  await toggle('Read only');
  await waitFor(`${control}.readOnly && !${root}.querySelector('.astryx-token__remove')`);
  assert.equal(await evaluate(`!!${button(root, 'Clear all')}`), false);
  await evaluate(`${control}.focus(); ${control}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true}))`);
  assert.equal(await evaluate(`${control}.getAttribute('aria-expanded')`), 'false');
  assert.deepEqual(await events(), ['add:2:3', 'edit:2:3', 'remove:2:2']);
  await presentation('bottom-sheet');
  await waitFor(`${control}.getAttribute('aria-haspopup') === 'dialog'`);
  await evaluate(`${control}.click()`);
  const manager = "document.querySelector('dialog.astryx-bottom-sheet[aria-label=\"Filters\"][open]')";
  await waitFor(manager);
  assert.equal(await evaluate(`${button(manager, 'Add filter')}.disabled`), true);
  assert.equal(await evaluate(`${manager}.querySelectorAll('ul button').length`), 0);
  assert.equal(await evaluate(`!!${button(manager, 'Clear all')}`), false);
  await evaluate(`${button(manager, 'Done')}.click()`);
  await waitFor(`!${manager}`);
  assert.deepEqual(await events(), ['add:2:3', 'edit:2:3', 'remove:2:2']);
  await presentation('adaptive');
  await waitFor(`${control}.getAttribute('role') === 'combobox'`);
  await toggle('Read only');
  await toggle('Disabled');
  await waitFor(`${control}.disabled && ${control}.readOnly`);
  assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-token__remove').length`), 0);
  await toggle('Disabled');
  await evaluate(`${button(root, 'Clear all')}.click()`);
  await waitFor(`${log}.children.length === 4`);
  assert.deepEqual(await events(), ['add:2:3', 'edit:2:3', 'remove:2:2', 'remove:1:1']);
  assert.match(await evaluate(`${root}.querySelector('.astryx-token').textContent`), /locked/);
  assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-token').length`), 1);
  assert.equal(await evaluate(`!!${button(root, 'Clear all')}`), false);

  // Fixed sheet on desktop, fixed popover on touch, adaptive width AND pointer,
  // plus the short-landscape compact policy (height < 500px).
  await presentation('bottom-sheet');
  await waitFor(`${control}.getAttribute('aria-haspopup') === 'dialog'`);
  await presentation('adaptive');
  await waitFor(`${control}.getAttribute('role') === 'combobox'`);
  await send('Emulation.setDeviceMetricsOverride', {width: 390, height: 800, deviceScaleFactor: 1, mobile: true});
  assert.equal(await evaluate(`${control}.getAttribute('role')`), 'combobox');
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`${control}.getAttribute('aria-haspopup') === 'dialog'`);
  await presentation('popover');
  await waitFor(`${control}.getAttribute('role') === 'combobox'`);
  await presentation('adaptive');
  await waitFor(`${control}.getAttribute('aria-haspopup') === 'dialog'`);
  await send('Emulation.setDeviceMetricsOverride', {width: 1000, height: 800, deviceScaleFactor: 1, mobile: true});
  await waitFor(`${control}.getAttribute('role') === 'combobox'`);
  await send('Emulation.setDeviceMetricsOverride', {width: 1000, height: 450, deviceScaleFactor: 1, mobile: true});
  await waitFor(`${control}.getAttribute('aria-haspopup') === 'dialog'`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await waitFor(`${control}.getAttribute('role') === 'combobox'`);

  const mountWithout = button(root, 'Mount without autofocus');
  await evaluate(`${mountWithout}.focus(); ${mountWithout}.click()`);
  const probe = `${root}.querySelector('[aria-label="Autofocus probe"]')`;
  await waitFor(probe);
  assert.equal(await evaluate(`document.activeElement === ${mountWithout}`), true);
  await evaluate(`${button(root, 'Mount with autofocus')}.click()`);
  await waitFor(`document.activeElement === ${probe}`);
  assert.deepEqual(exceptions, []);
  console.log('PowerSearch closure: controlled events, flags, autofocus, and compact-touch presentation passed');
});
