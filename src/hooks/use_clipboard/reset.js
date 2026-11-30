const delay = await dioxus.recv();
let timer;
try {
  // The owning Rust task sends a disposal message when replaced or unmounted.
  await Promise.race([
    new Promise(resolve => { timer = setTimeout(resolve, delay); }),
    dioxus.recv(),
  ]);
} finally {
  clearTimeout(timer);
}
return null;
