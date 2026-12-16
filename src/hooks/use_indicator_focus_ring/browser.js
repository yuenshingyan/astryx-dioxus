// Adapted from Astryx hooks/useIndicatorFocusRing.tsx. See THIRD_PARTY_NOTICES.md.
function indicator(container) {
  const child = container.firstElementChild;
  const view = container.ownerDocument.defaultView;
  return view && child instanceof view.HTMLElement ? child : null;
}

function apply(target, parts) {
  for (let index = 0; index < parts.length; index += 2) {
    target.style[parts[index]] = parts[index + 1];
  }
}

export function paintIndicatorFocus(container, event, parts) {
  const view = container.ownerDocument.defaultView;
  const target = event.target;
  if (!view || !(target instanceof view.HTMLElement) || !target.matches(':focus-visible')) return null;
  const child = indicator(container);
  if (child) apply(child, parts);
  return child;
}

export function clearIndicatorFocus(container, parts) {
  const child = indicator(container);
  if (child) apply(child, parts);
  return child;
}

export function clearIndicatorTarget(target, parts) {
  apply(target, parts);
}
