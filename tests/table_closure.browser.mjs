import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral evidence only: this suite does not claim pinned visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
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
