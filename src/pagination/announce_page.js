const [id, message] = await dioxus.recv();
const nav = document.getElementById(id);
if (nav) {
  const announcer = installAnnounce().createAnnouncer();
  // Keep the request tied to this landmark, including in a native modal.
  announcer.announce(nav, message, () => nav.isConnected);
}
