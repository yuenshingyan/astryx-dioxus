function localeOrEnglish(locale) {
  try {
    return new Intl.Locale(locale).toString();
  } catch {
    return 'en';
  }
}

export function formatNumber(locale, value, style) {
  let options;
  if (style === 'integer') {
    options = {maximumFractionDigits: 0};
  } else if (style === 'percent' || style === '::percent') {
    options = {style: 'percent'};
  } else if (/^::currency\/[A-Za-z]{3}$/.test(style)) {
    options = {style: 'currency', currency: style.slice(11)};
  } else if (style !== '') {
    throw new RangeError('Unsupported ICU number style');
  }
  return new Intl.NumberFormat(localeOrEnglish(locale), options).format(value);
}

export function pluralCategory(locale, value, isOrdinal) {
  return new Intl.PluralRules(localeOrEnglish(locale), {
    type: isOrdinal ? 'ordinal' : 'cardinal',
  }).select(value);
}

export function formatDateTime(locale, value, isTime, style) {
  if (style !== '' && !['short', 'medium', 'long', 'full'].includes(style)) {
    throw new RangeError('Unsupported ICU date or time style');
  }
  const options = isTime
    ? {hour: 'numeric', minute: 'numeric'}
    : {year: style === 'short' ? '2-digit' : 'numeric', month: 'numeric', day: 'numeric'};
  if (isTime) {
    if (style !== 'short') options.second = 'numeric';
    if (style === 'long' || style === 'full') options.timeZoneName = 'short';
  } else {
    if (style === 'medium') options.month = 'short';
    if (style === 'long' || style === 'full') options.month = 'long';
    if (style === 'full') options.weekday = 'long';
  }
  return new Intl.DateTimeFormat(localeOrEnglish(locale), options).format(new Date(value));
}
