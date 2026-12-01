import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8171'});
  await waitFor(`['project-hours-cell', 'quarterly-table'].every(id => document.getElementById(id))`);
  assert.deepEqual(await evaluate(`(() => {
    const cell = document.getElementById('project-hours-cell');
    return [cell.tagName, getComputedStyle(cell).display, cell.cellIndex, cell.hasAttribute('role'),
      cell.headers.split(' ').map(id => document.getElementById(id).textContent)];
  })()`), ['TD', 'table-cell', 1, false, ['Documentation', 'Hours']]);
  const standalone = await evaluate(`(() => {
    const treatment = cell => {
      const style = getComputedStyle(cell);
      return [style.fontSize, style.paddingBlockStart, style.paddingBlockEnd,
        style.paddingInlineStart, style.paddingInlineEnd, style.borderBlockEndWidth, style.borderInlineEndWidth];
    };
    return [treatment(document.getElementById('project-hours-cell')),
      treatment(document.querySelector('#project-table-footer td'))];
  })()`);
  assert.deepEqual(standalone[0], standalone[1], 'standalone TableCell matches a plain td');

  const appearances = await evaluate(`(() => {
    const table = document.getElementById('quarterly-table');
    const {density, dividers} = table.dataset;
    const direction = table.getAttribute('dir');
    const cssText = table.style.cssText;
    const rows = table.tBodies[0].rows;
    const first = rows[0].cells;
    const last = rows[rows.length - 1].cells;
    const corners = [first[0], first[first.length - 1], last[0], last[last.length - 1]];
    const readBorder = (style, edge) => [style['border' + edge + 'Width'],
      style['border' + edge + 'Style'], style['border' + edge + 'Color']];
    const states = {};
    try {
      // Distinct overrides catch hard-coded values or use of the wrong tokens.
      for (const [token, value] of Object.entries({
        '--spacing-1': '5px', '--spacing-2': '9px', '--spacing-3': '13px', '--spacing-4': '17px',
        '--text-body-size': '19px', '--border-width': '2px', '--color-border': 'rgb(45, 67, 89)',
      })) table.style.setProperty(token, value);
      // Change the owning Table's DOM settings; the cells must not need their own settings.
      for (const dir of ['ltr', 'rtl']) {
        table.dir = dir;
        for (const density of ['compact', 'balanced', 'spacious']) {
          table.dataset.density = density;
          for (const dividers of ['rows', 'columns', 'grid', 'none']) {
            table.dataset.dividers = dividers;
            states[[dir, density, dividers].join('/')] = corners.map(cell => {
              const style = getComputedStyle(cell);
              return {
                padding: [style.paddingBlockStart, style.paddingBlockEnd,
                  style.paddingInlineStart, style.paddingInlineEnd],
                font: style.fontSize,
                rowBorder: readBorder(style, 'BlockEnd'),
                columnBorder: readBorder(style, dir === 'rtl' ? 'Left' : 'Right'),
                oppositeBorder: style[dir === 'rtl' ? 'borderRightWidth' : 'borderLeftWidth'],
              };
            });
          }
        }
      }
    } finally {
      table.dataset.density = density;
      table.dataset.dividers = dividers;
      if (direction === null) table.removeAttribute('dir');
      else table.setAttribute('dir', direction);
      table.style.cssText = cssText;
    }
    return states;
  })()`);
  const rule = ['2px', 'solid', 'rgb(45, 67, 89)'];
  for (const dir of ['ltr', 'rtl']) {
    for (const [density, block, inline] of [['compact', '5px', '9px'],
      ['balanced', '9px', '13px'], ['spacious', '13px', '17px']]) {
      for (const dividers of ['rows', 'columns', 'grid', 'none']) {
        const choice = `${dir}/${density}/${dividers}`;
        const hasRowRules = dividers === 'rows' || dividers === 'grid';
        const hasColumnRules = dividers === 'columns' || dividers === 'grid';
        for (const [index, cell] of appearances[choice].entries()) {
          const corner = `${choice} cell ${index}`;
          assert.deepEqual(cell.padding, [block, block, inline, inline], corner);
          assert.equal(cell.font, '19px', corner);
          if (hasRowRules && index < 2) assert.deepEqual(cell.rowBorder, rule, corner);
          else assert.equal(cell.rowBorder[0], '0px', corner);
          if (hasColumnRules && index % 2 === 0) assert.deepEqual(cell.columnBorder, rule, corner);
          else assert.equal(cell.columnBorder[0], '0px', corner);
          assert.equal(cell.oppositeBorder, '0px', corner);
        }
      }
    }
  }

  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  assert.ok(nodes.some(node => {
    if (node.ignored || node.role?.value !== 'cell' || node.name?.value !== '8') return false;
    for (let parent = byId.get(node.parentId); parent; parent = byId.get(parent.parentId)) {
      if (parent.role?.value === 'table' && parent.name?.value === 'Project hours') return true;
    }
    return false;
  }), 'the hours value is exposed as a native cell in the project table');
  assert.deepEqual(exceptions, []);
  console.log('TableCell: standalone and inherited styles, native header references, and accessibility tree passed');
});
