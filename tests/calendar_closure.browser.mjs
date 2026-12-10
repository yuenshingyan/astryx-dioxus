import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8289'});
  const root = "document.querySelector('#calendar-controlled-empty')";
  const grid = `${root}.querySelector('[role=grid]')`;
  const selected = `${grid}.querySelectorAll('[aria-selected="true"]')`;
  const day = n => `${grid}.querySelector('button[data-date="2026-04-${n}"]')`;
  // Navigation resolves before the showcase necessarily mounts. Poll without
  // dereferencing the fixture until it exists; later assertions require the grid.
  await waitFor(`${root}?.querySelector('[role=grid]')`);
  assert.equal(await evaluate(`${root}.querySelectorAll('[role=grid]').length`), 1);
  assert.equal(await evaluate(`${selected}.length`), 0);
  assert.equal(await evaluate(`${grid}.tBodies[0].rows.length`), 6);
  assert.equal(await evaluate(`${grid}.querySelectorAll('th').length`), 7);

  // A callback must not silently turn controlled None into internal selection.
  await evaluate(`${day(16)}.click()`);
  await waitFor(`${root}.querySelector('output').textContent === '2026-04-16'`);
  assert.equal(await evaluate(`${selected}.length`), 0);
  await evaluate(`${root}.querySelectorAll(':scope > button')[0].click()`);
  await waitFor(`${day(20)}.closest('td').getAttribute('aria-selected') === 'true'`);
  assert.equal(await evaluate(`${selected}.length`), 1);
  assert.equal(await evaluate(`${day(20)}.getAttribute('aria-label')`), 'Monday, April 20, 2026, selected');
  await evaluate(`${day(21)}.click()`);
  await waitFor(`${root}.querySelector('output').textContent === '2026-04-21'`);
  assert.equal(await evaluate(`${day(20)}.closest('td').getAttribute('aria-selected')`), 'true');
  assert.equal(await evaluate(`${day(21)}.closest('td').getAttribute('aria-selected')`), 'false');

  // Internal month navigation does not alter the caller's selection.
  await evaluate(`${root}.querySelector('[aria-label="Next month"]').click()`);
  await waitFor(`${grid}.querySelector('button[data-date="2026-05-01"][data-day]')`);
  assert.equal(await evaluate(`${selected}.length`), 0);
  await evaluate(`${root}.querySelector('[aria-label="Previous month"]').click()`);
  await waitFor(`${day(20)}.closest('td').getAttribute('aria-selected') === 'true'`);
  await evaluate(`${root}.querySelectorAll(':scope > button')[1].click()`);
  await waitFor(`${selected}.length === 0`);
  assert.equal(await evaluate(`${grid}.querySelectorAll('button[aria-label$=", selected"]').length`), 0);
  assert.deepEqual(exceptions, []);
  console.log('Calendar closure: controlled empty, callback-only selection, external set/clear and navigation retention passed');
});
