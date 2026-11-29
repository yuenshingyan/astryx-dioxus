// The pinned default compact definition includes short screens in landscape.
const media = matchMedia('(width < 768px) and (pointer: coarse), (height < 500px) and (pointer: coarse)');
const report = () => dioxus.send(media.matches);
media.addEventListener('change', report);
try {
  report();
  await dioxus.recv();
} finally {
  media.removeEventListener('change', report);
}
