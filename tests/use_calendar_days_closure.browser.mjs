// Host-boundary tests run with Node, without a server or Chrome. These do not
// replace the Wasm/showcase suite or claim real alternate-calendar conversion.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import test from 'node:test';

const source = await readFile(new URL('../src/utils/use_calendar_days.js', import.meta.url));
const {intlWeekdayNames, temporalMonth, temporalDay} = await import(
  `data:text/javascript;base64,${source.toString('base64')}`
);

test('pinned_docs_have_no_inline_examples_but_do_have_associated_template_metadata', async () => {
  // Exact pinned blobs, not a hand-authored reconstruction of the docs.
  const fixtures = [
    ['useCalendarDays.doc.mjs', '795b3634f107115b4d2d10e63a8275a58a100501'],
    ['useCalendarDaysHookUsage.doc.mjs', 'ad867862a414f798b96a3ef8b59ed9f4969009fd'],
  ];
  const modules = [];
  for (const [file, blob] of fixtures) {
    const url = new URL(`./fixtures/use-calendar-days-closure/${file}`, import.meta.url);
    const bytes = await readFile(url);
    const actual = createHash('sha1').update(`blob ${bytes.length}\0`).update(bytes).digest('hex');
    assert.equal(actual, blob, 'fixture must match upstream 476a3153417dbf75c565f7df05b0784e94ddd59e');
    modules.push(await import(url.href));
  }
  const [{docs}, {doc}] = modules;
  assert.equal(Object.hasOwn(docs, 'examples'), false);
  assert.match(docs.usage.description, /compact availability grid or a mini calendar/);
  assert.match(docs.usage.description, /rendering, selection, keyboard navigation.*caller/);
  assert.ok(docs.usage.bestPractices.some(item => !item.guidance &&
    item.description.includes('use Calendar')));
  // Requirement 06's absence claim conflicts with this pinned association.
  assert.equal(doc.exampleFor, 'useCalendarDays');
  assert.equal(doc.name, 'useCalendarDays — Month Grid');
});

test('weekday_host_uses_short_when_every_name_fits_and_narrow_otherwise', () => {
  const names = (locale, weekday) => {
    const format = new Intl.DateTimeFormat(locale, {weekday, timeZone: 'UTC', calendar: 'gregory'});
    return Array.from({length: 7}, (_, i) => format.format(Date.UTC(1970, 0, 4 + i)));
  };
  const segmenter = new Intl.Segmenter(undefined, {granularity: 'grapheme'});
  for (const [locale, fits] of [['en', true], ['sw', false]]) {
    const short = names(locale, 'short');
    assert.equal(short.every(name => [...segmenter.segment(name)].length <= 4), fits);
    assert.deepEqual(intlWeekdayNames(`${locale}-u-ca-hebrew`).split('\n'),
      names(locale, fits ? 'short' : 'narrow'));
  }
  assert.equal(intlWeekdayNames('not_a_locale'), '');
});

test('temporal_host_distinguishes_missing_support_from_invalid_supported_fields', () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'Temporal');
  try {
    Object.defineProperty(globalThis, 'Temporal', {configurable: true, writable: true, value: undefined});
    assert.deepEqual([...temporalMonth('coptic', 1739, 13)], []);
    const calls = [];
    class BoundaryDate {
      constructor(year, month, day, calendar) {
        calls.push(['construct', year, month, day, calendar]);
        if (calendar === 'unsupported') throw new RangeError('unsupported calendar');
        this.day = 30;
      }
      with(fields) {
        calls.push(['with', fields]);
        if (fields.month === 0) throw new RangeError('invalid month');
        return {daysInMonth: 6, withCalendar(calendar) {
          assert.equal(calendar, 'iso8601');
          return {year: 2023, month: 9, day: 6};
        }};
      }
    }
    globalThis.Temporal = {PlainDate: BoundaryDate};
    assert.deepEqual([...temporalMonth('coptic', 1739, 13)], [2023, 9, 6, 6]);
    assert.ok(calls.some(call => call[0] === 'with' &&
      call[1].year === 1739 && call[1].month === 13 && call[1].day === 1));
    assert.equal(temporalDay('coptic', 2023, 9, 5), 30);
    assert.deepEqual(calls.at(-1), ['construct', 2023, 9, 5, 'coptic']);
    assert.throws(() => temporalMonth('coptic', 1739, 0), /invalid month/);
    assert.deepEqual([...temporalMonth('unsupported', 2026, 1)], []);
    assert.deepEqual([...temporalMonth('unsupported', 2026, 1)], []);
    assert.equal(calls.filter(call => call[0] === 'construct' && call[4] === 'unsupported').length, 1);
    // Loading a new Temporal implementation must re-probe calendar support.
    globalThis.Temporal = {PlainDate: class extends BoundaryDate {
      constructor(...args) { super(...args.slice(0, 3), 'coptic'); }
    }};
    assert.deepEqual([...temporalMonth('unsupported', 1739, 13)], [2023, 9, 6, 6]);
  } finally {
    if (original) Object.defineProperty(globalThis, 'Temporal', original);
    else delete globalThis.Temporal;
  }
});
