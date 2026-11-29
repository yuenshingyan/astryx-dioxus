const delay = await dioxus.recv();
let timer;
try {
  await Promise.race([
    new Promise(resolve => { timer = setTimeout(resolve, delay); }),
    dioxus.recv(),
  ]);
} finally {
  clearTimeout(timer);
}
return null;
