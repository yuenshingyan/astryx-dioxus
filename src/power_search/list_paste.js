const [id, source] = await dioxus.recv();
const root = document.getElementById(id);
if (!root) return;
let separator;
try {
  separator = new RegExp(source);
} catch {
  // An invalid caller pattern must not swallow normal paste.
  return;
}
const onPaste = event => {
  if (!(event.target instanceof HTMLInputElement) || event.target.disabled || event.target.readOnly) return;
  const text = event.clipboardData?.getData('text/plain');
  if (!text || !separator.test(text)) return;
  const values = text.split(separator).filter((_, index) => index % (groupCount + 1) === 0)
    .map(value => value.trim()).filter(Boolean);
  if (!values.length) return;
  event.preventDefault();
  dioxus.send(values);
};
// String.split includes captured groups; those are delimiters, not tokens.
const groupCount = new RegExp(`(?:${source})|`).exec('').length - 1;
root.addEventListener('paste', onPaste);
try {
  await dioxus.recv();
} finally {
  root.removeEventListener('paste', onPaste);
}
