import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/utils/use_calendar_navigation.js', import.meta.url));
const bridgeUrl = `data:text/javascript;base64,${bridge.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8289'});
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

  await evaluate(`${control('Previous')}.click()`);
  await waitFor(`${day('2026-05-31')}`);
  await evaluate(`${control('Next')}.click()`);
  await waitFor(`${day('2026-06-30')}`);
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
