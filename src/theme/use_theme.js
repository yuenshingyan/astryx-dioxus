const source = await dioxus.recv();
const followsPage = source !== 'preference';
const preference = matchMedia('(prefers-color-scheme: dark)');
const root = document.documentElement;
let previous;
function publish() {
  const schemes = followsPage ? getComputedStyle(root).colorScheme.split(/\s+/) : [];
  const light = schemes.includes('light');
  const dark = schemes.includes('dark');
  const forced = source === 'root' ? root.getAttribute('data-theme') : null;
  const isDark = forced === 'dark' || (forced !== 'light' && (light === dark ? preference.matches : dark));
  if (isDark !== previous) {
    previous = isDark;
    dioxus.send(isDark);
  }
}
function onLoad(event) {
  if (event.target instanceof HTMLLinkElement) publish();
}
const observer = followsPage ? new MutationObserver(publish) : null;
if (observer) {
  observer.observe(root, {attributes: true});
  observer.observe(document.head, {
    childList: true, subtree: true, characterData: true, attributes: true,
    attributeFilter: ['href', 'media', 'disabled', 'rel'],
  });
  document.addEventListener('load', onLoad, true);
}
preference.addEventListener('change', publish);
try {
  publish();
  await dioxus.recv();
} finally {
  preference.removeEventListener('change', publish);
  observer?.disconnect();
  if (observer) document.removeEventListener('load', onLoad, true);
}
