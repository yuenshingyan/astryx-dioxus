import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const table = `document.getElementById('table-row-index-tracks')`;
  await waitFor(`${table}?.tBodies[0]?.rows.length === 5`);
  assert.deepEqual(await evaluate(`(() => {
    const table = ${table};
    const heading = table.tHead.rows[0].cells[0];
    const rows = [...table.tBodies[0].rows];
    return {
      heading: [heading.tagName, heading.scope, heading.textContent.trim(),
        getComputedStyle(heading).textAlign],
      tracks: rows.map(row => [row.cells[0].textContent.trim(), row.cells[1].textContent.trim()]),
      rightAligned: rows.every(row => {
        const cell = row.cells[0];
        const style = getComputedStyle(cell);
        const number = cell.firstElementChild.getBoundingClientRect();
        const gap = cell.getBoundingClientRect().right - number.right;
        return Math.abs(gap - parseFloat(style.paddingRight) - parseFloat(style.borderRightWidth)) < 1;
      }),
      numericStyle: rows.every(row => {
        const style = getComputedStyle(row.cells[0].firstElementChild);
        return style.fontFamily.includes('monospace') && style.fontVariantNumeric === 'tabular-nums';
      }),
    };
  })()`), {
    heading: ['TH', 'col', '#', 'end'],
    tracks: [['1', 'Nightfall'], ['2', 'Ember'], ['3', 'Tidal'], ['4', 'Cinder'], ['5', 'Halcyon']],
    rightAligned: true,
    numericStyle: true,
  });
  assert.deepEqual(exceptions, []);
  console.log('useTableRowIndex: leading native column, numbered tracks, and end-aligned monospace paint passed');
});
