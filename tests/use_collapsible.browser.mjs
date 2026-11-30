import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8213'});

  const sample = "document.getElementById('collapsible-catalog-hook')";
  const trigger = `${sample}.querySelector('button')`;
  const details = `${sample}.querySelector('[role="region"]')`;
  const expanded = `${trigger}.getAttribute('aria-expanded')`;
  const controlledId = `${trigger}.getAttribute('aria-controls')`;
  const label = `${trigger}.textContent.trim()`;
  await waitFor(`${sample}?.querySelector('button')?.getAttribute('aria-expanded') === 'true'`);
  const id = await evaluate(controlledId);
  assert.ok(id);
  assert.equal(await evaluate(`${details}.id`), id);
  assert.equal(await evaluate(`${details}.getAttribute('aria-label')`), 'Release checklist details');
  assert.equal(await evaluate(label), 'Hide details');
  assert.equal(await evaluate(`${sample}.querySelector('.astryx-collapsible') === null`), true);

  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.focus()`);
  const pressEnter = async () => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  };
  await pressEnter();
  await waitFor(`${expanded} === 'false' && ${details} === null`);
  assert.equal(await evaluate(label), 'Show details');
  assert.equal(await evaluate(`document.activeElement === ${trigger}`), true);

  await pressEnter();
  await waitFor(`${expanded} === 'true' && ${details} !== null`);
  assert.equal(await evaluate(`${details}.id`), id);
  assert.equal(await evaluate(controlledId), id);
  assert.equal(await evaluate(label), 'Hide details');
  assert.deepEqual(exceptions, []);
  console.log('useCollapsible: custom disclosure keyboard activation, focus, and ARIA linkage passed');
});
