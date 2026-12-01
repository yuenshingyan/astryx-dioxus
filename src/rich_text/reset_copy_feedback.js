const [id, message] = await dioxus.recv();
const button = document.getElementById(id);
if (!button) return true;
const announcer = installAnnounce().createAnnouncer();
announcer.announce(button, message, () => button.isConnected);
let timer;
try {
  return await Promise.race([
    new Promise(resolve => { timer = setTimeout(() => resolve(true), 2000); }),
    dioxus.recv().then(() => false),
  ]);
} finally {
  clearTimeout(timer);
  announcer.dispose();
}
