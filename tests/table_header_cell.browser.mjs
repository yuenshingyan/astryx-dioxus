import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8172'});
  await waitFor(`!!document.getElementById('project-docs-row') && !!document.getElementById('quarterly-table')`);
  assert.deepEqual(await evaluate(`['project-hours-column', 'project-docs-row'].map(id => {
    const cell = document.getElementById(id);
    return [cell.tagName, cell.scope, cell.className, cell.hasAttribute('role')];
  })`), [['TH', 'col', 'astryx-table-header-cell', false], ['TH', 'row', 'astryx-table-header-cell', false]]);
  const standalone = await evaluate(`(() => {
    const cell = document.getElementById('project-hours-column');
    const treatment = element => {
      const style = getComputedStyle(element);
      return [style.paddingBlockStart, style.paddingInlineStart, style.fontWeight, style.color,
        style.borderBlockEndWidth, style.borderInlineEndWidth, style.whiteSpace, style.textOverflow];
    };
    return [treatment(cell), treatment(cell.previousElementSibling)];
  })()`);
  assert.deepEqual(standalone[0], standalone[1], 'standalone cell matches its plain th sibling');

  const table = 'document.getElementById("quarterly-table")';
  assert.deepEqual(await evaluate(`[${table}.dataset.density, ${table}.dataset.dividers]`), ['compact', 'grid']);
  const appearances = await evaluate(`(() => {
    const table = ${table};
    const {density: originalDensity, dividers: originalDividers} = table.dataset;
    const row = table.tHead.rows[0];
    const headers = [row.cells[0], row.cells[row.cells.length - 1]];
    const tokenProbe = document.createElement('span');
    tokenProbe.style.cssText = 'color:var(--color-text-secondary);background-color:var(--color-border);' +
      'font-weight:var(--font-weight-semibold);border:var(--border-width) solid';
    headers[0].append(tokenProbe);
    const expected = getComputedStyle(tokenProbe);
    const appearances = {};
    try {
      // Vary the Table attributes, not the cells: the cascade is the context here.
      for (const density of ['compact', 'balanced', 'spacious']) {
        table.dataset.density = density;
        for (const dividers of ['rows', 'columns', 'grid', 'none']) {
          table.dataset.dividers = dividers;
          appearances[density + '/' + dividers] = headers.map(header => {
            const style = getComputedStyle(header);
            return {
              padding: [style.paddingBlockStart, style.paddingBlockEnd, style.paddingInlineStart, style.paddingInlineEnd],
              semibold: style.fontWeight === expected.fontWeight,
              secondary: style.color === expected.color,
              bottomRule: style.borderBlockEndStyle === 'solid' &&
                style.borderBlockEndWidth === expected.borderBlockEndWidth &&
                style.borderBlockEndColor === expected.backgroundColor,
              inlineRule: style.borderInlineEndWidth === '0px' ? 'none' :
                style.borderInlineEndStyle === 'solid' &&
                style.borderInlineEndWidth === expected.borderInlineEndWidth &&
                style.borderInlineEndColor === expected.backgroundColor ? 'token' : 'unexpected',
            };
          });
        }
      }
    } finally {
      table.dataset.density = originalDensity;
      table.dataset.dividers = originalDividers;
      tokenProbe.remove();
    }
    return appearances;
  })()`);
  for (const [density, block, inline] of [['compact', '4px', '8px'], ['balanced', '8px', '12px'], ['spacious', '12px', '16px']]) {
    for (const dividers of ['rows', 'columns', 'grid', 'none']) {
      const choice = `${density}/${dividers}`;
      const base = {padding: [block, block, inline, inline], semibold: true, secondary: true, bottomRule: true};
      const hasColumns = dividers === 'columns' || dividers === 'grid';
      assert.deepEqual(appearances[choice], [
        {...base, inlineRule: hasColumns ? 'token' : 'none'},
        {...base, inlineRule: 'none'},
      ], choice);
    }
  }

  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  for (const [role, name] of [['columnheader', 'Hours'], ['rowheader', 'Documentation']]) {
    assert.ok(nodes.some(node => {
      if (node.ignored || node.role?.value !== role || node.name?.value !== name) return false;
      for (let parent = byId.get(node.parentId); parent; parent = byId.get(parent.parentId)) {
        if (parent.role?.value === 'table' && parent.name?.value === 'Project hours') return true;
      }
      return false;
    }), `missing ${role}: ${name}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('TableHeaderCell: standalone and inherited styles, native scopes, and accessible headers passed');
});
