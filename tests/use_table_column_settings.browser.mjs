import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const demo = "document.getElementById('table-column-settings')";
  const select = `${demo}.querySelector('select')`;
  const table = `${demo}.querySelector('table')`;
  const texts = cells => `Array.from(${cells}, cell => cell.textContent.trim())`;
  const headers = texts(`${table}.tHead.rows[0].cells`);
  const rows = `Array.from(${table}.tBodies[0].rows, row => ${texts('row.cells')})`;
  const selected = `Array.from(${select}.selectedOptions, option => option.value)`;
  const expectHeaders = labels => waitFor(`${headers}.join('|') === ${JSON.stringify(labels.join('|'))}`);
  const choose = keys => evaluate(`(() => {
    for (const option of ${select}.options) option.selected = ${JSON.stringify(keys)}.includes(option.value);
    ${select}.dispatchEvent(new Event('change', {bubbles: true}));
  })()`);

  await waitFor(`${demo}?.querySelector('table')?.tBodies[0]?.rows.length === 5`);
  await expectHeaders(['Name', 'Email', 'Role', 'Department', 'Status']);
  assert.ok(await evaluate(`${select}.multiple && ${select}.options[0].disabled && ${select}.options[0].selected`));
  assert.deepEqual(await evaluate(selected), ['name', 'email', 'role', 'department', 'status']);
  assert.ok(await evaluate(`Array.from(${table}.tHead.rows[0].cells).every(cell => cell.scope === 'col')`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'listbox' && node.name?.value === 'Columns'));

  await choose(['name', 'role', 'status']);
  await expectHeaders(['Name', 'Role', 'Status']);
  await choose(['name', 'email', 'role', 'status']);
  await expectHeaders(['Name', 'Role', 'Status', 'Email']);
  assert.deepEqual(await evaluate(rows), [
    ['Alice Johnson', 'Engineer', 'Active', 'alice@example.com'],
    ['Bob Smith', 'Designer', 'Active', 'bob@example.com'],
    ['Charlie Brown', 'Manager', 'Away', 'charlie@example.com'],
    ['Diana Prince', 'Engineer', 'Active', 'diana@example.com'],
    ['Eve Davis', 'Admin', 'Inactive', 'eve@example.com'],
  ]);
  // A picker update that omits Name still cannot remove the essential column.
  await choose([]);
  await expectHeaders(['Name']);
  await waitFor(`${selected}.join(',') === 'name'`);
  assert.ok(await evaluate(`${rows}.every(row => row.length === 1)`));
  assert.deepEqual(exceptions, []);
});
