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
  async function verifyInteractiveSingleDate() {
    const showcase = "document.querySelector('#calendar-examples > .astryx-calendar')";
    const singleGrid = `${showcase}.querySelector('[role=grid]')`;
    const singleDay = iso => `${singleGrid}.querySelector('button[data-date="${iso}"]')`;
    const selectedDates = `${singleGrid}.querySelectorAll('[aria-selected="true"] button')`;
    const expectSelection = async (iso, label) => {
      await waitFor(`${selectedDates}.length === 1 && ${selectedDates}[0].dataset.date === '${iso}'`);
      assert.equal(await evaluate(`${singleDay(iso)}.getAttribute('aria-label')`), label);
    };

    await expectSelection('2026-04-15', 'Wednesday, April 15, 2026, selected');
    // Exercise an actual pointer activation, not just a DOM .click().
    await evaluate(`${singleDay('2026-04-18')}.scrollIntoView({block: 'center'})`);
    const {x, y} = await evaluate(`(() => {
      const rect = ${singleDay('2026-04-18')}.getBoundingClientRect();
      return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', x, y, button: 'left', clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', x, y, button: 'left', clickCount: 1});
    await expectSelection('2026-04-18', 'Saturday, April 18, 2026, selected');
    assert.equal(await evaluate(`${singleDay('2026-04-15')}.closest('td').getAttribute('aria-selected')`), 'false');

    await evaluate(`${showcase}.querySelector('[aria-label="Next month"]').click()`);
    await waitFor(`${singleGrid}.querySelector('button[data-date="2026-05-01"][data-day]')`);
    assert.equal(await evaluate(`${selectedDates}.length`), 0);
    await evaluate(`${showcase}.querySelector('[aria-label="Previous month"]').click()`);
    await expectSelection('2026-04-18', 'Saturday, April 18, 2026, selected');

    await send('Page.bringToFront');
    await waitFor('document.hasFocus()');
    await evaluate(`${singleDay('2026-04-19')}.focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
    }
    await expectSelection('2026-04-19', 'Sunday, April 19, 2026, selected');
    assert.equal(await evaluate(`document.activeElement === ${singleDay('2026-04-19')}`), true);
    assert.equal(await evaluate(`${singleDay('2026-04-18')}.getAttribute('aria-label')`), 'Saturday, April 18, 2026');
  }
  await verifyInteractiveSingleDate();
  assert.deepEqual(exceptions, []);
  console.log('Calendar closure: controlled empty, callback-only selection, external set/clear, pointer/Space single selection and navigation retention passed');
});
