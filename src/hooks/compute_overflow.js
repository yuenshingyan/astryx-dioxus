// Single-row subset of the pinned computeOverflow helper. Keep pure fit math
// separate from DOM observation so its upstream owner remains independent.
export function fitSingleRow(widths, available, gap, indicatorWidth, minimum, fromStart) {
  const floor = Math.min(minimum, widths.length);
  let used = 0;
  let count = 0;
  while (count < widths.length) {
    const width = fromStart ? widths[widths.length - count - 1] : widths[count];
    const candidate = used + width + (count > 0 ? gap : 0);
    const reserve = count + 1 === widths.length ? 0 :
      indicatorWidth + (count > 0 || indicatorWidth > 0 ? gap : 0);
    if (candidate + reserve > available && count >= floor) break;
    used = candidate;
    count++;
  }
  return count;
}

// The WASM bridge passes this function into the DOM controller. Both source
// modules are registered explicitly, without unresolved relative snippet imports.
export function getSingleLineFit() {
  return fitSingleRow;
}
