// Browser host services for the Calendar day-grid hook. Layout stays in Rust.
const supported = new WeakMap();

function supportsCalendar(PlainDate, calendar) {
  let calendars = supported.get(PlainDate);
  if (!calendars) {
    calendars = new Map();
    supported.set(PlainDate, calendars);
  }
  if (!calendars.has(calendar)) {
    try {
      new PlainDate(2000, 1, 1, calendar);
      calendars.set(calendar, true);
    } catch {
      calendars.set(calendar, false);
    }
  }
  return calendars.get(calendar);
}

// An empty array means the host cannot show this calendar. Invalid month
// requests on a supported calendar throw instead of silently changing calendars.
export function temporalMonth(calendar, year, month) {
  const PlainDate = globalThis.Temporal?.PlainDate;
  if (typeof PlainDate !== 'function' || !supportsCalendar(PlainDate, calendar)) {
    return new Int32Array();
  }
  const first = new PlainDate(2000, 1, 1, calendar).with({year, month, day: 1});
  const iso = first.withCalendar('iso8601');
  return Int32Array.of(iso.year, iso.month, iso.day, first.daysInMonth);
}

export function temporalDay(calendar, year, month, day) {
  return new globalThis.Temporal.PlainDate(year, month, day, calendar).day;
}

export function intlWeekdayNames(locale) {
  try {
    const {baseName, language} = new Intl.Locale(locale);
    const formatter = weekday => new Intl.DateTimeFormat(baseName, {
      weekday, timeZone: 'UTC', calendar: 'gregory',
    });
    const names = format => Array.from({length: 7}, (_, i) =>
      format.format(Date.UTC(1970, 0, 4 + i)));
    const abbreviated = formatter('short');
    if (new Intl.Locale(abbreviated.resolvedOptions().locale).language !== language) return '';
    const segmenter = typeof Intl.Segmenter === 'function'
      ? new Intl.Segmenter(undefined, {granularity: 'grapheme'}) : null;
    const short = names(abbreviated);
    const fits = short.every(name => [...(segmenter?.segment(name) ?? name)].length <= 4);
    return (fits ? short : names(formatter('narrow'))).join('\n');
  } catch {
    return '';
  }
}
