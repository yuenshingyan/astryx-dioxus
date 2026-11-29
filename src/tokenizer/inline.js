const rootId = await dioxus.recv();
const root = document.getElementById(rootId);
if (!root) return;
const doc = root.ownerDocument;
const view = doc.defaultView;
const listeners = new AbortController();
const options = {capture: true, signal: listeners.signal};
let isRestoring = false;
let lastFocused = doc.activeElement;
const control = () => root.querySelector(':scope > .astryx-tokenizer__entry > .astryx-tokenizer__values > [data-tokenizer-control]');
const dismissOutside = event => {
  if (root.dataset.requested === 'true' && !event.composedPath().includes(root)) dioxus.send('dismiss');
};
doc.addEventListener('pointerdown', dismissOutside, options);
doc.addEventListener('focusin', event => {
  lastFocused = event.target;
  if (!isRestoring && control() === event.target && event.target.tagName === 'INPUT') dioxus.send('focus');
  dismissOutside(event);
}, options);
if (control() === doc.activeElement && doc.activeElement?.tagName === 'INPUT') dioxus.send('focus');
const entry = root.querySelector(':scope > .astryx-tokenizer__entry');
const lane = entry?.querySelector(':scope > .astryx-tokenizer__values');
entry?.addEventListener('click', event => {
  if (root.dataset.presentation !== 'bottom-sheet' || root.dataset.disabled === 'true') return;
  const interactive = 'a[href], button, input, textarea, select, summary, label, [tabindex], [contenteditable], [role=button], [role=link], [role=checkbox], .astryx-tokenizer__end';
  const path = event.composedPath();
  if (!path.slice(0, path.indexOf(entry)).some(node => node.matches?.(interactive))) control()?.click();
}, {signal: listeners.signal});
const compactQuery = '(width < 768px) and (pointer: coarse), (height < 500px) and (pointer: coarse)';
let media;
let lastCompact;
const reportCompact = () => {
  if (media.matches === lastCompact) return;
  lastCompact = media.matches;
  dioxus.send(lastCompact ? 'compact' : 'wide');
};
const syncMedia = () => {
  if (root.dataset.tokenizerAdaptive === 'true') {
    if (!media) {
      media = view.matchMedia(compactQuery);
      media.addEventListener('change', reportCompact);
      reportCompact();
    }
  } else if (media) {
    media.removeEventListener('change', reportCompact);
    media = undefined;
    lastCompact = undefined;
  }
};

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
let previousControl = control();
let previousEmpty = null;
let previousEmptyQuery;
let previousBusy = null;
let didReportClosed = false;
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
  syncMedia();
  const warning = root.dataset.tokenizerSheetWarning;
  if (warning) {
    const warned = view[Symbol.for('astryx.tokenizer.sheet-warnings')] ??= new Set();
    if (!warned.has(warning)) {
      warned.add(warning);
      console.warn(`Tokenizer: ${warning} are ignored in bottom-sheet mode. Use popover to retain them.`);
    }
  }
  const sheet = root.querySelector(':scope > .astryx-bottom-sheet');
  if (root.dataset.tokenizerSheetClosing && !sheet?.open) {
    if (!didReportClosed) {
      didReportClosed = true;
      dioxus.send('sheet-closed');
    }
  } else {
    didReportClosed = false;
  }
  const input = control();
  if (input && previousControl !== input && lastFocused === previousControl && doc.activeElement === doc.body) {
    input.focus({preventScroll: true});
  }
  previousControl = input;
  const dialog = root.querySelector(':scope > .astryx-tokenizer__menu [data-tokenizer-dialog]');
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
  const outcome = sheet?.open ? sheet.querySelector('.astryx-tokenizer__sheet-list') : root.querySelector(':scope > .astryx-tokenizer__menu');
  const busy = outcome?.querySelector(':scope > [data-tokenizer-busy]');
  if (busy && busy !== previousBusy) announcer.announce(busy, readText(busy), () => busy.isConnected);
  previousBusy = busy;
  const empty = outcome?.querySelector(':scope > [data-tokenizer-empty]');
  const text = empty ? readText(empty).replace(/\s+/g, ' ').trim() : '';
  const emptyQuery = empty?.dataset.tokenizerEmptyQuery;
  if (text && (text !== previousText || empty !== previousEmpty || emptyQuery !== previousEmptyQuery)) {
    announcer.announce(empty, text, () => empty.isConnected && empty.dataset.tokenizerEmptyQuery === emptyQuery);
  }
  previousText = text;
  previousEmpty = empty;
  previousEmptyQuery = emptyQuery;
};
const schedule = () => { if (!frame) frame = view.requestAnimationFrame(sync); };
const observer = new MutationObserver(records => {
  if (records.some(record => !record.target.parentElement?.closest('.astryx-tokenizer__overflow') &&
      !record.target.classList?.contains('astryx-tokenizer__overflow'))) schedule();
});
observer.observe(root, {subtree: true, childList: true, characterData: true, attributes: true,
  attributeFilter: ['aria-activedescendant', 'aria-hidden', 'hidden', 'open', 'data-overflow', 'data-tokenizer-adaptive',
    'data-tokenizer-empty-query', 'data-tokenizer-sheet-closing', 'data-tokenizer-sheet-warning']});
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
  media?.removeEventListener('change', reportCompact);
  observer.disconnect();
  resize.disconnect();
  if (frame) view.cancelAnimationFrame(frame);
  announcer.dispose();
}
