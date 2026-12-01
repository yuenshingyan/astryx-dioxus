const delay = await dioxus.recv();
let timer;
try {
  await Promise.race([
    new Promise(resolve => { timer = setTimeout(() => { dioxus.send(true); resolve(); }, delay); }),
    dioxus.recv(),
  ]);
} finally {
  clearTimeout(timer);
}
