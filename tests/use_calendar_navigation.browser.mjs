import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/utils/use_calendar_navigation.js', import.meta.url));
const bridgeUrl = `data:text/javascript;base64,${bridge.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const url = new URL(process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8289');
  url.searchParams.set('calendar-navigation-probes', '1');
  await send('Page.navigate', {url: url.href});
  const pager = "document.querySelector('#use-calendar-navigation-month-pager')";
  const grid = `${pager}.querySelector('table')`;
  const label = `${pager}.querySelector('#calendar-month-pager-label')`;
  const control = name => `${pager}.querySelector('button[aria-label="${name} month"]')`;
  const day = iso => `${grid}.querySelector('button[data-date="${iso}"]:enabled')`;
  const expectFocus = (iso, monthLabel) => waitFor(
    `document.activeElement === ${day(iso)} && ${label}.textContent.trim() === ${JSON.stringify(monthLabel)}`,
  );
  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };

  await waitFor(`${pager}?.querySelector('table')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${label}.textContent.trim()`), 'June 2026');
  assert.equal(await evaluate(`${grid}.getAttribute('aria-labelledby')`), 'calendar-month-pager-label');
  assert.equal(await evaluate(`${grid}.tBodies[0].rows.length`), 5);
  assert.equal(await evaluate(`getComputedStyle(${grid}).tableLayout`), 'fixed');
  assert.deepEqual(await evaluate(`(() => {
    const filler = ${grid}.querySelector('button[data-date="2026-05-31"]');
    return [filler.disabled, filler.getAttribute('aria-hidden'), filler.tabIndex];
  })()`), [true, 'true', -1]);
  assert.equal(await evaluate(`${day('2026-06-30')}.getAttribute('aria-label')`), 'June 2026 30');

  for (const [name, monthLabel, lastDay] of [
    ['Previous', 'May 2026', '2026-05-31'],
    ['Next', 'June 2026', '2026-06-30'],
  ]) {
    await evaluate(`${control(name)}.focus(); ${control(name)}.click()`);
    await waitFor(`${day(lastDay)} && ${label}.textContent.trim() === ${JSON.stringify(monthLabel)}`);
    assert.equal(await evaluate(`document.activeElement === ${control(name)}`), true,
      `${name} updates the header and grid without moving focus to a day`);
  }
  await evaluate(`${day('2026-06-29')}.focus()`);
  await key('ArrowRight', 39);
  await expectFocus('2026-06-30', 'June 2026');
  await key('ArrowRight', 39);
  await expectFocus('2026-07-01', 'July 2026');
  await key('ArrowLeft', 37);
  await expectFocus('2026-06-30', 'June 2026');
  await key('ArrowDown', 40);
  await expectFocus('2026-07-07', 'July 2026');
  await key('ArrowUp', 38);
  await expectFocus('2026-06-30', 'June 2026');
  await evaluate(`${grid}.dir = 'rtl'`);
  await key('ArrowLeft', 37);
  await expectFocus('2026-07-01', 'July 2026');

  // Returning to July via the pager must not re-focus the previously served day.
  await evaluate(`${control('Previous')}.focus(); ${control('Previous')}.click()`);
  await waitFor(`${day('2026-06-30')}`);
  await evaluate(`${control('Next')}.focus(); ${control('Next')}.click()`);
  await waitFor(`${day('2026-07-01')}`);
  assert.equal(await evaluate(`document.activeElement === ${control('Next')}`), true);

  const probes = '#calendar-navigation-browser-probes';
  await waitFor(`document.querySelectorAll('${probes} output[data-probe]').length === 3`);
  const {views, supported, labels} = await evaluate(`(() => {
    const views = Object.fromEntries([...document.querySelectorAll('${probes} output')].map(node => [
      node.dataset.probe, [node.dataset.baseMonth, node.dataset.visibleMonths,
        node.dataset.calendarMonths, node.textContent.trim()],
    ]));
    const hasTemporal = calendar => {
      try {
        new globalThis.Temporal.PlainDate(2000, 1, 1, calendar);
        return true;
      } catch { return false; }
    };
    const labelsFor = (calendar, midpoints) => midpoints.map(iso => new Intl.DateTimeFormat('en', {
      calendar, month: 'long', year: 'numeric', timeZone: 'UTC',
    }).format(new Date(iso + 'T00:00:00Z'))).join(' – ');
    return {views, supported: {persian: hasTemporal('persian'), hebrew: hasTemporal('hebrew')}, labels: {
      persian: labelsFor('persian', ['2024-04-04', '2024-05-05']),
      hebrew: labelsFor('hebrew', ['2024-09-18', '2024-10-18']),
    }};
  })()`);
  // The hook reads the provider's French locale, but neither its Buddhist
  // calendar nor the Hebrew calendar embedded in the locale overrides the default.
  assert.deepEqual(views.default, ['2026-06-01', '2026-06-01', '2026-06', 'Juin 2026']);
  assert.deepEqual(views.persian, supported.persian
    ? ['2024-03-20', '2024-03-20,2024-04-20', '1403-01,1403-02', labels.persian]
    : ['2024-03-01', '2024-03-01,2024-04-01', '2024-03,2024-04', 'March 2024 – April 2024']);
  assert.deepEqual(views.hebrew, supported.hebrew
    ? ['2024-09-04', '2024-09-04,2024-10-03', '5784-13,5785-01', labels.hebrew]
    : ['2024-09-01', '2024-09-01,2024-10-01', '2024-09,2024-10', 'September 2024 – October 2024']);

  const host = await evaluate(`(async () => {
    const {intlMonthLabel, localToday, temporalStepMonth} = await import(${JSON.stringify(bridgeUrl)});
    const format = (calendar, locale, year, month, day) => new Intl.DateTimeFormat(locale, {
      calendar, month: 'long', year: 'numeric', timeZone: 'UTC',
    }).format(Date.UTC(year, month - 1, day));
    const alternate = {};
    for (const [calendar, iso] of Object.entries({hebrew: [2024, 9, 19], persian: [2024, 3, 25]})) {
      try { new globalThis.Temporal.PlainDate(...iso, calendar); } catch { continue; }
      alternate[calendar] = [-1, 0, 1].map(step => Array.from(temporalStepMonth(calendar, ...iso, step)));
    }
    const today = new Date();
    const local = [today.getFullYear(), today.getMonth() + 1, today.getDate()]
      .map((part, i) => String(part).padStart(i === 0 ? 4 : 2, '0')).join('-');
    const aligned = ['buddhist', 'roc', 'japanese'].map(calendar => [
      intlMonthLabel(calendar, 'en', 1989, 1, 16),
      format(calendar, 'en', 1989, 1, 16),
    ]);
    return {alternate, local, today: localToday(), aligned,
      french: intlMonthLabel('gregory', 'fr', 2026, 6, 16),
      gregorianOverHebrew: intlMonthLabel('iso8601', 'en-u-ca-hebrew', 2026, 6, 16)};
  })()`);
  assert.equal(host.today, host.local);
  assert.equal(host.french, 'Juin 2026');
  assert.equal(host.gregorianOverHebrew, 'June 2026');
  for (const [actual, expected] of host.aligned) assert.equal(actual, expected);
  for (const [calendar, expected] of Object.entries({
    hebrew: [[2024, 8, 5, 5784, 12, 30], [2024, 9, 4, 5784, 13, 29], [2024, 10, 3, 5785, 1, 30]],
    persian: [[2024, 2, 20, 1402, 12, 29], [2024, 3, 20, 1403, 1, 31], [2024, 4, 20, 1403, 2, 31]],
  })) {
    if (host.alternate[calendar]) assert.deepEqual(host.alternate[calendar], expected, calendar);
    else console.log(`Temporal does not support ${calendar} in this browser; skipped that host check`);
  }
  assert.deepEqual(exceptions, []);
  console.log('useCalendarNavigation Month Pager and date host adapters verified');
});
