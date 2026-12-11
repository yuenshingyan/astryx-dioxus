import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only: this suite does not assert pinned appearance or tokens.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  // Mock only the external recognition boundary, before hooks mount. No mic/audio.
  const mock = await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.__closureRecognition = [];
    window.SpeechRecognition = class {
      constructor() { window.__closureRecognition.push(this); }
      start() { this.onstart?.(); }
      stop() { this.onend?.(); }
      abort() {}
    };
    window.webkitSpeechRecognition = undefined;
  `});
  const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8262';
  await send('Page.navigate', {url});
  const root = "document.querySelector('#chat-composer-input-closure')";
  const field = `${root}.querySelector('textarea')`;
  const result = name => `${root}.querySelector('[data-result="${name}"]').textContent`;
  const click = action => evaluate(`${root}.querySelector('[data-action="${action}"]').click()`);
  // Navigation can complete before Dioxus mounts the fixture. Poll its root
  // before evaluating descendant selectors, which dereference that root.
  await waitFor(root);
  await waitFor(field);
  // Focus is relayed through the mounted handle, so this also waits for its bridge.
  await click('focus');
  await waitFor(`document.activeElement === ${field}`);
  await evaluate(`${field}.value = 'leftRIGHT'; ${field}.dispatchEvent(new Event('input', {bubbles:true})); ${field}.setSelectionRange(4, 9)`);
  await click('insert');
  await waitFor(`${field}.value === 'leftinserted'`);
  assert.equal(await evaluate(`${field}.selectionStart`), 12, 'insert_text leaves caret after replacement');
  await click('read');
  await waitFor(`${result('value')} === 'leftinserted'`);

  const paste = text => evaluate(`(() => {
    const data = new DataTransfer(); data.setData('text/plain', ${JSON.stringify(text)});
    return !${field}.dispatchEvent(new ClipboardEvent('paste', {clipboardData:data, bubbles:true, cancelable:true}));
  })()`);
  await evaluate(`${field}.setSelectionRange(4, 12)`);
  assert.equal(await paste('plain'), true, 'plain paste prevents native insertion');
  await waitFor(`${field}.value === 'leftplain' && ${result('paste')} === 'plain'`);
  await click('claim');
  // A claimed long paste must bypass even a future default token converter.
  const claimed = 'claimed '.repeat(30);
  assert.equal(await paste(claimed), true);
  await waitFor(`${result('paste')} === ${JSON.stringify(claimed)}`);
  await click('read');
  await waitFor(`${result('value')} === 'leftplain'`);
  assert.equal(await evaluate(`${field}.value`), 'leftplain', 'on_paste true suppresses insertion');

  const attach = (type, names) => evaluate(`(() => {
    const data = new DataTransfer();
    for (const name of ${JSON.stringify(names)}) data.items.add(new File(['attachment'], name, {type:'text/plain'}));
    data.setData('text/plain', 'must not enter draft');
    const event = ${type === 'paste'
      ? "new ClipboardEvent('paste', {clipboardData:data, bubbles:true, cancelable:true})"
      : "new DragEvent('drop', {dataTransfer:data, bubbles:true, cancelable:true})"};
    return !${field}.dispatchEvent(event);
  })()`);
  assert.equal(await attach('paste', ['pasted-a.txt', 'pasted-b.txt']), true);
  await waitFor(`${result('files')} === 'pasted-a.txt,pasted-b.txt'`);
  // Exercise both attachment routes and a later paste without stale file names.
  assert.equal(await attach('drop', ['dropped.txt']), true);
  await waitFor(`${result('files')} === 'dropped.txt'`);
  assert.equal(await attach('paste', ['pasted-a.txt', 'pasted-b.txt']), true);
  await waitFor(`${result('files')} === 'pasted-a.txt,pasted-b.txt'`);
  assert.equal(await evaluate(`${result('paste')}`), claimed, 'attachments bypass plain-text hook');
  assert.equal(await evaluate(`${field}.value`), 'leftplain', 'attachments never insert accompanying text');
  const voice = "document.querySelector('#chat-composer-input-dictation')";
  const voiceField = `${voice}.querySelector('textarea')`;
  const voiceButton = `${voice}.querySelector('button')`;
  const preview = `${voice}.querySelector('[aria-hidden="true"]')`;
  await waitFor(`${voice} && ${voiceButton} && ${voiceButton}.getAttribute('aria-disabled') !== 'true'`);
  await evaluate(`${voiceField}.focus(); ${voiceButton}.click()`);
  await waitFor(`${voice}.querySelector('[role="status"]').textContent === 'Listening'`);
  assert.equal(await evaluate('window.__closureRecognition.length'), 1);
  assert.equal(await evaluate('window.__closureRecognition[0].lang'), 'fr-FR', 'dictation uses enclosing provider locale');
  assert.equal(await evaluate('window.__closureRecognition[0].interimResults'), true);
  const transcript = results => evaluate(`window.__closureRecognition[0].onresult({results:
    ${JSON.stringify(results)}.map(([text, isFinal]) => Object.assign([{transcript:text}], {isFinal}))
  })`);
  await transcript([['bonjour', false]]);
  await waitFor(`${preview}?.textContent === 'bonjour'`);
  assert.equal(await evaluate(`${voiceField}.value`), '', 'partial transcript never enters committed draft');
  // This is the existing adjacent preview, NOT an inline-at-caret ghost parity assertion.
  await transcript([['bonjour', true]]);
  await waitFor(`${voiceField}.value === 'bonjour'`);
  await transcript([['bonjour', true], ['suite', false]]);
  await waitFor(`${preview}?.textContent === 'suite'`);
  assert.equal(await evaluate(`${voiceField}.value`), 'bonjour', 'replayed finalized slot inserts only once');
  await evaluate(`${voiceButton}.click()`);
  await waitFor(`${voice}.querySelector('[role="status"]').textContent === 'Ready'`);
  await waitFor(`!${preview}`);
  assert.equal(await evaluate(`${voiceField}.value`), 'bonjour', 'stop preserves finalized draft');

  await send('Page.removeScriptToEvaluateOnNewDocument', {identifier: mock.identifier});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.SpeechRecognition = undefined;
    window.webkitSpeechRecognition = undefined;
  `});
  await send('Page.navigate', {url});
  await waitFor(voice);
  await waitFor(`${voice}.querySelector('[role="status"]').textContent === 'This browser has no speech recognition'`);
  assert.equal(await evaluate(`${voiceButton}.getAttribute('aria-disabled')`), 'true', 'unsupported dictation stays off');
  await evaluate(`${voiceButton}.click()`);
  assert.equal(await evaluate(`${voiceField}.value`), '');
  assert.equal(await evaluate(`${voice}.querySelector('[role="status"]').textContent`), 'This browser has no speech recognition');
  assert.deepEqual(exceptions, []);
  console.log('ChatComposerInput closure: paste/handle/files and mocked locale, interim isolation, one-shot final, unsupported-off passed');
});
