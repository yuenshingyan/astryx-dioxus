import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.SHOWCASE_URL;
assert.ok(url,'SHOWCASE_URL is required for the compiled sticky-column example.');
await withTarget(async ({browser, send, evaluate, waitFor, exceptions}) => {
  console.log(`useTableStickyColumns showcase engine: ${browser.Browser}`);
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 900, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url});

  const example = `document.getElementById('sticky-columns-example')`;
  const table = `document.getElementById('table-sticky-columns')`;
  const port = `${table}.closest('.astryx-table-scroll-wrapper')`;
  const header = `${table}.tHead.rows[0]`;
  const body = `${table}.tBodies[0].rows[0]`;
  const pins = row => `Array.from(${row}.cells, cell => cell.getAttribute('data-astryx-table-pin'))`;
  const clickMode = label => evaluate(`Array.from(${example}.parentElement.querySelectorAll('button')).find(button => button.textContent === ${JSON.stringify(label)}).click()`);
  const awaitPins = async expected => {
    await waitFor(`${table} && JSON.stringify(${pins(header)}) === ${JSON.stringify(JSON.stringify(expected))}`);
    assert.deepEqual(await evaluate(`Array.from(${table}.rows, row => ${pins('row')})`),
      Array(await evaluate(`${table}.rows.length`)).fill(expected));
  };
  const offsetsAccumulate = () => evaluate(`(() => {
    const cells = Array.from(${header}.cells);
    return Array.from(${table}.rows).every(row => Array.from(row.cells).every((cell, i) => {
      const side = cell.getAttribute('data-astryx-table-pin');
      if (!side) return getComputedStyle(cell).position !== 'sticky';
      const start = side === 'start';
      const neighbors = start ? cells.slice(0, i) : cells.slice(i + 1);
      const inset = getComputedStyle(cell)[start ? 'insetInlineStart' : 'insetInlineEnd'];
      return Math.abs(parseFloat(inset) - neighbors.reduce((sum, neighbor) => sum + neighbor.getBoundingClientRect().width, 0)) < 0.5;
    }));
  })()`);
  const defaultPins = ['start', null, null, null, null, null, 'end'];
  await awaitPins(defaultPins);
  await waitFor(`${port}.hasAttribute('data-scrollable-inline')`);
  assert.equal(await offsetsAccumulate(), true);

  const shadow = i => `getComputedStyle(${header}.cells[${i}], '::after')`;
  const shadows = `[${shadow(0)}.opacity, ${shadow(6)}.opacity]`;
  const edgesMatch = rtl => `(() => {
    const port = ${port}.getBoundingClientRect();
    return [${header}, ${body}].every(row => {
      const start = row.cells[0].getBoundingClientRect();
      const end = row.cells[6].getBoundingClientRect();
      return ${rtl
        ? 'Math.abs(start.right - port.right) < 1.5 && Math.abs(end.left - port.left) < 1.5'
        : 'Math.abs(start.left - port.left) < 1.5 && Math.abs(end.right - port.right) < 1.5'};
    });
  })()`;
  for (const rtl of [false, true]) {
    await evaluate(`${example}.dir = '${rtl ? 'rtl' : 'ltr'}'; ${port}.scrollLeft = 0`);
    await waitFor(`${shadow(0)}.backgroundImage.startsWith('linear-gradient(to ${rtl ? 'left' : 'right'}') && ${shadow(0)}.opacity === '0' && ${shadow(6)}.opacity === '1'`);
    assert.deepEqual(await evaluate(shadows), ['0', '1']);
    const centerBefore = await evaluate(`${body}.cells[3].getBoundingClientRect().left`);
    await evaluate(`${port}.scrollLeft = ${rtl ? -180 : 180}`);
    await waitFor(`${shadow(0)}.opacity === '1' && ${shadow(6)}.opacity === '1'`);
    assert.equal(await evaluate(edgesMatch(rtl)), true);
    assert.ok(Math.abs(await evaluate(`${body}.cells[3].getBoundingClientRect().left`) - centerBefore) > 150);
    assert.deepEqual(await evaluate(`[getComputedStyle(${header}.cells[0]).zIndex, getComputedStyle(${body}.cells[0]).zIndex]`), ['3', '1']);
    await evaluate(`${port}.scrollLeft = ${rtl ? '-1' : '1'} * ${port}.scrollWidth`);
    await waitFor(`${shadow(0)}.opacity === '1' && ${shadow(6)}.opacity === '0'`);
  }

  await evaluate(`${example}.dir = 'ltr'; ${example}.style.width = '900px'; ${port}.scrollLeft = 0`);
  await clickMode('Pin start only');
  await awaitPins(['start', 'start', 'start', null, null, null, null]);
  assert.equal(await offsetsAccumulate(), true);
  assert.equal(await evaluate(`${shadow(0)}.content`), 'none');
  await evaluate(`${port}.scrollLeft = 200`);
  await waitFor(`${shadow(2)}.opacity === '1'`);

  // Changing one track's width can change every cumulative offset without
  // changing the viewport width. Check the measured offsets after relayout.
  const oldInset = await evaluate(`getComputedStyle(${body}.cells[1]).insetInlineStart`);
  await evaluate(`${header}.cells[0].style.width = '210px'`);
  await waitFor(`getComputedStyle(${body}.cells[1]).insetInlineStart !== ${JSON.stringify(oldInset)}`);
  assert.equal(await offsetsAccumulate(), true);

  await clickMode('Pin end only');
  await awaitPins([null, null, null, null, 'end', 'end', 'end']);
  assert.equal(await offsetsAccumulate(), true);
  assert.equal(await evaluate(`${shadow(6)}.content`), 'none');
  await evaluate(`${port}.scrollLeft = 0`);
  await waitFor(`${shadow(4)}.opacity === '1'`);

  // Sparse, reverse-ordered keys delimit contiguous runs, not individual cells.
  for (const rtl of [false, true]) {
    await evaluate(`${example}.dir = '${rtl ? 'rtl' : 'ltr'}'`);
    for (const [mode, expected, seam] of [
      ['Pin start only', ['start', 'start', 'start', null, null, null, null], 2],
      ['Pin end only', [null, null, null, null, 'end', 'end', 'end'], 4],
    ]) {
      await clickMode(mode);
      await awaitPins(expected);
      await evaluate(`${port}.scrollLeft = ${rtl ? -200 : 200}`);
      await waitFor(`${shadow(seam)}.opacity === '1'`);
      assert.equal(await offsetsAccumulate(), true);
      assert.equal(await evaluate(`(() => {
        const viewport = ${port}.getBoundingClientRect();
        return Array.from(${table}.rows).every(row => Array.from(row.cells).every(cell => {
          const side = cell.getAttribute('data-astryx-table-pin');
          if (!side) return true;
          const rect = cell.getBoundingClientRect();
          const isLeft = (side === 'start') !== ${rtl};
          const inset = parseFloat(getComputedStyle(cell)[side === 'start' ? 'insetInlineStart' : 'insetInlineEnd']);
          return Math.abs(isLeft ? rect.left - viewport.left - inset : viewport.right - rect.right - inset) < 1.5;
        }));
      })()`), true, `${mode}: all pinned cells align with logical edge (${rtl ? 'RTL' : 'LTR'})`);
      assert.deepEqual(await evaluate(`[${shadow(seam)}.width, ${shadow(seam)}.pointerEvents]`), ['6px', 'none']);
      assert.equal(await evaluate(`${table}.querySelectorAll('thead [data-astryx-table-pin-seam]').length`), 1);
    }
  }

  await clickMode('Clear pins');
  await awaitPins(Array(7).fill(null));
  assert.equal(await offsetsAccumulate(), true);
  assert.equal(await evaluate(`${table}.querySelector('[data-astryx-table-pin-seam], [style*="--_table-sticky-inset"]')`), null);
  await evaluate(`${example}.dir = 'ltr'`);
  await clickMode('Pin both edges');
  await awaitPins(defaultPins);
  await evaluate(`${example}.style.maxWidth = 'none'; ${example}.style.width = '1800px'`);
  await waitFor(`!${port}.hasAttribute('data-scrollable-inline')`);
  assert.equal(await evaluate(`getComputedStyle(${header}.cells[0]).position`), 'static');
  assert.equal(await evaluate(`${shadow(0)}.content`), 'none');
  assert.deepEqual(exceptions, []);
  console.log('useTableStickyColumns showcase: all-row contiguous runs, LTR/RTL offsets/edges, live resize, scroll shadows, no-op and no-overflow passed');
});
