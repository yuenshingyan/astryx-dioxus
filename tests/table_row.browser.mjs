import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8173'});
  await waitFor(`['project-hours-row', 'quarterly-table'].every(id => document.getElementById(id))`);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('project-hours-row');
    const table = row.closest('table');
    return [[...table.rows].map(item => [item.parentElement.tagName, item.className, item.rowIndex]),
      getComputedStyle(row).display, [...row.cells].map(cell => cell.textContent), row.hasAttribute('role')];
  })()`), [[['THEAD', 'astryx-table-row', 0], ['TBODY', 'astryx-table-row', 1],
    ['TBODY', 'astryx-table-row', 2], ['TFOOT', 'astryx-table-row', 3]], 'table-row', ['Documentation', '8'], false]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const header = nodes.find(node => !node.ignored && node.role?.value === 'rowheader' && node.name?.value === 'Documentation');
  assert.equal(byId.get(header?.parentId)?.role?.value, 'row');

  const table = `document.getElementById('quarterly-table')`;
  const body = `${table}.tBodies[0]`;
  const originalRows = `${body}.querySelectorAll('tr:not([data-expansion-panel])')`;
  const first = `${originalRows}[0]`;
  const second = `${originalRows}[1]`;
  const headerRow = `${table}.tHead.rows[0]`;
  const transparent = 'rgba(0, 0, 0, 0)';
  const stripe = 'rgb(20, 40, 60)';
  const hover = 'rgb(80, 100, 120)';
  const background = row => `getComputedStyle(${row}).backgroundColor`;
  const backgrounds = rows => `Array.from(${rows}, row => getComputedStyle(row).backgroundColor)`;
  const moveTo = async row => {
    const point = await evaluate(`(() => {
      const cell = (${row}).cells[0];
      cell.scrollIntoView({block: 'center', inline: 'nearest', behavior: 'instant'});
      const {left, right, top, height} = cell.getBoundingClientRect();
      const viewport = cell.closest('.astryx-table-scroll-wrapper').getBoundingClientRect();
      return {x: (Math.max(left, viewport.left) + Math.min(right, viewport.right)) / 2, y: top + height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
    await waitFor(`(${row}).matches(':hover')`);
  };

  assert.deepEqual(await evaluate(backgrounds(originalRows)), Array(5).fill(transparent),
    'the original table has no stripes');
  assert.equal(await evaluate(background(`document.getElementById('project-hours-row')`)), transparent,
    'a standalone row has no table paint');

  const dividers = await evaluate(`(() => {
    const table = ${table};
    const edges = cell => {
      const style = getComputedStyle(cell);
      return [style.borderBlockEndWidth, style.borderInlineEndWidth];
    };
    return ['rows', 'columns', 'grid', 'none'].map(mode => {
      table.dataset.dividers = mode;
      return [edges(table.tHead.rows[0].cells[0]), edges(table.tBodies[0].rows[0].cells[0]),
        edges(table.tBodies[0].rows[4].cells[4])];
    });
  })()`);
  assert.deepEqual(dividers, [
    [['1px', '0px'], ['1px', '0px'], ['0px', '0px']],
    [['1px', '1px'], ['0px', '1px'], ['0px', '0px']],
    [['1px', '1px'], ['1px', '1px'], ['0px', '0px']],
    [['1px', '0px'], ['0px', '0px'], ['0px', '0px']],
  ], 'the owning table controls dividers, with an independent header separator');

  await evaluate(`(() => {
    const table = ${table};
    table.style.setProperty('--color-background-muted', '${stripe}');
    table.style.setProperty('--color-overlay-hover', '${hover}');
    table.style.setProperty('--duration-fast', '240ms');
    table.dataset.striped = 'true';
  })()`);
  const stripedRows = [transparent, stripe, transparent, stripe, transparent];
  assert.deepEqual(await evaluate(backgrounds(originalRows)), stripedRows);
  await evaluate(`(() => {
    const panel = ${body}.insertRow(1);
    panel.setAttribute('data-expansion-panel', '');
    panel.insertCell().textContent = 'Expanded details';
  })()`);
  assert.deepEqual(await evaluate(backgrounds(originalRows)), stripedRows,
    'an inserted expansion panel does not change stripe parity');

  await moveTo(second);
  assert.equal(await evaluate(background(second)), stripe, 'hover disabled on the owning table');
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  await evaluate(`${table}.setAttribute('data-hover', 'true')`);
  assert.deepEqual(await evaluate(`(() => {
    const style = getComputedStyle(${second});
    return [style.transitionProperty, style.transitionDuration];
  })()`), ['background-color', '0.24s']);
  await waitFor(`${background(second)} === '${hover}'`);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  assert.equal(await evaluate(`getComputedStyle(${second}).transitionDuration`), '0s');
  await evaluate(`${second}.setAttribute('aria-disabled', 'true')`);
  assert.equal(await evaluate(background(second)), stripe, 'an aria-disabled row keeps its stripe under the pointer');
  await moveTo(headerRow);
  assert.equal(await evaluate(background(headerRow)), transparent, 'header rows never inherit hover paint');
  await evaluate(`${table}.removeAttribute('data-striped')`);
  await moveTo(first);
  assert.equal(await evaluate(background(first)), hover, 'hover also works without striping');
  await moveTo(second);
  assert.equal(await evaluate(background(second)), transparent, 'disabled row is unpainted when stripes are off');

  assert.deepEqual(exceptions, []);
  console.log('TableRow: native semantics, inherited dividers, stripe parity and hover passed');
});
