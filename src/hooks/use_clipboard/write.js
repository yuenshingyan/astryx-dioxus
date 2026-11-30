// Adapted from Astryx useClipboard. See THIRD_PARTY_NOTICES.md.
const text = await dioxus.recv();

function copyThroughCommand() {
  if (navigator.userActivation?.isActive === false) return false;

  let wroteText = false;
  const write = event => {
    if (!event.clipboardData) return;
    event.clipboardData.setData('text/plain', text);
    event.preventDefault();
    // This is the control's copy, not the page's normal selection copy.
    event.stopImmediatePropagation();
    wroteText = true;
  };
  window.addEventListener('copy', write, true);
  try {
    // Both command success and the copy event are necessary. Using the event
    // also avoids disturbing focus or selection in a dialog or hover card.
    return document.execCommand('copy') && wroteText;
  } finally {
    window.removeEventListener('copy', write, true);
  }
}

try {
  const policy = document.permissionsPolicy ?? document.featurePolicy;
  // Don't call a known-denied API: that logs a violation and can cost the gesture.
  if (policy?.allowsFeature?.('clipboard-write') === false || !navigator.clipboard?.writeText) {
    return copyThroughCommand();
  }
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch (error) {
    return error instanceof DOMException && error.name === 'NotAllowedError'
      ? copyThroughCommand()
      : false;
  }
} catch {
  return false;
}
