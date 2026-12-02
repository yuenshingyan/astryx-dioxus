import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8170'});
  await waitFor(`['project-table-body', 'quarterly-table', 'infinite-scroll-recovery']
    .every(id => document.getElementById(id))`);
  assert.deepEqual(await evaluate(`(() => {
    const body = document.getElementById('project-table-body');
    const table = body.closest('table');
    return [table.tBodies.length, table.tBodies[0] === body, getComputedStyle(body).display,
      [...table.children].map(child => child.tagName), [...body.rows].map(row => row.rowIndex)];
  })()`), [1, true, 'table-row-group', ['CAPTION', 'THEAD', 'TBODY', 'TFOOT'], [1, 2]]);
  assert.deepEqual(await evaluate(`(() => {
    const {style} = document.getElementById('project-table-body');
    return [style.getPropertyValue('--project-body-fill').trim(), style.backgroundColor];
  })()`), ['var(--color-background-muted)', 'var(--project-body-fill)']);
  for (const [id, rowCount, firstCell, padding] of [
    ['quarterly-table', 5, 'Revenue', ['4px', '8px']],
    ['infinite-scroll-recovery', 1, 'Product 1', ['8px', '12px']],
  ]) {
    assert.deepEqual(await evaluate(`(() => {
      const table = document.getElementById(${JSON.stringify(id)});
      const body = table.tBodies[0];
      const firstCell = body.rows[0].cells[0];
      const cellStyle = getComputedStyle(firstCell);
      return {
        sections: [...table.children].map(child => child.tagName),
        hasBodyTarget: body.classList.contains('astryx-table-body'),
        directRows: [...body.children].filter(child => child.tagName === 'TR').length,
        allBodyRowsAreInSection: [...table.rows].slice(1).every(row => row.parentElement === body),
        firstCell: firstCell.textContent,
        padding: [cellStyle.paddingBlockStart, cellStyle.paddingInlineStart],
      };
    })()`), {
      sections: ['THEAD', 'TBODY'],
      hasBodyTarget: true,
      directRows: rowCount,
      allBodyRowsAreInSection: true,
      firstCell,
      padding,
    }, id);
  }
  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const table = nodes.find(node => !node.ignored && node.role?.value === 'table' && node.name?.value === 'Project hours');
  assert.ok(table, 'missing project hours table');
  for (const name of ['Documentation', 'Review']) {
    assert.ok(nodes.some(node => {
      if (node.ignored || node.role?.value !== 'rowheader' || node.name?.value !== name) return false;
      for (let parent = byId.get(node.parentId); parent; parent = byId.get(parent.parentId)) {
        if (parent === table) return true;
      }
      return false;
    }), `missing row header: ${name}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('TableBody: native sections in both modes, caller styles, Table-owned density, and accessible row headers passed');
});
