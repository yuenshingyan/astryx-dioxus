export function isComboboxRtl(event) {
  // Dioxus delegates keydown to the app root. The focused control is the target.
  const control = event.target;
  return control?.ownerDocument?.defaultView?.getComputedStyle(control).direction === 'rtl';
}

export function scrollComboboxOption(id) {
  globalThis.document?.getElementById(id)?.scrollIntoView({block: 'nearest', inline: 'nearest'});
}

export function comboboxNow() {
  return performance.now();
}
