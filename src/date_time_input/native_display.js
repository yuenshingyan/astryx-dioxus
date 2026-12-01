const [date, time, locale, hourCycle] = await dioxus.recv();

function formatter(options) {
  try {
    return new Intl.DateTimeFormat(locale, options);
  } catch {
    return new Intl.DateTimeFormat('en-US', options);
  }
}

// These are wall-clock values, not instants to convert to the viewer's zone.
const dateText = date ? formatter({
  calendar: 'gregory', timeZone: 'UTC', year: 'numeric', month: 'long', day: 'numeric',
}).format(new Date(`${date}T00:00:00Z`)) : null;
let timeText = null;
if (time) {
  const isTwelveHour = hourCycle === 'h12' || (hourCycle == null &&
    formatter({hour: 'numeric'}).resolvedOptions().hour12 === true);
  const options = {
    timeZone: 'UTC',
    hourCycle: isTwelveHour ? 'h12' : 'h23',
    hour: isTwelveHour ? 'numeric' : '2-digit',
    minute: '2-digit',
    second: time.length === 8 ? '2-digit' : undefined,
  };
  const isoTime = time.length === 5 ? `${time}:00` : time;
  timeText = formatter(options).format(new Date(`2000-01-01T${isoTime}Z`));
}
return [dateText, timeText];
