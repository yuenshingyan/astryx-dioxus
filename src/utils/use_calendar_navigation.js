// Host date services for the Calendar navigation hook. Rust owns pager state.
const capitalLanguages = new Set(['es', 'fr', 'it', 'nl', 'pl', 'ru', 'uk']);
const monthFormatters = new Map();

export function temporalStepMonth(calendar, year, month, day, delta) {
  const current = new globalThis.Temporal.PlainDate(year, month, day, calendar).with({day: 1});
  const first = delta === 0 ? current : current.add({months: delta});
  const iso = first.withCalendar('iso8601');
  return Int32Array.of(iso.year, iso.month, iso.day, first.year, first.month, first.daysInMonth);
}

export function intlMonthLabel(calendar, locale, year, month, day) {
  const date = new Date(0);
  date.setUTCFullYear(year, month - 1, day);
  const key = `${locale}|${calendar}`;
  if (!monthFormatters.has(key)) {
    monthFormatters.set(key, new Intl.DateTimeFormat(locale, {
      calendar: calendar === 'iso8601' ? 'gregory' : calendar,
      month: 'long', year: 'numeric', timeZone: 'UTC',
    }));
  }
  const label = monthFormatters.get(key).format(date);
  if (!capitalLanguages.has(new Intl.Locale(locale).language)) return label;
  const first = String.fromCodePoint(label.codePointAt(0));
  return first.toLocaleUpperCase(locale) + label.slice(first.length);
}

export function localToday() {
  const today = new Date();
  const pad = (field, length) => String(field).padStart(length, '0');
  return `${pad(today.getFullYear(), 4)}-${pad(today.getMonth() + 1, 2)}-${pad(today.getDate(), 2)}`;
}
