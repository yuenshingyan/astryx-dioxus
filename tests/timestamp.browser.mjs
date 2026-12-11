import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

function readOnlyActionCount(card) {
  return `${card}.querySelectorAll('button, dl[data-actions], .astryx-timestamp-details__action').length`;
}

// Compile the exact Runtime.evaluate expression without needing Chromium.
function verifyReadOnlyActionExpression() {
  const countActions = new Function('card', `return ${readOnlyActionCount('card')};`);
  for (const count of [0, 1, 3]) {
    assert.equal(countActions({querySelectorAll(selector) {
      assert.equal(selector, 'button, dl[data-actions], .astryx-timestamp-details__action');
      return {length: count};
    }}), count, 'read-only assertion counts buttons, action lists and action gutters');
  }
}

// Exercise the same bridge without Chromium or a showcase build.
async function verifyFormatter() {
  verifyReadOnlyActionExpression();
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

    // Timestamp:17: reproduce all three Tooltip time zones template entry lists.
    // Two viewer zones ensure Local is not accidentally hard-coded to Origin.
    for (const [viewer, localDateTime, localFull, localMachine, localZone] of [
      ['America/Los_Angeles', 'Feb 19, 2026, 9:00 AM PST',
        'February 19, 2026 at 9:00:00 AM PST', '2026-02-19 09:00:00', 'Pacific Standard Time'],
      ['Asia/Tokyo', 'Feb 20, 2026, 2:00 AM GMT+9',
        'February 20, 2026 at 2:00:00 AM GMT+9', '2026-02-20 02:00:00', 'Japan Standard Time'],
    ]) {
      process.env.TZ = viewer;
      const patterns = await bridge([
        config('relative', null, {entries: [
          ['Local', null, 'date_time', false], ['UTC', 'UTC', 'date_time', false],
        ]}),
        config('date_time', null, {entries: [
          ['Local', null, 'date_time', false],
          ['Origin', 'America/Los_Angeles', 'date_time', false],
        ]}),
        config('date_time', null, {entries: [
          [null, null, 'full', false], ['ISO', null, 'system_date_time', false],
        ]}),
      ]);
      assert.deepEqual(patterns.map(display => display[3].map(([label, zone, value, copyable]) =>
        [label, zone, value.replace(/[\u00a0\u202f]/g, ' '), copyable])), [
        [['Local', localZone, localDateTime, false],
          ['UTC', 'Coordinated Universal Time', 'Feb 19, 2026, 5:00 PM UTC', false]],
        [['Local', localZone, localDateTime, false],
          ['Origin', 'Pacific Standard Time', 'Feb 19, 2026, 9:00 AM PST', false]],
        [[null, localZone, localFull, false], ['ISO', localZone, localMachine, false]],
      ], `Tooltip time zones template rows under ${viewer}`);
    }
    process.env.TZ = 'America/Los_Angeles';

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

    // Timestamp:15: the six ages in the pinned Relative template, with each
    // default hover row naming the underlying instant rather than its age.
    now = Date.parse('2026-12-01T12:00:00Z');
    const recencyCases = [
      [5, 'now'], [120, '2 minutes ago'], [3600, '1 hour ago'],
      [86400, 'yesterday'], [259200, '3 days ago'], [90 * 86400, '3 months ago'],
    ];
    const recencies = await bridge(recencyCases.map(([age]) => {
      const request = config('relative');
      request[0] = now - age * 1000;
      return request;
    }));
    assert.deepEqual(recencies.map(([effective, text]) => [effective, text]),
      recencyCases.map(([, text]) => ['relative', text]));
    recencies.forEach(([, , accessible, rows], index) => {
      const date = new Date(now - recencyCases[index][0] * 1000);
      const full = zoneStyle => new Intl.DateTimeFormat('en-US', {
        year: 'numeric', month: 'long', day: 'numeric', hour: 'numeric',
        minute: '2-digit', second: '2-digit', timeZoneName: zoneStyle,
        timeZone: 'America/Los_Angeles',
      }).format(date);
      assert.equal(accessible, full('long'));
      assert.equal(rows.length, 1);
      assert.equal(rows[0][2], full('short'));
      assert.equal(rows[0][3], true);
    });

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
  // Pin the mount clock for exact recency assertions; this does not supply
  // reference pixels or claim appearance parity with upstream.
  await send('Page.addScriptToEvaluateOnNewDocument', {source:
    "Date.now = () => Date.parse('2026-12-01T12:00:00Z');"});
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

  const colors = "Array.from(document.querySelectorAll('#timestamp-colors time'))";
  await waitFor(`${colors}.length === 4 && ${colors}.every(node => node.textContent.includes('9:00'))`);
  assert.deepEqual(await evaluate(`${colors}.map(node => node.closest('[data-color]').dataset.color)`),
    ['primary', 'secondary', 'disabled', 'accent'], 'metadata active must not become an API color');
  assert.ok(await evaluate(`${colors}.every(node => node.dataset.format === 'date_time' &&
    node.dateTime === '2026-02-19T17:00:00Z' &&
    node.textContent.replace(/[\\u00a0\\u202f]/g, ' ') === 'Feb 19, 2026, 9:00 AM')`));
  const formats = "Array.from(document.querySelectorAll('#timestamp-formats time'))";
  await waitFor(`${formats}.length === 8 && ${formats}[3].textContent.includes('9:00') &&
    ${formats}[4].textContent.includes('9:00') && ${formats}[6].textContent === '2026-02-19 09:00:00' &&
    ${formats}[7].textContent === '09:00:00'`);
  assert.deepEqual(await evaluate(`${formats}.map(node => [node.dataset.format,
    node.textContent.replace(/[\\u00a0\\u202f]/g, ' '), node.closest('[data-type]').dataset.type])`), [
    ['date', 'Feb 19, 2026', 'supporting'],
    ['date_long', 'February 19, 2026', 'supporting'],
    ['date_weekday', 'Thu, Feb 19, 2026', 'supporting'],
    ['date_time', 'Feb 19, 2026, 9:00 AM', 'supporting'],
    ['time', '9:00 AM', 'supporting'],
    ['system_date', '2026-02-19', 'code'],
    ['system_date_time', '2026-02-19 09:00:00', 'code'],
    ['system_time', '09:00:00', 'code'],
  ]);
  const zoned = "Array.from(document.querySelectorAll('#timestamp-timezone time'))";
  await waitFor(`${zoned}.length === 4 && ${zoned}[0].textContent.includes('PST') &&
    ${zoned}[1].textContent.includes('PST') && ${zoned}[2].textContent === '2026-02-19 09:00:00' &&
    ${zoned}[3].textContent === '09:00:00'`);
  assert.deepEqual(await evaluate(`${zoned}.map(node => node.textContent.replace(/[\\u00a0\\u202f]/g, ' '))`),
    ['Feb 19, 2026, 9:00 AM PST', '9:00 AM PST', '2026-02-19 09:00:00', '09:00:00']);
  assert.ok(await evaluate(`[...${formats}, ...${zoned}].every(node =>
    node.dateTime === '2026-02-19T17:00:00Z' &&
    node.closest('[data-color]').dataset.color === 'primary')`));
  const recencies = "Array.from(document.querySelectorAll('#timestamp-relative time'))";
  await waitFor(`${recencies}.length === 6 && ${recencies}.every(node => node.dataset.format === 'relative')`);
  assert.deepEqual(await evaluate(`${recencies}.map(node => node.textContent)`),
    ['now', '2 minutes ago', '1 hour ago', 'yesterday', '3 days ago', '3 months ago']);
  assert.deepEqual(await evaluate(`${recencies}.map(node =>
    (Date.now() - Date.parse(node.dateTime)) / 1000)`), [5, 120, 3600, 86400, 259200, 7776000]);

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
  assert.equal(await evaluate(`${relativeCard}.querySelector('dl dd > span').textContent.replace(/[\\u00a0\\u202f]/g, ' ')`),
    'December 1, 2026 at 3:59:55 AM PST', 'hover shows full date, not relative recency');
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

  // Timestamp:17: open every named pattern and compare actual rendered rows.
  const tooltipTimes = "Array.from(document.querySelectorAll('#timestamp-tooltip-timezones time'))";
  await waitFor(`${tooltipTimes}.length === 3 && ${tooltipTimes}[0].dataset.format === 'relative' &&
    ${tooltipTimes}.slice(1).every(node => node.textContent.includes('9:00'))`);
  assert.ok(await evaluate(`${tooltipTimes}.every(node =>
    node.dateTime === '2026-02-19T17:00:00Z' && node.tabIndex === 0 &&
    node.closest('[data-color]').dataset.color === 'primary')`));
  const expectedRows = [
    [['Local', 'Feb 19, 2026, 9:00 AM PST'], ['UTC', 'Feb 19, 2026, 5:00 PM UTC']],
    [['Local', 'Feb 19, 2026, 9:00 AM PST'], ['Origin', 'Feb 19, 2026, 9:00 AM PST']],
    [['Pacific Standard Time', 'February 19, 2026 at 9:00:00 AM PST'], ['ISO', '2026-02-19 09:00:00']],
  ];
  for (let index = 0; index < expectedRows.length; index++) {
    const trigger = `${tooltipTimes}[${index}]`;
    const card = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
    await evaluate(`${trigger}.scrollIntoView({block: 'center'}); ${trigger}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`));
    await waitFor(`${card}?.matches(':popover-open')`);
    assert.deepEqual(await evaluate(`Array.from(${card}.querySelectorAll('dl > div'), row => [
      row.querySelector('dt').textContent,
      row.querySelector('dd > span').textContent.replace(/[\\u00a0\\u202f]/g, ' '),
    ])`), expectedRows[index]);
    assert.equal(await evaluate(readOnlyActionCount(card)), 0,
      'template rows are read-only without action gutter');
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape'});
    await waitFor(`${card} === null`);
  }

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
