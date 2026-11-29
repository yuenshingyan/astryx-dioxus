const anchor = document.getElementById(await dioxus.recv());
if (!anchor) return;
const announcer = installAnnounce().createAnnouncer();
try {
  // Mount an empty region before the caller has an outcome to report.
  announcer.prepare(anchor);
  while (true) {
    const message = await dioxus.recv();
    if (message === false) break;
    announcer.announce(anchor, message, () => anchor.isConnected);
  }
} finally {
  announcer.dispose();
}
