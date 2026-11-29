const id = await dioxus.recv();
const code = document.getElementById(id)?.querySelector('code');
const registry = globalThis.CSS?.highlights;
if (!code || !registry || typeof Highlight !== 'function') {
  dioxus.send('unavailable');
  return;
}

// Safari's selection and highlight paints do not reliably composite together.
const safari = /Safari\//.test(navigator.userAgent) && !/(?:Chrome|Chromium|Android|CriOS|FxiOS|EdgiOS)\//.test(navigator.userAgent);
const sets = new Map();
function clear() {
  for (const [name, [highlight, ranges]] of sets) {
    for (const range of ranges) highlight.delete(range);
    if (highlight.size === 0 && registry.get(name) === highlight) registry.delete(name);
  }
  sets.clear();
}
function paint() {
  clear();
  for (const row of code.querySelectorAll('[data-syntax-ranges]')) {
    const node = row.firstChild;
    if (node?.nodeType !== Node.TEXT_NODE) continue;
    for (const entry of row.dataset.syntaxRanges.split(';')) {
      if (!entry) continue;
      const [kind, from, to] = entry.split(':');
      if (Number(to) > node.length) continue;
      const name = `astryx-code-${kind}`;
      let set = sets.get(name);
      if (!set) {
        const highlight = registry.get(name) ?? new Highlight();
        registry.set(name, highlight);
        set = [highlight, []];
        sets.set(name, set);
      }
      const range = document.createRange();
      range.setStart(node, Number(from));
      range.setEnd(node, Number(to));
      set[0].add(range);
      set[1].push(range);
    }
  }
}
const observer = new MutationObserver(paint);
try {
  observer.observe(code, {childList: true, subtree: true, characterData: true,
    attributes: true, attributeFilter: ['data-syntax-ranges']});
  paint();
  dioxus.send(safari ? 'ranges' : 'auto');
  await dioxus.recv();
} finally {
  observer.disconnect();
  clear();
}
