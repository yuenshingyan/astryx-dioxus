import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8168'});
  await waitFor(`!!document.getElementById('project-table-header') && !!document.getElementById('generated-project-table')`);
  assert.deepEqual(await evaluate(`(() => {
    const head = document.getElementById('project-table-header');
    const table = head.closest('table');
    return [table.tHead === head, getComputedStyle(head).display, head.rows.length,
      [...head.rows[0].cells].map(cell => [cell.tagName, cell.scope, cell.textContent]),
      table.tBodies[0].rows.length];
  })()`), [true, 'table-header-group', 1, [['TH', 'col', 'Project'], ['TH', 'col', 'Status']], 1]);
  assert.deepEqual(await evaluate(`(() => {
    const table = document.getElementById('generated-project-table');
    return [[...table.children].map(section => section.tagName), table.tHead.rows.length,
      [...table.tHead.rows[0].cells].map(cell => [cell.tagName, cell.scope, cell.textContent]),
      [...table.tBodies[0].rows[0].cells].map(cell => cell.textContent)];
  })()`), [['THEAD', 'TBODY'], 1, [['TH', 'col', 'Project'], ['TH', 'col', 'Status']], ['Documentation', 'In review']]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const descendants = node => (node.childIds ?? []).flatMap(id => {
    const child = byId.get(id);
    return child ? [child, ...descendants(child)] : [];
  });
  for (const name of ['Project status', 'Project status from data']) {
    const table = nodes.find(node => !node.ignored && node.role?.value === 'table' && node.name?.value === name);
    assert.ok(table, `missing named table: ${name}`);
    assert.deepEqual(descendants(table).filter(node => !node.ignored && node.role?.value === 'columnheader').map(node => node.name.value), ['Project', 'Status']);
  }
  assert.deepEqual(exceptions, []);
  console.log('TableHeader: native table structure and accessible column headers passed');
});
