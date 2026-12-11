import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

// Exercise the same bridge without Chromium or a showcase build.
async function verifyFormatter() {
  const source = await readFile(new URL('../src/timestamp/timestamp.js', import.meta.url), 'utf8');
  const AsyncFunction = (async () => {}).constructor;
  const format = new AsyncFunction('dioxus', 'Date', 'console', 'setTimeout', 'clearTimeout', source);
  const previousZone = process.env.TZ;
  process.env.TZ = 'America/Los_Angeles';
  try {
    const ms = Date.parse('2026-02-19T17:00:00Z');
    const config = (format, zone = null, options = {}) => [
      ms, format, zone, options.threshold ?? 604800, options.showZone ?? false,
      options.live ?? false, options.tooltip ?? true, 'en-US', options.entries ?? [],
    ];
    let clockReads = 0;
    let now = ms + 3600_000;
    class TestDate extends Date {
      static now() { clockReads++; return now; }
    }
    const warnings = [];
    const outputs = [];
    const timers = new Map();
    let nextTimer = 0;
    const scheduledDelays = [];
    const bridge = async configs => {
      outputs.length = 0;
      const requests = configs.map((cfg, i) => [i, cfg]);
      requests.push(false);
      await format({recv: async () => requests.shift(), send: msg => outputs.push(msg)},
        TestDate, {warn: msg => warnings.push(msg)},
        (callback, delay) => {
          scheduledDelays.push(delay);
          timers.set(++nextTimer, {callback, delay});
          return nextTimer;
        },
        id => timers.delete(id));
      return outputs.map(([, display]) => display);
    };
    const absolute = await bridge([
      config('date_time', 'America/New_York', {showZone: true}),
      config('system_date_time', 'Asia/Kathmandu', {showZone: true}),
      config('system_time', 'local', {showZone: true}),
      config('system_time', 'not-a-zone'), config('system_time', 'not-a-zone'),
      config('unix_seconds', 'also-not-a-zone'),
    ]);
    assert.match(absolute[0][1], /12:00\sPM EST$/);
    assert.equal(absolute[1][1], '2026-02-19 22:45:00');
    assert.deepEqual(absolute.slice(2, 5).map(display => display[1]), Array(3).fill('09:00:00'));
    assert.equal(absolute[5][1], '1771520400');
    assert.equal(clockReads, 0);
    assert.equal(warnings.length, 1);

    const [[, , , rows], [, , , localRow]] = await bridge([
      config('date', 'Asia/Tokyo', {entries: [
        [null, null, 'system_date_time', true],
        [null, 'local', 'system_date_time', false],
        ['Epoch', 'America/New_York', 'unix_seconds', true],
      ]}),
      config('date', 'Asia/Tokyo', {entries: [['Local', 'local', 'time', false]]}),
    ]);
    assert.deepEqual(rows.map(([label, , value, copyable]) => [label, value, copyable]), [
      ['Japan Standard Time', '2026-02-20 02:00:00', true],
      ['Pacific Standard Time', '2026-02-19 09:00:00', false],
      ['Epoch', '1771520400', true],
    ]);
    assert.match(localRow[0][2], /9:00\sAM PST$/);

    const [relative, short, outside] = await bridge([
      config('auto', 'Asia/Tokyo'), config('relative_short', null, {tooltip: false}),
      config('auto', 'Asia/Tokyo', {threshold: 3599}),
    ]);
    assert.equal(relative[0], 'relative');
    assert.equal(relative[1], '1 hour ago');
    assert.match(relative[2], /Pacific Standard Time$/);
    assert.equal(relative[3].length, 1);
    assert.match(relative[3][0][2], /PST$/);
    assert.equal(relative[3][0][3], true);
    assert.equal(short[1], '1h ago');
    assert.deepEqual(short[3], []);
    assert.equal(outside[0], 'date_time');
    assert.deepEqual(outside[3], []);

    // Timestamp:01: assert every public format's post-hydration output.
    now = ms + 3600_000;
    const formatCases = [
      ['relative', 'relative', '1 hour ago'],
      ['relative_short', 'relative_short', '1h ago'],
      ['auto', 'relative', '1 hour ago'],
      ['date', 'date', 'Feb 19, 2026'],
      ['date_long', 'date_long', 'February 19, 2026'],
      ['date_weekday', 'date_weekday', 'Thu, Feb 19, 2026'],
      ['date_time', 'date_time', 'Feb 19, 2026, 5:00 PM'],
      ['time', 'time', '5:00 PM'],
      ['system_date', 'system_date', '2026-02-19'],
      ['system_date_time', 'system_date_time', '2026-02-19 17:00:00'],
      ['system_time', 'system_time', '17:00:00'],
      ['unix_seconds', 'unix_seconds', '1771520400'],
    ];
    const everyFormat = await bridge(formatCases.map(([name]) => config(name, 'UTC')));
    const normalizeSpace = text => text.replace(/[\u00a0\u202f]/g, ' ');
    assert.deepEqual(everyFormat.map(([effective, text]) => [effective, normalizeSpace(text)]),
      formatCases.map(([, effective, text]) => [effective, text]));

    // Timestamp:09–10: every tooltip vocabulary member formats its own row,
    // in order, independently of the absolute trigger's date-only format.
    const tooltipCases = [
      ['full', 'February 19, 2026 at 5:00:00 PM UTC'],
      ...formatCases.slice(3).map(([name, , text]) => [name,
        text + (name === 'date_time' || name === 'time' ? ' UTC' : '')]),
    ];
    const [tooltipMatrix] = await bridge([config('date', 'UTC', {entries:
      tooltipCases.map(([name], index) => [name, null, name, index % 2 === 0]),
    })]);
    assert.deepEqual(tooltipMatrix[3].map(([label, zone, value, copyable]) =>
      [label, zone, normalizeSpace(value), copyable]),
    tooltipCases.map(([name, text], index) =>
      [name, 'Coordinated Universal Time', text, index % 2 === 0]));
    for (const name of ['relative', 'relative_short']) {
      const [defaultCard] = await bridge([config(name, 'Asia/Tokyo')]);
      assert.deepEqual(defaultCard[3].map(([label, zone, value, copyable]) =>
        [label, zone, normalizeSpace(value), copyable]), [
        [null, 'Pacific Standard Time', 'February 19, 2026 at 9:00:00 AM PST', true],
      ], `${name}: default full row follows viewer, not pinned trigger`);
    }

    // Timestamp:04: equality is relative, one second outside is absolute,
    // symmetrically for past/future and for caller-provided thresholds.
    for (const threshold of [604800, 3600, 0]) {
      for (const direction of [-1, 1]) {
        for (const age of new Set([Math.max(0, threshold - 1), threshold, threshold + 1])) {
          now = ms + direction * age * 1000;
          const [display] = await bridge([config('auto', 'UTC', {threshold})]);
          assert.equal(display[0], age <= threshold ? 'relative' : 'date_time',
            `threshold=${threshold}, signed age=${direction * age}`);
          if (age > threshold) assert.equal(normalizeSpace(display[1]), 'Feb 19, 2026, 5:00 PM');
        }
      }
    }
    // Exercise the config helper's default separately from explicit overrides.
    for (const age of [604800, 604801]) {
      now = ms + age * 1000;
      const [display] = await bridge([config('auto', 'UTC')]);
      assert.equal(display[0], age === 604800 ? 'relative' : 'date_time');
    }

    // Timestamp:05: the zone suffix is opt-in and only changes localized
    // date_time/time; machine-readable formats and date-only shapes stay bare.
    const absoluteFormats = formatCases.slice(3).map(([name]) => name);
    const noZone = await bridge(absoluteFormats.map(name => config(name, 'America/New_York')));
    const withZone = await bridge(absoluteFormats.map(name =>
      config(name, 'America/New_York', {showZone: true})));
    absoluteFormats.forEach((name, index) => {
      assert.equal(withZone[index][1], noZone[index][1] +
        (name === 'date_time' || name === 'time' ? ' EST' : ''), name);
    });
    const entries = [['Detail', 'UTC', 'full', false]];
    for (const name of ['relative', 'relative_short', 'auto', 'date_time']) {
      const [enabled, disabled] = await bridge([
        config(name, null, {entries}), config(name, null, {entries, tooltip: false}),
      ]);
      assert.equal(enabled[3].length, 1, `${name}: tooltip default enabled`);
      assert.deepEqual(disabled[3], [], `${name}: tooltip opt-out suppresses configured rows`);
    }
    scheduledDelays.length = 0;
    await bridge(['relative', 'relative_short', 'auto'].map(name => config(name)));
    assert.deepEqual(scheduledDelays, [], 'isLive defaults false for every clock-dependent format');

    // Timestamp:06 (client portion): omitted/local follow the viewer; named
    // zones stay pinned across two host zones, including arbitrary IANA IDs.
    const zoneCases = [
      ['Australia/Eucla', '2026-02-20 01:45:00'],
      ['Australia/Lord_Howe', '2026-02-20 04:00:00'],
      ['Pacific/Chatham', '2026-02-20 06:45:00'],
      ['Antarctica/Troll', '2026-02-19 17:00:00'],
    ];
    for (const [viewer, localText] of [
      ['America/Los_Angeles', '2026-02-19 09:00:00'],
      ['Asia/Tokyo', '2026-02-20 02:00:00'],
    ]) {
      process.env.TZ = viewer;
      const displays = await bridge([
        config('system_date_time'), config('system_date_time', 'local'),
        ...zoneCases.map(([zone]) => config('system_date_time', zone)),
        config('unix_seconds', viewer), config('unix_seconds', 'UTC'),
      ]);
      assert.deepEqual(displays.map(display => display[1]), [
        localText, localText, ...zoneCases.map(([, text]) => text), '1771520400', '1771520400',
      ]);
    }
    process.env.TZ = 'America/Los_Angeles';
    const warningsBefore = warnings.length;
    for (let invocation = 0; invocation < 2; invocation++) {
      const [fallback] = await bridge([config('system_date_time', 'Timestamp/Unknown-closure-05')]);
      assert.equal(fallback[1], '2026-02-19 09:00:00');
    }
    assert.equal(warnings.length - warningsBefore, 1, 'unknown ID warns once across bridge instances');

    // Timestamp:07: every absolute branch, even with details/live requested,
    // avoids the clock and timers. Unix seconds ignores invalid zone IDs too.
    clockReads = 0;
    scheduledDelays.length = 0;
    await bridge(absoluteFormats.map(name => config(name, 'Asia/Kathmandu', {
      live: true, entries, showZone: true,
    })));
    assert.equal(clockReads, 0, 'all absolute formats and their detail rows avoid Date.now');
    assert.deepEqual(scheduledDelays, [], 'absolute formats never schedule live refresh');
    const beforeUnixWarnings = warnings.length;
    const [unix] = await bridge([config('unix_seconds', 'Timestamp/Ignored-invalid-zone')]);
    assert.equal(unix[1], '1771520400');
    assert.equal(warnings.length, beforeUnixWarnings, 'bare unix seconds never resolves a zone');
    now = ms + 2 * 86400_000;
    for (const name of ['relative', 'relative_short', 'auto']) {
      clockReads = 0;
      await bridge([config(name)]);
      assert.equal(clockReads, 1, `${name}: client bridge reads now`);
      scheduledDelays.length = 0;
      await bridge([config(name, null, {live: true})]);
      assert.deepEqual(scheduledDelays, [300000], `${name}: live enables refresh`);
      assert.equal(timers.size, 0, `${name}: disposal cancels refresh`);
    }

    now = ms + 9_000;
    let requestCount = 0;
    outputs.length = 0;
    await format({
      recv: async () => {
        if (requestCount++ === 0) return [0, config('relative', null, {live: true})];
        if (requestCount === 2) {
          assert.equal(timers.size, 1);
          const [id, {callback, delay}] = timers.entries().next().value;
          assert.equal(delay, 1000);
          timers.delete(id);
          now += delay;
          callback();
          return [1, config('date')];
        }
        return false;
      },
      send: msg => outputs.push(msg),
    }, TestDate, console,
    (callback, delay) => { timers.set(++nextTimer, {callback, delay}); return nextTimer; },
    id => timers.delete(id));
    assert.deepEqual(outputs.map(([revision, [, text]]) => [revision, text]), [
      [0, 'now'], [0, '10 seconds ago'], [1, 'Feb 19, 2026'],
    ]);
    assert.equal(timers.size, 0);
    await bridge([config('relative', null, {live: true})]);
    assert.equal(timers.size, 0, 'disposing a live formatter cancels its timer');
    console.log('Timestamp formatter: clock, live cleanup, zones, thresholds and row values passed');
  } finally {
    if (previousZone === undefined) delete process.env.TZ;
    else process.env.TZ = previousZone;
  }
}

