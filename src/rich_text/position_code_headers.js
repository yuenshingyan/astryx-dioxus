const id = await dioxus.recv();
const layer = document.getElementById(id);
const content = layer?.previousElementSibling;
if (!content) return;

let frame = 0;
const measure = () => {
  frame = 0;
  const blocks = new Map(Array.from(content.querySelectorAll('[data-richtext-code]'),
    block => [block.dataset.richtextCode, block]));
  for (const header of layer.children) {
    const block = blocks.get(header.dataset.richtextCodeHeader);
    if (!block) continue;
    header.style.left = `${block.offsetLeft + block.clientLeft}px`;
    header.style.top = `${block.offsetTop + block.clientTop}px`;
    header.style.width = `${block.clientWidth}px`;
    header.setAttribute('data-positioned', '');
  }
};
const schedule = () => {
  if (!frame) frame = requestAnimationFrame(measure);
};
const resize = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(schedule);
const observe = () => {
  resize?.disconnect();
  resize?.observe(content);
  for (const block of content.querySelectorAll('[data-richtext-code]')) resize?.observe(block);
  schedule();
};
const changes = new MutationObserver(observe);
changes.observe(content, { childList: true, subtree: true, characterData: true, attributes: true });
changes.observe(layer, { childList: true });
window.addEventListener('resize', schedule);
observe();
try {
  await dioxus.recv();
} finally {
  cancelAnimationFrame(frame);
  resize?.disconnect();
  changes.disconnect();
  window.removeEventListener('resize', schedule);
}
