const [rootId, inputId] = await dioxus.recv();
const root = document.getElementById(rootId);
if (!root) return;
const doc = root.ownerDocument;
const view = doc.defaultView;
const listeners = new AbortController();
const options = {capture: true, signal: listeners.signal};
let isRestoring = false;
const dismissOutside = event => {
  if (root.dataset.requested === 'true' && !event.composedPath().includes(root)) dioxus.send('dismiss');
};
doc.addEventListener('pointerdown', dismissOutside, options);
doc.addEventListener('focusin', event => {
  if (!isRestoring && event.target.id === inputId) dioxus.send('focus');
  dismissOutside(event);
}, options);
if (doc.activeElement?.id === inputId) dioxus.send('focus');

const readText = node => {
  if (node.nodeType === Node.TEXT_NODE) return node.textContent;
  if (node.nodeType !== Node.ELEMENT_NODE || node.hidden || node.getAttribute('aria-hidden') === 'true') return '';
  return Array.from(node.childNodes, readText).join('');
};
const announcer = installAnnounce().createAnnouncer();
announcer.prepare(root);
let frame = 0;
let previousOption = null;
let previousText = '';
let previousDialog = null;
let previousFocus = null;
const entry = root.querySelector('.astryx-tokenizer__entry');
const lane = root.querySelector('.astryx-tokenizer__values');
function fitTokens() {
  if (!entry || !lane || !root.dataset.overflow) return;
  const entryHeight = entry.getBoundingClientRect().height;
  root.style.setProperty('--_tokenizer-entry-height', `${entryHeight}px`);
  if (entry.matches(':focus-within')) return;
  if (root.dataset.overflow === 'layer') root.style.setProperty('--_tokenizer-rest-height', `${entryHeight}px`);
  const indicator = lane.querySelector('.astryx-tokenizer__overflow');
  if (!indicator) return;
  const tokens = [...lane.querySelectorAll(':scope > .astryx-tokenizer__token')];
  lane.dataset.measuring = 'true';
  const style = view.getComputedStyle(lane);
  const gap = Number.parseFloat(style.columnGap) || 0;
  const input = lane.querySelector('input');
  const reserve = input ? (Number.parseFloat(view.getComputedStyle(input).fontSize) || 0) * 4 + gap : 0;
  const available = lane.clientWidth - reserve;
  const widths = tokens.map(token => token.getBoundingClientRect().width + gap);
  let visible = tokens.length;
  let used = widths.reduce((total, width) => total + width, 0) - gap;
  if (used > available) {
    indicator.hidden = false;
    while (visible > 0) {
      const hidden = tokens.length - visible + 1;
      indicator.textContent = `+ ${hidden} more`;
      used -= widths[--visible];
      if (used + (visible ? gap : 0) + indicator.getBoundingClientRect().width <= available) break;
    }
  } else {
    indicator.hidden = true;
  }
  tokens.forEach((token, index) => token.toggleAttribute('data-overflow-hidden', index >= visible));
  delete lane.dataset.measuring;
}
const sync = () => {
  frame = 0;
  const input = doc.getElementById(inputId);
  const dialog = root.querySelector('[data-tokenizer-dialog]');
  if (dialog && dialog !== previousDialog) {
    previousFocus = doc.activeElement === doc.body ? input : doc.activeElement;
    dialog.focus({preventScroll: true});
  } else if (!dialog && previousDialog) {
    isRestoring = true;
    (previousFocus?.isConnected ? previousFocus : input)?.focus({preventScroll: true});
    isRestoring = false;
    previousFocus = null;
  }
  previousDialog = dialog;
  fitTokens();
  const optionId = input?.getAttribute('aria-activedescendant');
  const option = optionId && doc.getElementById(optionId);
  if (option && option !== previousOption) option.scrollIntoView({block: 'nearest', inline: 'nearest'});
  previousOption = option;
  const empty = root.querySelector('[data-tokenizer-empty]');
  const text = empty ? readText(empty).replace(/\s+/g, ' ').trim() : '';
  if (text && text !== previousText) announcer.announce(root, text, () => empty.isConnected);
  previousText = text;
};
const schedule = () => { if (!frame) frame = view.requestAnimationFrame(sync); };
const observer = new MutationObserver(records => {
  if (records.some(record => !record.target.parentElement?.closest('.astryx-tokenizer__overflow') &&
      !record.target.classList?.contains('astryx-tokenizer__overflow'))) schedule();
});
observer.observe(root, {subtree: true, childList: true, characterData: true, attributes: true,
  attributeFilter: ['aria-activedescendant', 'aria-hidden', 'hidden', 'data-overflow']});
const resize = new view.ResizeObserver(schedule);
if (entry) resize.observe(entry);
if (lane) resize.observe(lane);
root.addEventListener('focusin', schedule, options);
root.addEventListener('focusout', schedule, options);
try {
  sync();
  await dioxus.recv();
} finally {
  listeners.abort();
  observer.disconnect();
  resize.disconnect();
  if (frame) view.cancelAnimationFrame(frame);
  announcer.dispose();
}
