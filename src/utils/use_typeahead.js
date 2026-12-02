// Adapted from Astryx hooks/useTypeahead.ts. See THIRD_PARTY_NOTICES.md.
// The shared matcher is also embedded as a classic script by TreeList. Load its
// bundled source once, without interpolating any caller-provided labels or keys.
let matcher;
export function createTypeahead(matcherSource, now = () => performance.now()) {
  matcher ??= new Function(`${matcherSource}\nreturn {nextTypeaheadBuffer, findTypeaheadMatch};`)();
  return new TypeaheadController(now);
}

export class TypeaheadController {
  #now;
  #buffer = '';
  #expiresAt = -Infinity;

  constructor(now) {
    this.#now = now;
  }

  reset() {
    this.#buffer = '';
    this.#expiresAt = -Infinity;
  }

  onKeyDown(event, getItemLabels, onMatch, getCurrentIndex, isDisabled, resetMs = 750) {
    const {key} = event;
    if (key.length !== 1 || event.ctrlKey || event.metaKey ||
        event.isComposing || event.nativeEvent?.isComposing || /[\u0000-\u001f\u007f-\u009f]/.test(key)) {
      return false;
    }

    const time = this.#now();
    const previous = time < this.#expiresAt ? this.#buffer : '';
    // A fresh Space is reserved for activation; a buffered Space can refine a query.
    if (key === ' ' && !previous) return false;
    const query = matcher.nextTypeaheadBuffer(previous, key);
    if (query === null) return false;

    const labels = getItemLabels();
    const count = labels.length;
    if (!count) return false;
    this.#buffer = query;
    // No timer to clean up. Only subsequent keys can observe the buffer.
    this.#expiresAt = time + resetMs;

    const current = getCurrentIndex?.() ?? -1;
    const start = current >= 0 ? current + Number(query.length === 1) : 0;
    // The shared matcher expects truthy candidates for the exact-match pass.
    // Use one-based positions internally so DOM index zero is not lost.
    const order = [];
    for (let offset = 0; offset < count; offset++) {
      const index = (start + offset) % count;
      if (labels[index] != null && labels[index] !== '' && !isDisabled?.(index)) order.push(index + 1);
    }
    const match = matcher.findTypeaheadMatch(order, position => labels[position - 1], query);
    if (match !== undefined) onMatch(match - 1);
    return true;
  }
}
