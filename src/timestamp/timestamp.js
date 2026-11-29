// Intl is only available in the browser renderer. No absolute branch reads Date.now().
const warningKey = Symbol.for('astryx.timestamp.unknown-zones');
const warnedZones = globalThis[warningKey] ??= new Set();
const resolveZone = zone => {
  if (zone == null || zone.toLowerCase() === 'local') return undefined;
  try {
    new Intl.DateTimeFormat('en-US', {timeZone: zone});
    return zone;
  } catch {
    if (!warnedZones.has(zone)) {
      warnedZones.add(zone);
      console.warn('[Timestamp] Unknown time zone; falling back to the viewer zone.');
    }
    return undefined;
  }
};

const dateFields = {year: 'numeric', month: 'short', day: 'numeric'};
const timeFields = {hour: 'numeric', minute: '2-digit'};
const wallClockFields = {
  ...dateFields, month: '2-digit', day: '2-digit',
  hour: '2-digit', minute: '2-digit', second: '2-digit', hourCycle: 'h23',
  calendar: 'gregory', numberingSystem: 'latn',
};
const formatInstant = (date, format, locale, timeZone, zoneName) => {
  if (format === 'unix_seconds') return String(Math.floor(date.getTime() / 1000));
  if (format.startsWith('system_')) {
    const wall = timeZone == null
      ? [date.getFullYear(), date.getMonth() + 1, date.getDate(), date.getHours(), date.getMinutes(), date.getSeconds()]
      : (() => {
          const fields = Object.fromEntries(new Intl.DateTimeFormat('en-US', {...wallClockFields, timeZone})
            .formatToParts(date).map(({type, value}) => [type, value]));
          return [fields.year, fields.month, fields.day, fields.hour, fields.minute, fields.second];
        })();
    const [year, month, day, hour, minute, second] = wall.map((value, index) => String(value).padStart(index === 0 ? 4 : 2, '0'));
    const dayText = `${year}-${month}-${day}`;
    const timeText = `${hour}:${minute}:${second}`;
    return format === 'system_date' ? dayText : format === 'system_time' ? timeText : `${dayText} ${timeText}`;
  }
  const options = {
    date: dateFields,
    date_long: {...dateFields, month: 'long'},
    date_weekday: {...dateFields, weekday: 'short'},
    date_time: {...dateFields, ...timeFields, timeZoneName: zoneName},
    time: {...timeFields, timeZoneName: zoneName},
    full: {...dateFields, ...timeFields, month: 'long', second: '2-digit', timeZoneName: zoneName ?? 'short'},
  }[format];
  return new Intl.DateTimeFormat(locale, {...options, calendar: 'gregory', timeZone}).format(date);
};
const zoneLabel = (date, locale, timeZone) => new Intl.DateTimeFormat(locale, {timeZone, timeZoneName: 'long'})
  .formatToParts(date).find(part => part.type === 'timeZoneName')?.value ?? '';

const formatRelative = (diff, locale, style) => {
  const age = Math.abs(diff);
  if (age < 10 || (diff < 0 && age <= 30)) {
    return new Intl.RelativeTimeFormat(locale, {style, numeric: 'auto'}).format(0, 'second');
  }
  const [unit, seconds] = age < 60 ? ['second', 1]
    : age < 3600 ? ['minute', 60]
    : age < 86400 ? ['hour', 3600]
    : age < 2592000 ? ['day', 86400]
    : age < 31536000 ? ['month', 2592000] : ['year', 31536000];
  const value = Math.floor(age / seconds) * (diff < 0 ? 1 : -1);
  const numeric = style === 'long' && unit === 'day' && value === -1 ? 'auto' : 'always';
  return new Intl.RelativeTimeFormat(locale, {style, numeric}).format(value, unit);
};

const formatEntries = (date, locale, zone, entries) => {
  const zones = entries.map(([, id]) => id == null ? zone : resolveZone(id));
  const multiZone = new Set(zones.map(zone => zone?.toLowerCase())).size > 1;
  return entries.map(([label, , format, copyable], index) => {
    const rowZone = zones[index];
    const longZone = zoneLabel(date, locale, rowZone);
    // A lone viewer-zone row can still differ from a pinned trigger.
    const showZone = (format === 'time' || format === 'date_time') && (multiZone || zone != null || rowZone != null);
    return [
      label || (multiZone ? longZone : null), longZone,
      formatInstant(date, format, locale, rowZone, showZone ? 'short' : undefined), copyable,
    ];
  });
};

let timer;
try {
  for (;;) {
    const request = await dioxus.recv();
    clearTimeout(timer);
    if (request === false) break;
    const [revision, config] = request;
    if (config == null) continue;
    const [ms, format, timezoneID, threshold, showZone, live, tooltip, localeID, entries] = config;
    const date = new Date(ms);
    let locale = localeID || 'en-US';
    try { new Intl.DateTimeFormat(locale); } catch { locale = 'en-US'; }
    const zone = format === 'unix_seconds' && (!tooltip || entries.length === 0) ? undefined : resolveZone(timezoneID);
    const readsClock = format === 'auto' || format === 'relative' || format === 'relative_short';
    const update = () => {
      const diff = readsClock ? Math.round((Date.now() - ms) / 1000) : 0;
      const effective = format === 'auto' ? (Math.abs(diff) <= threshold ? 'relative' : 'date_time') : format;
      const relative = effective === 'relative' || effective === 'relative_short';
      const text = relative
        ? formatRelative(diff, locale, effective === 'relative' ? 'long' : 'narrow')
        : formatInstant(date, effective, locale, zone, showZone ? 'short' : undefined);
      const accessible = relative ? formatInstant(date, 'full', locale, undefined, 'long') : null;
      const rows = !tooltip ? [] : entries.length > 0 ? formatEntries(date, locale, zone, entries)
        : relative ? [[null, zoneLabel(date, locale), formatInstant(date, 'full', locale), true]] : [];
      dioxus.send([revision, [effective, text, accessible, rows]]);
      if (live && relative) {
        const age = Math.abs(diff);
        const delay = age < 60 ? 1000 : age < 3600 ? 30000 : age < 86400 ? 60000 : 300000;
        timer = setTimeout(update, delay);
      }
    };
    update();
  }
} finally {
  clearTimeout(timer);
}
