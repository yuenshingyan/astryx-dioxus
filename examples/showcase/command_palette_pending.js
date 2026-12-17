const query = await dioxus.recv();
window.paletteRequests ??= new Map();
window.paletteRequestSequence ??= 0;
window.paletteCancelled ??= 0;
const key = ++window.paletteRequestSequence;
let finish;
const result = new Promise(resolve => { finish = resolve; });
window.paletteRequests.set(key, {query, finish});
try {
  const rows = await Promise.race([result, dioxus.recv().then(() => null)]);
  if (rows === null) window.paletteCancelled++;
  else dioxus.send(rows);
} finally {
  window.paletteRequests.delete(key);
}
