const namedFormats = {
  date: {month: 'short'},
  date_long: {month: 'long'},
  date_weekday: {month: 'short', weekday: 'short'},
};

function dateFormat(locale, options) {
  return new Intl.DateTimeFormat(locale, {
    calendar: 'gregory', timeZone: 'UTC', year: 'numeric', day: 'numeric', ...options,
  });
}

export function formatLocaleDate(iso, locale, format) {
  try {
    return dateFormat(locale, namedFormats[format]).format(new Date(`${iso}T00:00:00Z`));
  } catch {
    return '';
  }
}

function normalize(text, locale) {
  return text.normalize('NFC').toLocaleLowerCase(locale).replace(/\p{Bidi_Control}/gu, '')
    .replace(/\p{Decimal_Number}/gu, digit => {
      const code = digit.codePointAt(0);
      let start = code;
      while (/\p{Decimal_Number}/u.test(String.fromCodePoint(start - 1))) start--;
      return String((code - start) % 10);
    }).replace(/\s+/gu, ' ').trim();
}

const escapeRegex = text => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const sample = new Date('2006-11-23T00:00:00Z');
let lastLexicon;

function buildLexicon(locale) {
  const patterns = [
    {month: 'numeric'}, ...Object.values(namedFormats),
  ].map(options => {
    const formatter = dateFormat(locale, options);
    const parts = formatter.formatToParts(sample);
    const monthNames = new Map();
    if (options.month !== 'numeric') {
      for (let month = 0; month < 12; month++) {
        const name = formatter.formatToParts(new Date(Date.UTC(2006, month, 23)))
          .find(part => part.type === 'month').value;
        monthNames.set(normalize(name, locale), String(month + 1));
      }
    }
    const fields = parts.filter(part => ['year', 'month', 'day'].includes(part.type));
    const pattern = parts.map(({type, value}) => {
      switch (type) {
        case 'day':
        case 'year': return `(?<${type}>[0-9]+)`;
        case 'month': return `(?<month>${monthNames.size ? [...monthNames.keys()].map(escapeRegex).join('|') : '[0-9]+'})`;
        case 'weekday': return '[\\p{L}\\p{M}.]+';
        default: return escapeRegex(value.replace(/\p{Bidi_Control}/gu, '').replace(/\s+/gu, ' ').toLocaleLowerCase(locale));
      }
    }).join('');
    return {matcher: new RegExp(`^${pattern}$`, 'u'), monthNames, fields};
  });
  return {locale, patterns};
}

// Return localized dates in the Gregorian parser's vocabulary without resolving
// ambiguity: if the day is the last unfinished field, don't pad it yet.
export function canonicalDateEntry(text, locale) {
  const normalized = normalize(text);
  // A leading four-digit year is unambiguous, including custom formatter
  // output with slashes. Resolve it before the locale's numeric field order.
  const yearFirst = /^(\d{4})[ /.\-]+(\d{1,2})[ /.\-]+(\d{1,2})$/.exec(normalized);
  if (yearFirst) return `${yearFirst[1]}-${yearFirst[2]}-${yearFirst[3]}`;
  try {
    const entry = normalize(text, locale);
    if (lastLexicon?.locale !== locale) lastLexicon = buildLexicon(locale);
    const {patterns} = lastLexicon;
    for (const {matcher, monthNames, fields} of patterns) {
      const match = matcher.exec(entry);
      if (!match) continue;
      const {year, month, day} = match.groups;
      const last = fields.at(-1).type;
      return `${year}-${monthNames.get(month) ?? month}-${last === 'day' ? day : day.padStart(2, '0')}`;
    }
    const numbers = /^(\d+)[ /.\-]+(\d+)[ /.\-]+(\d+)$/.exec(entry);
    if (numbers) {
      const fields = patterns[0].fields.map(part => part.type);
      const {year, month, day} = Object.fromEntries(fields.map((part, i) => [part, numbers[i + 1]]));
      return `${year}-${month}-${fields.at(-1) === 'day' ? day : day.padStart(2, '0')}`;
    }
  } catch {
    // Invalid locale or unsupported Intl data: keep the English parser usable.
  }
  return normalized;
}
