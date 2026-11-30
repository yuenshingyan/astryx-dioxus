import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const unseeded = `document.getElementById('table-filter-unseeded')`;
  const seeded = `document.getElementById('table-filter-seeded')`;
  const names = demo => `Array.from(${demo}.querySelectorAll('tbody tr'), row => row.cells[0].textContent)`;
  const input = demo => `${demo}.querySelector('input')`;
  const all = ['Alice Johnson', 'Bob Smith'];

  await waitFor(`!!${seeded}?.querySelector('tbody tr') && !!${unseeded}?.querySelector('tbody tr')`);
  assert.deepEqual(await evaluate(names(unseeded)), all);
  assert.deepEqual(await evaluate(names(seeded)), ['Alice Johnson']);
  assert.equal(await evaluate(`${input(unseeded)}.value`), '');
  assert.equal(await evaluate(`${input(seeded)}.value`), 'Alice');

  await evaluate(`(() => {
    const field = ${input(seeded)};
    field.value = 'Bob';
    field.dispatchEvent(new Event('input', {bubbles: true}));
  })()`);
  await waitFor(`${names(seeded)}.join() === 'Bob Smith'`);
  assert.deepEqual(await evaluate(names(unseeded)), all, 'each hook owns a separate map');

  await evaluate(`${seeded}.querySelector('button').click()`);
  await waitFor(`${input(seeded)}.value === '' && ${names(seeded)}.length === 2`);
  assert.deepEqual(await evaluate(names(seeded)), all);
  assert.deepEqual(exceptions, []);
});
