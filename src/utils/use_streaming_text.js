// The transport owns accumulated text; this controller owns only its reveal cursor.
const space = /\s/y;
const blockPrefix = /(?:#{1,6}|>|[-+*]|\d{1,9}[.)])[ \t]+(?:\[[ xX]\][ \t]+)?/y;
const fenceOpen = /(`{3,}|~{3,})[^\r\n]*(?:\r?\n)/y;
const entity = /&(?:#[xX][\da-fA-F]+|#\d+|[a-zA-Z][a-zA-Z0-9]*);/y;

function matchAt(pattern, text, offset) {
  pattern.lastIndex = offset;
  return pattern.exec(text);
}

function afterSpace(text, offset) {
  while (matchAt(space, text, offset)) offset++;
  return offset;
}

function runEnd(text, offset) {
  let end = offset + 1;
  while (text[end] === text[offset]) end++;
  return end;
}

function pairedEnd(text, offset, open, close) {
  let depth = 1;
  for (let i = offset + 1; i < text.length; i++) {
    if (text[i] === '\\') i++;
    else if (text[i] === open) depth++;
    else if (text[i] === close && --depth === 0) return i + 1;
  }
  return null;
}

function delimitedEnd(text, offset, start) {
  const marker = text[offset];
  const openingEnd = runEnd(text, offset);
  if (marker === '~' && openingEnd - offset !== 2) return openingEnd;
  if (marker === '_' && offset > start && /[\p{L}\p{N}]/u.test(text[offset - 1])) {
    return openingEnd;
  }
  if (marker !== '`' && matchAt(space, text, openingEnd)) return openingEnd;
  for (let i = openingEnd; i < text.length;) {
    if (text[i] === '\\' && marker !== '`') i += 2;
    else if (text[i] !== marker) i++;
    else {
      const end = runEnd(text, i);
      if (end - i === openingEnd - offset && (marker === '`' || !matchAt(space, text, i - 1))) {
        return end;
      }
      i = end;
    }
  }
  return null;
}

function fenceEnd(text, offset) {
  const opening = matchAt(fenceOpen, text, offset);
  if (!opening) return null;
  const marker = opening[1];
  const close = new RegExp(`^ {0,3}${marker[0]}{${marker.length},}[ \\t]*\\r?\\n`, 'gm');
  close.lastIndex = offset + opening[0].length;
  return close.test(text) ? close.lastIndex : null;
}

// Only publish confirmed prefixes: a burst ending in a word is not evidence
// that the word is complete. Keep common Markdown constructs in one reveal
// unit rather than repeatedly feeding their half-formed markup to a parser.
function nextBoundary(text, offset) {
  const start = afterSpace(text, offset);
  if (start === text.length) return null;
  const isBlockStart = /(?:^|\n) {0,3}$/.test(text.slice(Math.max(0, start - 4), start));
  let i = start;
  if (isBlockStart) {
    if (text.startsWith('```', i) || text.startsWith('~~~', i)) return fenceEnd(text, i);
    // Avoid revealing an empty heading, quote or list item on its own.
    for (let prefix; (prefix = matchAt(blockPrefix, text, i));) i += prefix[0].length;
  }
  while (i < text.length) {
    if (matchAt(space, text, i)) return afterSpace(text, i);
    const char = text[i];
    if (char === '\\') {
      i += 2;
    } else if (char === '[') {
      i = pairedEnd(text, i, '[', ']');
      if (i === null) return null;
      if (text[i] === '(') i = pairedEnd(text, i, '(', ')');
      else if (text[i] === '[') i = pairedEnd(text, i, '[', ']');
      if (i === null) return null;
    } else if (char === '*' || char === '_' || char === '`' || char === '~') {
      i = delimitedEnd(text, i, start);
      if (i === null) return null;
    } else if (char === '&') {
      i += matchAt(entity, text, i)?.[0].length ?? 1;
    } else {
      i++;
    }
  }
  return null;
}

export function createStreamingText(onReveal) {
  let target = '';
  let cursor = 0;
  let published = '';
  let boundary = null;
  let credit = 0;
  let tickMs = null;
  let isFast = false;
  let lastTick = null;
  let frame = null;
  let isDisposed = false;

  function stop() {
    if (frame !== null) cancelAnimationFrame(frame);
    frame = null;
    lastTick = null;
    credit = 0;
  }

  function publish() {
    const next = target.slice(0, cursor);
    if (next === published) return;
    published = next;
    onReveal(next);
  }

  function schedule() {
    if (frame === null && boundary !== null) frame = requestAnimationFrame(tick);
  }

  function tick(now) {
    frame = null;
    if (isDisposed || tickMs === null || boundary === null) return;
    // Use a timestamp gate rather than converting a long idle interval into
    // credit: a late frame or the first frame after a burst is still one tick.
    if (lastTick === null || now - lastTick >= tickMs) {
      lastTick = now;
      const backlog = target.length - cursor;
      credit += isFast ? 4 + Math.min(12, Math.floor(backlog / 80)) : 2;
      const before = cursor;
      while (boundary !== null && boundary - cursor <= credit) {
        credit -= boundary - cursor;
        cursor = boundary;
        boundary = nextBoundary(target, cursor);
      }
      if (cursor !== before) publish();
      if (boundary === null) stop();
    }
    schedule();
  }

  return {
    update(next, duration, nextIsFast) {
      if (isDisposed) return;
      const nextTickMs = duration > 0 ? duration : null;
      // A replaced/cleared message must not inherit a cursor or pacing credit.
      if (!next.startsWith(target)) {
        stop();
        cursor = 0;
        boundary = null;
      }
      if (tickMs !== nextTickMs || isFast !== nextIsFast) stop();
      target = next;
      tickMs = nextTickMs;
      isFast = nextIsFast;
      if (tickMs === null) {
        cursor = target.length;
        boundary = null;
      } else if (boundary === null) {
        boundary = nextBoundary(target, cursor);
      }
      publish();
      schedule();
    },
    disconnect() {
      isDisposed = true;
      stop();
    },
  };
}
