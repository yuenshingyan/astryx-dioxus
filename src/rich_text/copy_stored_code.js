const source = await dioxus.recv();
const policy = document.permissionsPolicy ?? document.featurePolicy;
if (navigator.clipboard && policy?.allowsFeature?.('clipboard-write') !== false) {
  try {
    await navigator.clipboard.writeText(source);
    return true;
  } catch (error) {
    if (error?.name !== 'NotAllowedError') return false;
  }
}
if (navigator.userActivation?.isActive === false) return false;
// The copy event supplies text without taking focus or disturbing the selection.
let written = false;
const supplyText = event => {
  if (!event.clipboardData) return;
  event.clipboardData.setData('text/plain', source);
  event.preventDefault();
  event.stopImmediatePropagation();
  written = true;
};
window.addEventListener('copy', supplyText, true);
try {
  return document.execCommand('copy') && written;
} catch {
  return false;
} finally {
  window.removeEventListener('copy', supplyText, true);
}
