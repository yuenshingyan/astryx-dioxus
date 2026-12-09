import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const section = id => `document.querySelector('#table-pagination-${id}')`;
  await waitFor(`${section('default')}?.querySelector('nav')`);

  assert.equal(await evaluate(`${section('default')}.querySelector('nav').getAttribute('aria-label')`), 'Table pagination');
  assert.equal(await evaluate(`${section('default')}.querySelector('select')`), null);
  // 35 items at the default size of ten requires exactly four page controls.
  assert.equal(await evaluate(`${section('default')}.querySelector('[aria-label="Go to page 4"]') !== null`), true);
  assert.equal(await evaluate(`${section('default')}.querySelector('[aria-label="Go to page 5"]')`), null);

  for (const [id, base] of [['both', 'Table pagination'], ['custom', 'Inventory pages']]) {
    const names = await evaluate(`Array.from(${section(id)}.querySelectorAll('nav'), nav => nav.getAttribute('aria-label'))`);
    assert.deepEqual(names, [`${base} (top)`, `${base} (bottom)`]);
  }
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const label of ['Table pagination', 'Table pagination (top)', 'Table pagination (bottom)', 'Inventory pages (top)', 'Inventory pages (bottom)']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === label), label);
  }

  const custom = section('custom');
  assert.deepEqual(await evaluate(`Array.from(${custom}.querySelector('select').options, option => option.value).filter(Boolean)`), ['7', '10', '11']);
  await evaluate(`(() => {
    const select = ${custom}.querySelector('select');
    select.value = '11';
    select.dispatchEvent(new Event('change', {bubbles: true}));
  })()`);
  await waitFor(`${custom}.querySelector('[data-pagination-state]').textContent === '1:11'`);
  assert.equal(await evaluate(`${custom}.querySelector('[data-pagination-requests]').textContent`), 'size:11,page:1');
  assert.deepEqual(await evaluate(`Array.from(${custom}.querySelectorAll('select'), select => select.value)`), ['11', '11']);
  assert.deepEqual(await evaluate(`Array.from(${custom}.querySelectorAll('nav'), nav => nav.dataset.size)`), ['md', 'md']);

  // Controls only request state; they never slice caller-owned rows, even at page 3.
  await evaluate(`${custom}.querySelector('[aria-label="Go to page 3"]').click()`);
  await waitFor(`${custom}.querySelector('[data-pagination-state]').textContent === '3:11'`);
  assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows.length`), 13);
  assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows[0].textContent`), 'Retained row 1');
  assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows[12].textContent`), 'Retained row 13');
  assert.equal(await evaluate(`${custom}.querySelectorAll('[aria-current="page"]').length`), 2);
  assert.deepEqual(exceptions, []);
  console.log('useTablePagination: numeric page sizes, callback ordering, landmark names and caller-owned rows passed');
});
