let locale = await dioxus.recv();
try {
  new Intl.DateTimeFormat(locale);
} catch {
  locale = 'en-US';
}
const date = hour => new Date(Date.UTC(2000, 0, 1, hour, 30, 5));
const formatter = (tag, hourCycle, seconds) => new Intl.DateTimeFormat(tag, {
  timeZone: 'UTC', hour: hourCycle === 'h12' ? 'numeric' : '2-digit',
  hourCycle, minute: '2-digit', second: seconds ? '2-digit' : undefined,
});
const natural = new Intl.DateTimeFormat(locale, {hour: 'numeric', timeZone: 'UTC'});
const isTwelveHour = ['h11', 'h12'].includes(natural.resolvedOptions().hourCycle)
  || natural.formatToParts(date(14)).some(part => part.type === 'dayPeriod');
const clean = text => text.replace(/[\u00a0\u2007\u202f]/g, ' ').replace(/[\u200e\u200f\u061c]/g, '');
const digits = Array.from({length: 10}, (_, digit) => new Intl.NumberFormat(locale).format(digit));
const twelve = formatter(locale, 'h12', false);
const twelveLocale = twelve.format(date(2)) === twelve.format(date(14))
  ? new Intl.Locale('en', {numberingSystem: natural.resolvedOptions().numberingSystem}).toString()
  : locale;
const templates = ['h23', 'h12'].flatMap(cycle => [false, true].flatMap(seconds => {
  const format = formatter(cycle === 'h12' ? twelveLocale : locale, cycle, seconds);
  return [2, 14].map(hour => clean(format.formatToParts(date(hour)).map(({type, value}) => (
    ({hour: '{', minute: '|', second: '}'})[type] ?? value
  )).join('')));
}));
const periods = new Map();
const format = formatter(twelveLocale, 'h12', false);
for (let hour = 0; hour < 24; hour++) {
  const part = format.formatToParts(date(hour)).find(part => part.type === 'dayPeriod');
  if (!part) continue;
  const word = clean(part.value).toLowerCase().trim();
  if (!word) continue;
  const pm = hour >= 12;
  if (!periods.has(word)) periods.set(word, pm);
  else if (periods.get(word) !== pm) periods.set(word, null);
}
return [isTwelveHour, digits, templates, [...periods].filter(([, pm]) => pm !== null)
  .sort(([a], [b]) => b.length - a.length)];
