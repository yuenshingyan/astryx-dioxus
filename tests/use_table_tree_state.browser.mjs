import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const table = `document.getElementById('tree-state-table')`;
  const rows = `${table}.tBodies[0].rows`;
  const root = `${rows}[0].querySelector('button')`;
  const all = `${table}.tHead.querySelector('button')`;
  const draft = `${table}.querySelector('input[aria-label="Draft for Button.tsx"]')`;
  const expanded = button => `${button}.getAttribute('aria-expanded') === 'true'`;
  const names = () => evaluate(`Array.from(${rows}, row => row.cells[0].textContent)`);

  await waitFor(`!!${table}?.tBodies[0]?.rows.length`);
  assert.deepEqual(await names(), ['src', 'components', 'index.ts', 'package.json']);
  assert.equal(await evaluate(expanded(root)), true);
  assert.equal(await evaluate(`${all}.getAttribute('aria-label')`), 'Expand all rows');
  assert.equal(await evaluate(`(() => {
    const child = ${rows}[1].cells[0].querySelector('.astryx-table-tree__cell');
    return parseFloat(getComputedStyle(child).paddingInlineStart) /
      parseFloat(getComputedStyle(document.documentElement).fontSize);
  })()`), 1, 'the default medium indent is one rem per level');

  await evaluate(`document.getElementById('tree-state-drafts').click()`);
  await evaluate(`${all}.click()`);
  await waitFor(`!!${draft} && ${expanded(all)}`);
  assert.deepEqual(await names(), ['src', 'components', 'Button.tsx', 'Table.tsx', 'index.ts', 'package.json']);
  await evaluate(`(() => {
    globalThis.oldDraft = ${draft};
    oldDraft.value = 'unsaved';
    oldDraft.dispatchEvent(new Event('input', {bubbles: true}));
  })()`);
  await waitFor(`${draft}?.dataset.hasDraft === 'true'`);

  await evaluate(`${root}.click()`);
  await waitFor(`${rows}.length === 2 && !(${expanded(root)})`);
  assert.deepEqual(await names(), ['src', 'package.json']);
  assert.equal(await evaluate(`${draft} === null && !oldDraft.isConnected`), true);
  await evaluate(`${root}.click()`);
  await waitFor(`!!${draft} && ${expanded(all)}`);
  assert.equal(await evaluate(`${draft} !== oldDraft && ${draft}.value === '' && ${draft}.dataset.hasDraft === 'false'`), true,
    'reopening restores descendant expansion, but mounts a fresh cell-local draft');

  await evaluate(`${all}.click()`);
  await waitFor(`${rows}.length === 2 && !(${expanded(all)})`);
  await evaluate(`${root}.click()`);
  await waitFor(`${rows}.length === 4 && ${expanded(root)}`);
  assert.deepEqual(await names(), ['src', 'components', 'index.ts', 'package.json'],
    'collapse-all clears descendant expansion too');
  assert.deepEqual(exceptions, []);
});
