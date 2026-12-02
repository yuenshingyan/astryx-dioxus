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
  const edit = (demo, value) => evaluate(`(() => {
    const field = ${input(demo)};
    field.value = ${JSON.stringify(value)};
    field.dispatchEvent(new Event('input', {bubbles: true}));
  })()`);
  const all = ['Alice Johnson', 'Bob Smith'];

  await waitFor(`!!${seeded}?.querySelector('tbody tr') && !!${unseeded}?.querySelector('tbody tr')`);
  assert.deepEqual(await evaluate(names(unseeded)), all);
  assert.deepEqual(await evaluate(names(seeded)), ['Alice Johnson']);
  assert.equal(await evaluate(`${input(unseeded)}.value`), '');
  assert.equal(await evaluate(`${input(seeded)}.value`), 'Alice');

  await edit(seeded, 'Bob');
  await waitFor(`${names(seeded)}.join() === 'Bob Smith'`);
  assert.deepEqual(await evaluate(names(unseeded)), all, 'editing the seed leaves the other map empty');

  await edit(unseeded, 'Alice');
  await waitFor(`${names(unseeded)}.join() === 'Alice Johnson'`);
  assert.deepEqual(await evaluate(names(seeded)), ['Bob Smith'], 'an omitted seed also allows independent writes');

  await edit(unseeded, '');
  await waitFor(`${names(unseeded)}.length === 2`);
  assert.deepEqual(await evaluate(names(unseeded)), all, 'clearing the field through onFilterChange restores both rows');
  assert.deepEqual(await evaluate(names(seeded)), ['Bob Smith'], 'removing one filter does not clear the other map');

  await evaluate(`${seeded}.querySelector('button').click()`);
  await waitFor(`${input(seeded)}.value === '' && ${names(seeded)}.length === 2`);
  assert.deepEqual(await evaluate(names(seeded)), all);
  assert.deepEqual(exceptions, []);
});
