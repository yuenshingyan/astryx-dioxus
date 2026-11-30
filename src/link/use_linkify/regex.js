export function compileLinkifyRegex(source, flags) {
  return new RegExp(source, flags);
}

export function scanLinkifyRegex(text, regex) {
  const matches = [];
  let utf16Offset = 0;
  let byteOffset = 0;

  // Match indices are UTF-16 offsets; walk the input once to turn them into
  // byte ranges without re-encoding a prefix for each match.
  function byteIndex(index) {
    while (utf16Offset < index) {
      const code = text.codePointAt(utf16Offset);
      utf16Offset += code > 0xffff ? 2 : 1;
      byteOffset += code < 0x80 ? 1 : code < 0x800 ? 2 : code <= 0xffff ? 3 : 4;
    }
    return byteOffset;
  }

  function splitsScalar(index) {
    const unit = text.charCodeAt(index);
    return unit >= 0xdc00 && unit <= 0xdfff;
  }

  // matchAll leaves the compiled regex untouched and advances even after an
  // empty match. A zero-width match cannot produce a link over the input text.
  for (const match of text.matchAll(regex)) {
    const end = match.index + match[0].length;
    if (end === match.index || splitsScalar(match.index) || splitsScalar(end)) continue;
    matches.push({start: byteIndex(match.index), end: byteIndex(end), groups: match.slice(1)});
  }
  return matches;
}
