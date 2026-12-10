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

  async function verifyNamedSingleExample() {
    const single = "document.querySelector('#calendar-single')";
    const date = iso => `${single}.querySelector('button[data-date="${iso}"]')`;
    assert.equal(await evaluate(`${single}.querySelectorAll('[role=grid]').length`), 1);
    assert.ok(await evaluate(`${single}.textContent.includes('Selected: 2026-01-15')`));
    assert.equal(await evaluate(`${date('2026-01-01')}.tabIndex`), 0);
    assert.equal(await evaluate(`${date('2026-01-15')}.getAttribute('aria-label')`), 'Thursday, January 15, 2026, selected');
    await evaluate(`${date('2026-01-16')}.click()`);
    await waitFor(`${single}.textContent.includes('Selected: 2026-01-16')`);
    assert.equal(await evaluate(`${date('2026-01-15')}.closest('td').getAttribute('aria-selected')`), 'false');
    await evaluate(`${single}.querySelector('[aria-label="Next month"]').click()`);
    await waitFor(`${single}.textContent.includes('February 2026')`);
    assert.ok(await evaluate(`${single}.textContent.includes('Selected: 2026-01-16')`));
    await evaluate(`${single}.querySelector('[aria-label="Previous month"]').click()`);
    await waitFor(`${date('2026-01-16')}?.closest('td').getAttribute('aria-selected') === 'true'`);
  }

  async function verifyHotelBookingRange() {
    const hotel = "document.querySelector('#calendar-hotel-booking')";
    const date = day => `${hotel}.querySelector('button[data-date="2026-06-${String(day).padStart(2, '0')}"]')`;
    const summary = text => waitFor(`${hotel}.textContent.includes(${JSON.stringify(text)})`);
    const disabledDates = () => evaluate(`Array.from(${hotel}.querySelectorAll('button[data-date]:disabled'), b => Number(b.dataset.date.slice(-2)))`);
    const baseline = [1, 2, 3, 4, 8, 15, 22, 26, 27, 28, 29, 30];
    await waitFor(`${hotel}?.querySelector('table')`);
    assert.deepEqual(await disabledDates(), baseline);
    assert.deepEqual(await evaluate(`Array.from(${hotel}.querySelector('tbody').rows, r => r.cells.length)`), [7, 7, 7, 7, 7]);
    assert.equal(await evaluate(`${hotel}.querySelectorAll('button[data-date]').length`), 30);
    await summary('Pick a check-in date');
    await evaluate(`${date(4)}.click(); ${date(8)}.click()`);
    await summary('Pick a check-in date');
    assert.equal(await evaluate(`${hotel}.querySelectorAll('[aria-pressed="true"]').length`), 0);
    await evaluate(`${date(5)}.click()`);
    await summary('Check-in: Jun 5 (pick check-out)');
    assert.equal(await evaluate(`${date(12)}.disabled`), false); // Seven nights, inclusive span eight.
    assert.equal(await evaluate(`${date(13)}.disabled`), true);
    await evaluate(`${date(13)}.click()`);
    await summary('Check-in: Jun 5 (pick check-out)');
    await evaluate(`${date(12)}.click()`);
    await summary('Booked: Jun 5 – Jun 12');
    assert.deepEqual(await disabledDates(), baseline); // Completed booking releases the anchor.
    assert.deepEqual(await evaluate(`Array.from(${hotel}.querySelectorAll('[aria-pressed="true"]'), b => b.dataset.date)`), ['2026-06-05', '2026-06-12']);
    await evaluate(`${date(25)}.click()`);
    await summary('Check-in: Jun 25 (pick check-out)');
    await evaluate(`${date(24)}.click()`); // Earlier date restarts check-in rather than committing.
    await summary('Check-in: Jun 24 (pick check-out)');
    await evaluate(`${date(24)}.click()`); // Same-day selection stays an anchor.
    await summary('Check-in: Jun 24 (pick check-out)');
    await evaluate(`Array.from(${hotel}.querySelectorAll('button')).find(b => b.textContent.trim() === 'Reset').click()`);
    await summary('Pick a check-in date');
    assert.deepEqual(await disabledDates(), baseline);
    assert.equal(await evaluate(`${hotel}.querySelectorAll('[aria-pressed="true"]').length`), 0);
    assert.equal(await evaluate(`Array.from(${hotel}.querySelectorAll('button')).some(b => b.textContent.trim() === 'Reset')`), false);
  }
  await verifyNamedSingleExample();
  await verifyHotelBookingRange();
  assert.deepEqual(exceptions, []);
  console.log('Calendar closure: controlled empty, callback-only selection, external set/clear, pointer/Space single selection, named Single, Hotel season/max-stay/Mondays/reset and navigation retention passed');
});
