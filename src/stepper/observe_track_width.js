const id = await dioxus.recv();
const list = document.querySelector(`[data-stepper-measure="${id}"]`);
if (list) {
  const stop = observeResize(list, () => dioxus.send(list.clientWidth));
  try {
    await dioxus.recv();
  } finally {
    stop();
  }
}
