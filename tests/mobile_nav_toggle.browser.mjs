import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8167'});

  const section = `document.getElementById('mobile-nav-toggle-examples')`;
  await waitFor(`${section}?.querySelectorAll('dialog').length === 2`);
  assert.deepEqual(await evaluate(`Array.from(${section}.querySelectorAll(':scope > h3'), h => h.textContent)`), [
    'MobileNavToggle — Basic', 'MobileNavToggle',
  ]);

  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {})});
    }
  };

  for (const {id, label, isCustom} of [
    {id: 'mobile-nav-basic-panel', label: 'Open menu', isCustom: true},
    {id: 'mobile-nav-showcase-panel', label: 'Open navigation', isCustom: false},
  ]) {
    const toggle = `${section}.querySelector('button[aria-controls="${id}"]')`;
    const drawer = `document.getElementById('${id}')`;
    await waitFor(`${toggle}?.getAttribute('aria-expanded') === 'false' && !${drawer}.open`);
    assert.equal(await evaluate(`${drawer}.tagName`), 'DIALOG');
    assert.equal(await evaluate(`${toggle}.dataset.variant`), 'ghost');
    assert.equal(await evaluate(`${toggle}.getAttribute('aria-label')`), label);
    // Both pinned templates place the standalone toggle beside a custom title.
    assert.equal(await evaluate(`${toggle}.parentElement.textContent.trim()`), 'Page title');
    assert.equal(await evaluate(`${toggle}.parentElement.querySelectorAll('button').length`), 1);
    assert.equal(await evaluate(`${toggle}.textContent.trim()`), '');
    assert.equal(await evaluate(`${toggle}.querySelectorAll('svg').length`), 1);
    assert.equal(await evaluate(`!!${toggle}.querySelector('.custom-toggle-icon svg')`), isCustom);
    assert.equal(await evaluate(`!!${toggle}.querySelector('path[d="M9 4.5v15m6-15v15m-10.875 0h15.75c.621 0 1.125-.504 1.125-1.125V5.625c0-.621-.504-1.125-1.125-1.125H4.125C3.504 4.5 3 5.004 3 5.625v12.75c0 .621.504 1.125 1.125 1.125z"]')`), isCustom);
    assert.equal(await evaluate(`!!${toggle}.querySelector('path[d="M4 6h16M4 12h16M4 18h16"]')`), !isCustom);
    const {nodes} = await send('Accessibility.getFullAXTree');
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === label &&
      node.properties?.some(property => property.name === 'expanded' && property.value?.value === false)));

    await evaluate(`${toggle}.focus()`);
    await press('Enter', 13);
    await waitFor(`${drawer}.matches(':modal') && ${toggle}.getAttribute('aria-expanded') === 'true'`);
    assert.ok(await evaluate(`${drawer}.contains(document.activeElement)`));
    assert.deepEqual(await evaluate(`Array.from(${drawer}.querySelectorAll('nav a'), link => link.textContent.trim())`), ['Home', 'Settings']);
    await press('Escape', 27);
    await waitFor(`!${drawer}.open && ${toggle}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${toggle}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('MobileNavToggle: both named drawers, glyphs, accessible names, keyboard activation and focus return');
});
