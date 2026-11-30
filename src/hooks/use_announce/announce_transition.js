const anchor = document.getElementById(await dioxus.recv());
if (!anchor) return;
const routing = modalDeliveryFor(anchor);
const announcer = installAnnounce().createAnnouncer(routing.deliveryFor);
try {
  // Mount an empty region before the caller has an outcome to report.
  announcer.prepare(anchor, 'polite');
  announcer.prepare(anchor, 'assertive');
  while (true) {
    const request = await dioxus.recv();
    if (request === false) break;
    const [message, priority, hasReplace] = request;
    announcer.announce(anchor, message, () => true, priority, hasReplace);
  }
} finally {
  routing.disconnect();
  announcer.dispose();
}