await verifyFormatter();

if (!process.argv.includes('--formatter-only')) await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setTimezoneOverride', {timezoneId: 'America/Los_Angeles'});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8245'});
  // withTarget creates a tab but does not activate it. Native focus events
  // (and Escape delivery) require the document to own browser focus.
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const times = "Array.from(document.querySelectorAll('#timestamp-examples time'))";
  await waitFor(`${times}.length === 4`);
  assert.deepEqual(await evaluate(`${times}.map(node => node.textContent)`), ['2026-03-25 12:00:00', '2026-03-25', '12:00:00', '1774440000']);
  assert.ok(await evaluate(`${times}.every(node => node.dateTime === '2026-03-25T12:00:00Z' && !node.hasAttribute('tabindex'))`));
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('section[id^="timestamp-"]:not(#timestamp-examples) > h2'), node => node.textContent)`), [
    'Timestamp', 'Timestamp — Auto', 'Timestamp — Colors', 'Timestamp — Formats',
    'Timestamp — Relative', 'Timestamp — Timezone', 'Timestamp — Tooltip time zones',
  ]);

  // Pinned template contracts, not visual-parity assertions.
  const showcase = "document.querySelector('#timestamp-showcase time')";
  await waitFor(`${showcase}?.dataset.format === 'date_time'`);
  assert.equal(await evaluate(`${showcase}.dateTime`), '2026-03-25T12:00:00Z');
  assert.equal(await evaluate(`${showcase}.textContent.replace(/[\\u00a0\\u202f]/g, ' ')`),
    'Mar 25, 2026, 5:00 AM');
  assert.equal(await evaluate(`${showcase}.closest('[data-color]').dataset.color`), 'primary');
  const auto = "Array.from(document.querySelectorAll('#timestamp-auto time'))";
  await waitFor(`${auto}.length === 5 && ${auto}.slice(0, 3).every(node => node.dataset.format === 'relative')`);
  assert.deepEqual(await evaluate(`${auto}.map(node => node.dataset.format)`),
    ['relative', 'relative', 'relative', 'date_time', 'date_time']);
  assert.deepEqual(await evaluate(`${auto}.slice(3).map(node => node.dateTime)`),
    ['2025-01-15T09:30:00Z', '2024-06-01T14:00:00Z']);
  assert.deepEqual(await evaluate(`${auto}.slice(3).map(node => node.textContent.replace(/[\\u00a0\\u202f]/g, ' '))`),
    ['Jan 15, 2025, 1:30 AM', 'Jun 1, 2024, 7:00 AM']);
  assert.ok(await evaluate(`${auto}.every(node => node.closest('[data-color]').dataset.color === 'primary')`));

  const relative = "document.querySelector('#timestamp-relative time')";
  const relativeCard = `document.getElementById(${relative}.getAttribute('aria-controls'))`;
  await waitFor(`${relative}?.dataset.format === 'relative' && ${relative}.tabIndex === 0`);
  await waitFor(`!!document.querySelector('#timestamp-relative .astryx-hover-card')`);
  await evaluate(`${relative}.scrollIntoView({block: 'center'})`);
  const hoverPoint = await evaluate(`(() => {
    const rect = ${relative}.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...hoverPoint});
  await waitFor(`${relativeCard}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${relativeCard}.querySelectorAll('dl dd').length`), 1,
    'pointer hover opens the default single-row card');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await waitFor(`${relativeCard} === null`);
  await evaluate(`${relative}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${relative}`), 'relative timestamp receives focus');
  await waitFor(`${relativeCard}?.matches(':popover-open')`);
  assert.ok(await evaluate(`${relative}.getAttribute('aria-label').includes('Pacific')`));
  assert.ok(await evaluate(`!${relative}.hasAttribute('aria-haspopup') && !${relative}.hasAttribute('aria-expanded')`));
  await evaluate(`Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {
    writeText: async value => { window.timestampCopied = value; },
  }})`);
  assert.equal(await evaluate(`${relativeCard}.querySelectorAll('dl dd').length`), 1);
  assert.equal(await evaluate(`${relativeCard}.querySelectorAll('dl[data-actions] button').length`), 1);
  assert.equal(await evaluate(`${relativeCard}.querySelectorAll('.astryx-timestamp-details__action').length`), 1);
  const copied = await evaluate(`${relativeCard}.querySelector('dl dd > span').textContent`);
  await evaluate(`${relativeCard}.querySelector('dl button').click()`);
  await waitFor('window.timestampCopied !== undefined');
  assert.equal(await evaluate('window.timestampCopied'), copied);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape'});
  await waitFor(`${relativeCard} === null && document.activeElement === ${relative}`);

  const configured = "document.querySelectorAll('#timestamp-tooltip-timezones time')[1]";
  const configuredCard = `document.getElementById(${configured}.getAttribute('aria-controls'))`;
  await evaluate(`${configured}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${configured}`), 'configured timestamp receives focus');
  await waitFor(`${configuredCard}?.matches(':popover-open')`);
  assert.deepEqual(await evaluate(`Array.from(${configuredCard}.querySelectorAll('dt'), row => row.textContent)`), ['Local', 'Origin']);
  assert.equal(await evaluate(`${configuredCard}.querySelectorAll('dl button, dl[data-actions]').length`), 0);
  await send('Emulation.setTimezoneOverride', {timezoneId: 'Asia/Tokyo'});
  assert.equal(await evaluate(`${times}[0].textContent`), '2026-03-25 12:00:00');
  assert.deepEqual(exceptions, []);
  console.log('Timestamp: absolute UTC formats, native datetime and no extra tab stop passed');
});
