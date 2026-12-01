import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/utils/use_calendar_days.js', import.meta.url));
const bridgeUrl = `data:text/javascript;base64,${bridge.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8289'});
  const example = "document.querySelector('#use-calendar-days-month-grid')";
  const table = `${example}.querySelector('table')`;
  const option = value => `${example}.querySelector('[role=radio][data-value="${value}"]')`;
  const state = () => evaluate(`(() => {
    const table = ${table};
    const [first] = table.tBodies[0].rows;
    const inside = table.querySelector('td[data-date="2026-12-01"]');
    const outside = first.cells[0];
    return {
      names: Array.from(table.tHead.rows[0].cells, th => th.textContent.trim()),
      columnScopes: Array.from(table.tHead.rows[0].cells, th => th.scope),
      rowSizes: Array.from(table.tBodies[0].rows, row => row.cells.length),
      caption: table.caption.textContent.trim(),
      first: [outside.dataset.date, outside.textContent.trim(), outside.dataset.outside],
      decemberFirst: [inside.cellIndex, inside.textContent.trim(), inside.hasAttribute('data-outside')],
      distinctColor: getComputedStyle(outside.firstElementChild).color !== getComputedStyle(inside.firstElementChild).color,
      pickerMarkup: !!table.querySelector('[tabindex], [aria-selected], button') || table.hasAttribute('role'),
      layout: getComputedStyle(table).tableLayout,
    };
  })()`);
  await waitFor(`${example}?.querySelector('table')`);
  const initial = await state();
  assert.deepEqual(initial, {
    names: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
    columnScopes: Array(7).fill('col'),
    rowSizes: [7, 7, 7, 7, 7],
    caption: 'December 2026',
    first: ['2026-11-29', '29', 'true'],
    decemberFirst: [2, '1', false],
    distinctColor: true,
    pickerMarkup: false,
    layout: 'fixed',
  });
  assert.equal(await evaluate(`${option(0)}.getAttribute('aria-checked')`), 'true');
  await evaluate(`${option(1)}.click()`);
  await waitFor(`${option(1)}.getAttribute('aria-checked') === 'true'`);
  assert.deepEqual(await state(), {
    ...initial,
    names: ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'],
    first: ['2026-11-30', '30', 'true'],
    decemberFirst: [1, '1', false],
  });
  await evaluate(`${option(0)}.click()`);
  await waitFor(`${option(0)}.getAttribute('aria-checked') === 'true'`);
  assert.deepEqual(await state(), initial);

  const host = await evaluate(`(async () => {
    const {intlWeekdayNames, temporalMonth, temporalDay} = await import(${JSON.stringify(bridgeUrl)});
    const alternate = {};
    const PlainDate = globalThis.Temporal?.PlainDate;
    for (const calendar of ['hebrew', 'coptic', 'ethiopic']) {
      const iso = calendar === 'hebrew' ? [2024, 9, 4] : [2023, 9, 6];
      let date;
      try { date = new PlainDate(...iso, calendar); } catch {}
      alternate[calendar] = date
        ? [Array.from(temporalMonth(calendar, date.year, 13)), temporalDay(calendar, ...iso),
            temporalDay(calendar, ...(calendar === 'hebrew' ? [2024, 10, 2] : [2023, 9, 5]))]
        : Array.from(temporalMonth(calendar, 2026, 2));
    }
    const narrow = new Intl.DateTimeFormat('sw', {weekday: 'narrow', timeZone: 'UTC'});
    return {
      alternate,
      unknown: Array.from(temporalMonth('no-such-calendar', 2026, 1)),
      narrowNames: intlWeekdayNames('sw-u-ca-hebrew').split('\\n'),
      expectedNarrow: Array.from({length: 7}, (_, i) => narrow.format(Date.UTC(1970, 0, 4 + i))),
    };
  })()`);
  for (const [calendar, expected] of Object.entries({
    hebrew: [[2024, 9, 4, 29], 1, 29],
    coptic: [[2023, 9, 6, 6], 1, 30],
    ethiopic: [[2023, 9, 6, 6], 1, 30],
  })) {
    if (host.alternate[calendar].length === 0) {
      console.log(`Temporal does not support ${calendar} in this browser; fallback bridge checked only`);
    } else {
      assert.deepEqual(host.alternate[calendar], expected, calendar);
    }
  }
  assert.deepEqual(host.unknown, []);
  assert.deepEqual(host.narrowNames, host.expectedNarrow);
  assert.deepEqual(exceptions, []);
  console.log('useCalendarDays Month Grid and browser host adapters verified');
});
