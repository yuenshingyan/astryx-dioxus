const pointer = matchMedia('(pointer: coarse)');
const report = () => dioxus.send(pointer.matches);
pointer.addEventListener('change', report);
try {
  report();
  await dioxus.recv();
} finally {
  pointer.removeEventListener('change', report);
}
