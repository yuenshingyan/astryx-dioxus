// Adapted from Meta Astryx Layer/anchorName.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. Layer-owned list operations.
export function readAnchorNames(element) {
  // `none` is the CSS empty alternative, not a name that can join a list.
  return element.style.getPropertyValue('anchor-name').split(',')
    .map(name => name.trim()).filter(name => name && name !== 'none');
}

export function writeAnchorNames(element, names) {
  element.style.setProperty('anchor-name', names.join(', '),
    element.style.getPropertyPriority('anchor-name'));
}

export function addAnchorName(element, name) {
  const names = readAnchorNames(element);
  if (!names.includes(name)) {
    names.push(name);
    writeAnchorNames(element, names);
  }
}

export function removeAnchorName(element, name) {
  const names = readAnchorNames(element);
  // Avoid style invalidation when this name is already absent.
  if (names.includes(name)) writeAnchorNames(element, names.filter(existing => existing !== name));
}
