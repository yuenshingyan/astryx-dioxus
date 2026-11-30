import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8194'});

  const region = 'document.getElementById("controlled-table-selection-example")';
  const toolbar = 'document.getElementById("controlled-selection-toolbar")';
  const filter = 'document.getElementById("controlled-selection-filter")';
  const boxes = `${region}.querySelectorAll('input[type="checkbox"]')`;
  const [all, budget, forecast, locked, otherLocked] = Array.from({length: 5}, (_, index) => `${boxes}[${index}]`);
  const count = n => `${toolbar}?.textContent.includes('${n} selected')`;
  const click = target => evaluate(`${target}.click()`);

  await waitFor(`${region} && ${boxes}.length === 5 && ${count(1)}`);
  assert.equal(await evaluate(`${region}.querySelector('tbody tr:last-child').querySelector('input')`), null);
  assert.equal(await evaluate(`${locked}.checked && ${locked}.getAttribute('aria-disabled') === 'true'`), true);
  assert.equal(await evaluate(`!${all}.checked && !${all}.indeterminate`), true);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => node.role?.value === 'checkbox' && node.name?.value === 'Select all visible reports'));

  await click(budget);
  await waitFor(`${count(2)} && ${all}.indeterminate`);
  await click(all);
  await waitFor(`${count(3)} && ${all}.checked && !${all}.indeterminate`);
  assert.equal(await evaluate(`${budget}.checked && ${forecast}.checked && ${locked}.checked && !${otherLocked}.checked`), true);

  await click(filter);
  await waitFor(`${boxes}.length === 2 && ${all}.checked && ${count(3)}`);
  await click(all);
  await waitFor(`${count(2)} && !${all}.checked && !${all}.indeterminate`);
  await click(filter);
  await waitFor(`${boxes}.length === 5 && ${all}.indeterminate`);
  assert.equal(await evaluate(`!${budget}.checked && ${forecast}.checked && ${locked}.checked && !${otherLocked}.checked`), true);

  await click(all);
  await waitFor(`${all}.checked && ${count(3)}`);
  await click(all);
  await waitFor(`${count(1)} && !${all}.checked && !${all}.indeterminate`);
  assert.equal(await evaluate(`!${budget}.checked && !${forecast}.checked && ${locked}.checked && !${otherLocked}.checked`), true);

  await click(filter);
  await waitFor(`${boxes}.length === 2 && ${count(1)}`);
  await click(`${toolbar}.querySelector('button')`);
  await waitFor(`!${toolbar}`);
  await click(filter);
  await waitFor(`${boxes}.length === 5 && !${locked}.checked`);
  assert.deepEqual(exceptions, []);
});
