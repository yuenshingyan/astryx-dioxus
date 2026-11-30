// Match PlainDate-to-Date conversion upstream, including years below 100.
export function calendarConstraintDate(year, month, day) {
  const date = new Date(0, 0, 1);
  date.setFullYear(year, month - 1, day);
  return date;
}
