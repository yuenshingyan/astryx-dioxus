const [inputId, filesId] = await dioxus.recv();
const input = document.getElementById(inputId);
const fileInput = document.getElementById(filesId);
if (!input || !fileInput) return;

const history = [];
let historyIndex = null;
let savedDraft = '';
let composing = false;

function changeValue(text) {
  input.value = text;
  input.dispatchEvent(new Event('input', {bubbles: true}));
}

function recall(event) {
  const {selectionStart: start, selectionEnd: end, value} = input;
  const previous = event.key === 'ArrowUp';
  const allSelected = start === 0 && end === value.length;
  const atBoundary = previous ? start === 0 : end === value.length;
  if (!atBoundary || (start !== end && !allSelected)) return;
  if (!history.length || (!previous && historyIndex === null)) return;

  event.preventDefault();
  if (historyIndex === null) {
    savedDraft = value;
    historyIndex = history.length - 1;
  } else {
    historyIndex = Math.max(0, historyIndex + (previous ? -1 : 1));
  }
  if (historyIndex === history.length) {
    historyIndex = null;
    changeValue(savedDraft);
  } else {
    changeValue(history[historyIndex]);
  }
  input.select();
}

function onKey(event) {
  if (event.target !== input || event.defaultPrevented || input.disabled ||
      composing || event.isComposing || event.keyCode === 229) return;
  if (event.key === 'Enter' && !event.shiftKey && input.dataset.submit === 'true') {
    event.preventDefault();
    const text = input.value.trim();
    if (!text || event.repeat) return;
    if (input.dataset.history === 'true') history.push(text);
    historyIndex = null;
    savedDraft = '';
    dioxus.send(['submit', text]);
  } else if (input.dataset.history === 'true' &&
      (event.key === 'ArrowUp' || event.key === 'ArrowDown') &&
      !event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey) {
    recall(event);
  }
}

function relayFiles(files) {
  // Let the renderer create native FileData handles, without reading or
  // serializing any of the attachment contents in the editor bridge.
  const transfer = new DataTransfer();
  for (const file of files) transfer.items.add(file);
  fileInput.files = transfer.files;
  fileInput.dispatchEvent(new Event('change', {bubbles: true}));
  fileInput.value = '';
}

function onPaste(event) {
  event.preventDefault();
  if (input.disabled || !event.clipboardData) return;
  const {files} = event.clipboardData;
  if (files.length) relayFiles(files);
  else dioxus.send(['paste', event.clipboardData.getData('text/plain')]);
}

function onDragOver(event) {
  if (event.dataTransfer?.types.includes('Files')) event.preventDefault();
}

function onDrop(event) {
  if (!event.dataTransfer?.files.length) return;
  event.preventDefault();
  if (!input.disabled) relayFiles(event.dataTransfer.files);
}

const listeners = new AbortController();
const options = {signal: listeners.signal};
// The renderer invokes the caller's key handler while the event bubbles
// through its root. Check the native default at document level afterwards.
document.addEventListener('keydown', onKey, options);
input.addEventListener('compositionstart', () => { composing = true; }, options);
input.addEventListener('compositionend', () => { composing = false; }, options);
input.addEventListener('paste', onPaste, options);
input.addEventListener('dragover', onDragOver, options);
input.addEventListener('drop', onDrop, options);
try {
  for (;;) {
    const [action, text] = await dioxus.recv();
    if (action === 'dispose') break;
    if (input.disabled || !input.isConnected) continue;
    if (action === 'focus') input.focus();
    if ((action === 'insert' || action === 'dictation') && text) {
      const {selectionStart: start, selectionEnd: end, value} = input;
      const before = action === 'dictation' && start > 0 && /\S/.test(value[start - 1]) ? ' ' : '';
      const after = action === 'dictation' && end < value.length && /\S/.test(value[end]) ? ' ' : '';
      input.setRangeText(before + text + after, start, end, 'end');
      input.dispatchEvent(new Event('input', {bubbles: true}));
    }
  }
} finally {
  listeners.abort();
}
