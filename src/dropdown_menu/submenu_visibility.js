const panel = document.getElementById(await dioxus.recv());
if (!panel) return;
const notify = () => dioxus.send(panel.hasAttribute('data-sub-menu-open'));
panel.addEventListener('astryx-sub-menu-visibility', notify);
try { await dioxus.recv(); }
finally { panel.removeEventListener('astryx-sub-menu-visibility', notify); }
