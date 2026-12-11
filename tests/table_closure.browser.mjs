import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral evidence only: this suite does not claim pinned visual parity.
// Mount the large showcase once to avoid redundant startup after a suite
// timeout. Each scenario owns a distinct fixture; the last
// scenario explicitly resets the sort state it shares with the first.
const scenarios = [];
const scenario = (name, run) => scenarios.push({name, run});

// Table-closure-37: exercise the documented pointer sequence, not only Enter.
scenario('pointer multi-sort orders', async ({send, evaluate, waitFor, exceptions}) => {
  const table = `document.querySelector('#table-multi-sort-orders table')`;
  const summary = `document.getElementById('table-order-sort').textContent`;
  const customer = `${table}.tHead.rows[0].cells[1].querySelector('button')`;
  const total = `${table}.tHead.rows[0].cells[2].querySelector('button')`;
  const click = async (button, modifiers = 0) => {
    const point = await evaluate(`(() => {
      const button = ${button};
      button.scrollIntoView({block: 'center', inline: 'nearest', behavior: 'instant'});
      const rect = button.getBoundingClientRect();
      return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point,
      button: 'left', clickCount: 1, modifiers});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point,
      button: 'left', clickCount: 1, modifiers});
  };
  const expectSort = async (label, ids) => {
    await waitFor(`${summary} === ${JSON.stringify(`Sorted by: ${label}`)}`);
    assert.deepEqual(await evaluate(`[...${table}.tBodies[0].rows].map(row => row.cells[0].textContent)`), ids);
  };
  await waitFor(`${table}?.tBodies[0]?.rows.length === 7`);
  await expectSort('none', ['1042', '1043', '1044', '1045', '1046', '1047', '1048']);
  await click(customer);
  await expectSort('customer ascending', ['1043', '1045', '1048', '1044', '1047', '1042', '1046']);
  await click(total, 8); // CDP Shift modifier: preserve Customer as primary.
  await expectSort('customer ascending, then total ascending',
    ['1045', '1048', '1043', '1044', '1047', '1046', '1042']);
  assert.deepEqual(await evaluate(`[${customer}, ${total}].map(button => {
    const description = document.getElementById(button.getAttribute('aria-describedby'));
    return [button.closest('th').getAttribute('aria-sort'), description?.textContent];
  })`), [['ascending', 'Sort priority 1 of 2'], ['ascending', 'Sort priority 2 of 2']]);
  assert.equal(await evaluate(`[...${table}.tBodies[0].rows].every(row =>
    getComputedStyle(row.cells[2]).textAlign === 'end')`), true);
  await click(total);
  await expectSort('total descending', ['1047', '1043', '1042', '1048', '1044', '1045', '1046']);
  assert.equal(await evaluate(`${customer}.closest('th').hasAttribute('aria-sort')`), false,
    'ordinary activation replaces the primary sort instead of retaining Customer');
  assert.deepEqual(exceptions, []);
});

// Table-closure-37: compare every tree cell, including data hidden on mount.
scenario('tree data and aggregate collapse', async ({evaluate, waitFor, exceptions}) => {
  const table = `document.getElementById('tree-state-table')`;
  const all = `${table}.tHead.querySelector('button')`;
  const rows = () => evaluate(`[...${table}.tBodies[0].rows].map(row =>
    [...row.cells].map(cell => cell.textContent.trim()))`);
  const initial = [['src', 'folder', ''], ['components', 'folder', ''],
    ['index.ts', 'file', '0.4 KB'], ['package.json', 'file', '1.8 KB']];
  await waitFor(`${table}?.tBodies[0]?.rows.length === 4`);
  assert.deepEqual(await rows(), initial);
  assert.deepEqual(await evaluate(`[...${table}.tHead.rows[0].cells].map(cell => cell.textContent.trim())`),
    ['Name', 'Kind', 'Size']);
  assert.equal(await evaluate(`${all}.getAttribute('aria-label')`), 'Expand all rows');
  await evaluate(`${all}.click()`);
  await waitFor(`${table}.tBodies[0].rows.length === 6`);
  assert.deepEqual(await rows(), [initial[0], initial[1],
    ['Button.tsx', 'file', '4.2 KB'], ['Table.tsx', 'file', '12.8 KB'], initial[2], initial[3]]);
  assert.equal(await evaluate(`${all}.getAttribute('aria-label')`), 'Collapse all rows');
  await evaluate(`globalThis.tableClosureTreeRows = [...${table}.tBodies[0].rows].slice(1, 5)`);
  await evaluate(`${all}.click()`);
  await waitFor(`${table}.tBodies[0].rows.length === 2`);
  assert.deepEqual(await rows(), [initial[0], initial[3]]);
  assert.equal(await evaluate(`tableClosureTreeRows.every(row => !row.isConnected)`), true,
    'aggregate collapse removes descendant DOM nodes rather than merely hiding rows');
  assert.equal(await evaluate(`${all}.getAttribute('aria-label')`), 'Expand all rows');
  assert.deepEqual(exceptions, []);
});

// Table-closure-33: the named job recipe must keep its custom gray dot distinct
// from semantic glyphs and the caller-selected warning clock.
scenario('job status marker', async ({evaluate, waitFor, exceptions}) => {
  const jobs = `document.getElementById('table-row-status-jobs')`;
  await waitFor(`${jobs}?.tBodies[0]?.rows.length === 6`);
  assert.deepEqual(await evaluate(`[...${jobs}.tHead.rows[0].cells].map(cell => cell.textContent.trim())`),
    ['Row status', 'Job', 'Owner', 'State']);
  assert.deepEqual(await evaluate(`[...${jobs}.tBodies[0].rows].map(row =>
    [...row.cells].slice(1).map(cell => cell.textContent.trim()))`), [
    ['build-core', 'Ava', 'failed'],
    ['lint', 'Liam', 'running'],
    ['unit-tests', 'Zoe', 'succeeded'],
    ['docsite-deploy', 'Max', 'queued'],
    ['smoke-test', 'Mia', 'succeeded'],
    ['snapshot-review', 'Noah', 'needsAttention'],
  ], 'all six pinned jobs preserve owner/state column positions');
  assert.deepEqual(await evaluate(`(() => {
    const table = ${jobs};
    const cells = [...table.tBodies[0].rows].map(row => row.cells[0]);
    const marker = cells[3].querySelector('[role=img]');
    const dot = marker.querySelector('.astryx-table-row-status__dot');
    const original = table.style.getPropertyValue('--color-icon-gray');
    const priority = table.style.getPropertyPriority('--color-icon-gray');
    const semanticGlyph = cells[0].querySelector('svg').outerHTML;
    const paints = ['rgb(17, 34, 51)', 'rgb(68, 85, 102)'].map(color => {
      table.style.setProperty('--color-icon-gray', color);
      return getComputedStyle(dot).backgroundColor;
    });
    if (original) table.style.setProperty('--color-icon-gray', original, priority);
    else table.style.removeProperty('--color-icon-gray');
    const bounds = dot.getBoundingClientRect();
    return {
      label: marker.getAttribute('aria-label'),
      paints,
      dimensions: [bounds.width, bounds.height],
      hasGlyph: !!marker.querySelector('svg'),
      clock: !!cells[1].querySelector('svg circle'),
      semanticGlyphUnchanged: semanticGlyph === cells[0].querySelector('svg').outerHTML,
    };
  })()`), {
    label: 'Queued',
    paints: ['rgb(17, 34, 51)', 'rgb(68, 85, 102)'],
    dimensions: [8, 8],
    hasGlyph: false,
    clock: true,
    semanticGlyphUnchanged: true,
  }, 'the queued marker stays an 8px dot while custom gray paint changes; it does not select a semantic glyph');
  assert.deepEqual(exceptions, []);
});
// Table-closure-29: verify the existing Resizable Columns recipe's caller data.
scenario('resizable column data', async ({evaluate, waitFor, exceptions}) => {
  const table = `document.querySelector('#column-resize-demo table')`;
  await waitFor(`${table}?.tBodies[0]?.rows.length === 5`);
  assert.deepEqual(await evaluate(`[...${table}.tHead.rows[0].cells].map(cell =>
    [cell.dataset.columnKey, cell.textContent.trim()])`),
  [['name', 'Name'], ['email', 'Email'], ['role', 'Role']]);
  assert.deepEqual(await evaluate(`[...${table}.tBodies[0].rows].map(row =>
    [...row.cells].map(cell => cell.textContent.trim()))`), [
    ['Alice Johnson', 'alice@example.com', 'Engineer'],
    ['Bob Smith', 'bob@example.com', 'Designer'],
    ['Charlie Brown', 'charlie@example.com', 'PM'],
    ['Diana Prince', 'diana@example.com', 'Engineer'],
    ['Eve Davis', 'eve@example.com', 'Analyst'],
  ], 'all five pinned resize rows use the same ordered Name/Email/Role columns');
  assert.equal(await evaluate(`${table}.dataset.hover`), 'true');
  assert.deepEqual(exceptions, []);
});
// Table-closure-25: inline controls must occupy a line below their headings.
scenario('inline filter placement', async ({evaluate, waitFor, exceptions}) => {
  await waitFor(`document.querySelector('#filtering-inline thead input')`);
  assert.deepEqual(await evaluate(`(() => {
    const table = document.querySelector('#filtering-inline table');
    return [...table.tHead.rows[0].cells].map(cell => {
      const below = cell.querySelector('.astryx-table-filter__below');
      const heading = document.createRange();
      heading.selectNodeContents(cell);
      heading.setEndBefore(below);
      const text = heading.getBoundingClientRect();
      const box = below.getBoundingClientRect();
      const bounds = cell.getBoundingClientRect();
      return [heading.toString().trim(),
        box.width > 0 && box.height > 0,
        box.top >= text.bottom - 1,
        box.left >= bounds.left - 1 && box.right <= bounds.right + 1,
        box.bottom <= bounds.bottom + 1,
        !!below.querySelector('input, [role="combobox"], [role="spinbutton"]'),
        !!below.querySelector('[aria-hidden="true"].astryx-table-filter__spacer')];
    });
  })()`), ['Name', 'Status', 'Team', 'Joined', 'Score', 'ID'].map((label, index) =>
    [label, true, true, true, true, index < 5, index === 5]),
  'each real editor is below its own heading inside the native th; the unfiltered ID reserves a spacer');
  assert.deepEqual(exceptions, []);
});
// Table-closure-21: existing compact numeric grid and header-icon controls.
scenario('numeric grid and keyboard filters', async ({send, evaluate, waitFor, exceptions}) => {
  const grid = `document.getElementById('quarterly-table')`;
  await waitFor(`${grid}?.tBodies[0]?.rows.length === 5`);
  assert.deepEqual(await evaluate(`[...${grid}.tHead.rows[0].cells].map(cell => cell.textContent)`),
    ['Metric', 'Q1', 'Q2', 'Q3', 'Q4']);
  assert.deepEqual(await evaluate(`[...${grid}.tBodies[0].rows].map(row => [...row.cells].map(cell => cell.textContent))`), [
    ['Revenue', '$1.2M', '$1.4M', '$1.3M', '$1.8M'],
    ['Users', '12,400', '14,200', '15,800', '18,100'],
    ['Retention', '82%', '85%', '84%', '88%'],
    ['NPS', '42', '45', '48', '51'],
    ['CSAT', '4.2', '4.3', '4.5', '4.6'],
  ], 'all pinned numeric values remain in row/quarter order');
  assert.equal(await evaluate(`[...${grid}.tBodies[0].rows].every(row =>
    [...row.cells].slice(1).every(cell => getComputedStyle(cell).textAlign === 'end'))`), true,
  'every numeric body cell uses logical end alignment');

  const filters = `document.getElementById('filtering-popover')`;
  await waitFor(`${filters}?.querySelector('thead button')`);
  assert.deepEqual(await evaluate(`[...${filters}.querySelectorAll('thead th')].map(cell => {
    const trigger = cell.querySelector('button');
    return trigger ? [trigger.getAttribute('aria-label'), !!trigger.querySelector('svg'),
      trigger.textContent.trim(), trigger.getAttribute('aria-haspopup')] : null;
  })`), ['Name', 'Status', 'Team', 'Joined', 'Score'].map(label =>
    [`Filter ${label}`, true, '', 'dialog']).concat([null]),
  'icons live in keyed headers, have accessible names and no visible button text; ID has no filter');
  const trigger = `${filters}.querySelector('button[aria-label="Filter Name"]')`;
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  await send('Page.bringToFront');
  await evaluate(`${trigger}.focus()`);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13,
      ...(type === 'keyDown' && {text: '\r'})});
  }
  await waitFor(`${trigger}.getAttribute('aria-expanded') === 'true' && ${panel}.matches(':popover-open')`);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  }
  await waitFor(`${trigger}.getAttribute('aria-expanded') === 'false' && !${panel}.matches(':popover-open')`);
  assert.deepEqual(exceptions, []);
});
// Exercise the named product recipe through commands as well as the automatic
// observation path covered by use_table_infinite_scroll.
scenario('manual infinite-scroll batches', async ({evaluate, waitFor, exceptions}) => {
  const table = `document.getElementById('infinite-scroll-products')`;
  const viewport = `${table}.closest('.astryx-table-scroll-wrapper')`;
  const command = `${viewport}.querySelector('.astryx-table-infinite-scroll__command')`;
  await waitFor(`${table}?.tBodies[0].rows.length === 4 && !!${command}`);
  const firstRows = await evaluate(`[...${table}.tBodies[0].rows].map(row => row.textContent)`);
  assert.deepEqual(firstRows, ['Product 1', 'Product 2', 'Product 3', 'Product 4']);
  for (const count of [8, 12, 16, 20]) {
    await evaluate(`${command}.click()`);
    await waitFor(`${table}.tBodies[0].rows.length === ${count}`);
    await waitFor(count === 20 ? `!${command}` : `${command} && !${command}.hasAttribute('aria-busy')`);
    assert.deepEqual(await evaluate(`[...${table}.tBodies[0].rows].map(row => row.textContent)`),
      Array.from({length: count}, (_, index) => `Product ${index + 1}`),
      'one command appends exactly one caller-owned batch without replacing earlier products');
  }
  assert.equal(await evaluate(`${viewport}.querySelector('.astryx-table-infinite-scroll__sentinel')`), null,
    'completion removes automatic and manual loading affordances');
  assert.deepEqual(exceptions, []);
});
scenario('responsive widths, native scrolling and sort glyphs', async ({send, evaluate, waitFor, exceptions}) => {
  // The terminal proportional column has no splitter but still participates
  // in responsive layout. Run before any controlled resize freezes its width.
  const resize = `document.getElementById('column-resize-rtl')`;
  const resizeCell = key => `${resize}.querySelector('[data-column-key="${key}"]')`;
  const columnWidth = key => evaluate(`${resizeCell(key)}.getBoundingClientRect().width`);
  const close = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1, `${actual} ≈ ${expected}`);
  await waitFor(`${resize}?.querySelector('table')?.style.getPropertyValue('--_table-resize-table-width')`);
  const originalWidth = await evaluate(`${resize}.getBoundingClientRect().width`);
  const initialName = await columnWidth('name');
  const initialEmail = await columnWidth('email');
  const initialRole = await columnWidth('role');
  assert.ok(originalWidth > 460, 'fixture has room above all proportional floors');
  close(initialName, 160);
  close(initialEmail, 2 * initialRole);
  assert.equal(await evaluate(`${resizeCell('role')}.querySelector('[role=separator]')`), null);
  assert.equal(await evaluate(`${resize}.querySelector('output').textContent.trim()`), '');
  await evaluate(`${resize}.style.width = '${originalWidth - 60}px'`);
  await waitFor(`Math.abs(${resizeCell('role')}.getBoundingClientRect().width - ${initialRole - 20}) < 1`);
  close(await columnWidth('name'), initialName);
  close(await columnWidth('email'), initialEmail - 40);
  close(await columnWidth('role'), initialRole - 20);
  close(await evaluate(`${resize}.querySelector('table').getBoundingClientRect().width`), originalWidth - 60);
  assert.equal(await evaluate(`${resize}.querySelector('output').textContent.trim()`), '',
    'responsive flex is not a caller width commit');
  await evaluate(`${resize}.style.removeProperty('width')`);
  await waitFor(`Math.abs(${resizeCell('role')}.getBoundingClientRect().width - ${initialRole}) < 1`);

  const viewport = `document.getElementById('quarterly-table').closest('.astryx-table-scroll-wrapper')`;
  await waitFor(`document.getElementById('quarterly-table') && ${viewport}.tabIndex === 0`);
  assert.deepEqual(await evaluate(`(() => {
    const table = document.getElementById('quarterly-table');
    return [table.tHead.parentElement === table, table.tBodies[0].parentElement === table,
      [...table.rows].every(row => ['THEAD', 'TBODY'].includes(row.parentElement.tagName)),
      [...table.tHead.rows[0].cells].every(cell => cell.tagName === 'TH' && cell.scope === 'col'),
      [...table.tBodies[0].rows].every(row => [...row.cells].every(cell => cell.tagName === 'TD'))];
  })()`), [true, true, true, true, true]);
  await send('Page.bringToFront');
  await evaluate(`${viewport}.focus(); ${viewport}.scrollLeft = 0`);
  await waitFor(`document.activeElement === ${viewport}`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39});
  await waitFor(`${viewport}.scrollLeft > 0`);
  // Removing overflow removes the sequential stop, not focus already in the viewport.
  await evaluate(`document.getElementById('quarterly-table').parentElement.parentElement.parentElement.style.maxWidth = '1000px'`);
  await waitFor(`${viewport}.scrollWidth <= ${viewport}.clientWidth && ${viewport}.tabIndex === -1`);
  assert.equal(await evaluate(`document.activeElement === ${viewport}`), true);

  const sort = `document.querySelector('#table-multi-sort-orders table thead tr').cells[1].querySelector('button')`;
  await waitFor(`!!document.querySelector('#table-multi-sort-orders table')`);
  const glyph = () => evaluate(`${sort}.querySelector('.astryx-table-sort__icon').innerHTML`);
  // The pointer scenario leaves Total descending and Customer unsorted.
  // Cycle Total back to none so this scenario has the same seed as a new mount.
  const total = `document.querySelector('#table-multi-sort-orders table thead tr').cells[2].querySelector('button')`;
  await evaluate(`${total}.click()`);
  await waitFor(`document.getElementById('table-order-sort').textContent === 'Sorted by: none'`);
  assert.equal(await evaluate(`${sort}.closest('th').hasAttribute('aria-sort')`), false);
  const initialGlyph = await glyph();
  assert.ok(initialGlyph.includes('<svg'), 'unsorted control has a glyph');
  await evaluate(`${sort}.click()`);
  await waitFor(`${sort}.closest('th').getAttribute('aria-sort') === 'ascending'`);
  const ascendingGlyph = await glyph();
  assert.ok(ascendingGlyph.includes('<svg'), 'ascending control has a glyph');
  await evaluate(`${sort}.click()`);
  await waitFor(`${sort}.closest('th').getAttribute('aria-sort') === 'descending'`);
  const descendingGlyph = await glyph();
  assert.ok(descendingGlyph.includes('<svg'), 'descending control has a glyph');
  assert.notEqual(ascendingGlyph, descendingGlyph, 'direction changes the rendered glyph');
  assert.deepEqual(exceptions, []);
});

await withTarget(async context => {
  const {send} = context;
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  // Install before the one navigation so products stay at their initial batch
  // until the manual-loading scenario, even when other scenarios scroll past.
  await send('Page.addScriptToEvaluateOnNewDocument', {source: 'window.IntersectionObserver = undefined;'});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  for (const {name, run} of scenarios) {
    const started = performance.now();
    console.log(`Table closure: ${name}`);
    try {
      await run(context);
    } catch (error) {
      throw new Error(`Table closure scenario failed: ${name}`, {cause: error});
    }
    console.log(`Table closure: ${name} passed (${Math.round(performance.now() - started)}ms)`);
  }
});
