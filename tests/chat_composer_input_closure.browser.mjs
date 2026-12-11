import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only: this suite does not assert pinned appearance or tokens.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8262'});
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
  assert.deepEqual(exceptions, []);
  console.log('ChatComposerInput closure: paste takeover, selection replacement, focus/get_value, pasted/dropped files passed');
});
