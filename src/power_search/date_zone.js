// Wall-clock conversion uses Gregorian fields; the provider calendar is for display only.
function wallFormatter(timeZone) {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone, calendar: 'gregory', numberingSystem: 'latn', hourCycle: 'h23',
    year: 'numeric', month: '2-digit', day: '2-digit',
    hour: '2-digit', minute: '2-digit', second: '2-digit',
  });
}

function wallFields(formatter, instant) {
  const p = Object.fromEntries(formatter.formatToParts(instant).map(({type, value}) => [type, value]));
  return `${p.year.padStart(4, '0')}-${p.month}-${p.day}T${p.hour}:${p.minute}:${p.second}`;
}

export const powerSearchNow = () => Math.floor(Date.now() / 1000);

export function powerSearchWallTime(seconds, timeZone, dateOnly) {
  try {
    const wall = wallFields(wallFormatter(timeZone), seconds * 1000);
    return dateOnly ? wall.slice(0, 10) : wall.slice(0, 16);
  } catch {
    return undefined;
  }
}

export function powerSearchInstant(text, timeZone) {
  try {
    if (!/^\d{4}-\d\d-\d\d(?:T\d\d:\d\d)?$/.test(text)) return NaN;
    const wall = Date.parse(text + (text.length === 10 ? 'T00:00Z' : 'Z'));
    if (!Number.isFinite(wall) || !new Date(wall).toISOString().startsWith(text)) return NaN;
    const formatter = wallFormatter(timeZone);
    const offsetAt = instant => Date.parse(wallFields(formatter, instant) + 'Z') - instant;
    const day = 86_400_000;
    const before = offsetAt(wall - day);
    const after = offsetAt(wall + day);
    // Match upstream's compatible disambiguation: choose the earlier repeated time or advance into a gap.
    const candidates = [before, after].map(offset => [wall - offset, offset])
      .filter(([instant, offset]) => offsetAt(instant) === offset);
    return (candidates.length ? Math.min(...candidates.map(([instant]) => instant)) : wall - before) / 1000;
  } catch {
    return NaN;
  }
}

export function powerSearchDateLabel(seconds, timeZone, locale, dateOnly) {
  try {
    return new Intl.DateTimeFormat(locale, {
      timeZone, dateStyle: 'medium', ...(dateOnly ? {} : {timeStyle: 'short'}),
    }).format(seconds * 1000);
  } catch {
    return undefined;
  }
}
