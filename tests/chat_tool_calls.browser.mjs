import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8222'});
  const group = `document.querySelector('#grouped-tool-calls button')`;
  const single = `document.querySelector('#single-tool-call')`;
  const detail = `${single}.querySelector('button')`;
  const streamedGroup = `${single}.querySelector('button[aria-controls^="astryx-tool-calls-"]')`;
  const panel = `document.getElementById(${group}.getAttribute('aria-controls'))`;
  const expandable = `document.querySelector('#expandable-tool-calls')`;
  await waitFor(`${group}?.getAttribute('aria-expanded') === 'false'`);
  assert.ok(await evaluate(`${panel}.hidden && ${group}.textContent.includes('Running')`));
  await evaluate(`${group}.focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:' ', code:'Space', windowsVirtualKeyCode:32, text:' '});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:' ', code:'Space', windowsVirtualKeyCode:32});
  await waitFor(`!${panel}.hidden`);
  await waitFor(`document.querySelector('#uncontrolled-tool-calls-request').textContent === 'Some(true)'`);
  assert.equal(await evaluate(`${group}.textContent`), '2 tool calls');
  await evaluate(`${group}.click()`);
  await waitFor(`${panel}.hidden && document.querySelector('#uncontrolled-tool-calls-request').textContent === 'Some(false)'`);
  assert.match(await evaluate(`${group}.textContent`), /Running.*edit.*formatDate\.ts.*2 tool calls/);
  assert.doesNotMatch(await evaluate(`${group}.textContent`), /read/);
  await evaluate(`${group}.click()`);
  await waitFor(`!${panel}.hidden`);

  // A controlled owner may reject the request: notifying is not an internal toggle.
  const frozen = `document.querySelector('#controlled-tool-calls button')`;
  assert.equal(await evaluate(`${frozen}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${frozen}.click()`);
  await waitFor(`document.querySelector('#controlled-tool-calls-request').textContent === 'Some(true)'`);
  assert.equal(await evaluate(`${frozen}.getAttribute('aria-expanded')`), 'false');
  assert.ok(await evaluate(`document.getElementById(${frozen}.getAttribute('aria-controls')).hidden`));
  assert.match(await evaluate(`${panel}.textContent`), /\+0/);
  await evaluate(`${detail}.click()`);
  await waitFor(`document.getElementById(${detail}.getAttribute('aria-controls'))?.textContent === 'Date formatter source'`);
  await evaluate(`${detail}.click()`);
  await waitFor(`!${detail}.hasAttribute('aria-controls')`);
  await evaluate(`${detail}.click()`);
  await waitFor(`${detail}.getAttribute('aria-expanded') === 'true'`);
  await evaluate(`globalThis.completedCallRow = ${detail}`);
  await evaluate(`document.querySelector('#append-tool-call').click()`);
  await waitFor(`${streamedGroup}?.getAttribute('aria-expanded') === 'false'`);
  assert.ok(await evaluate(`${single}.contains(globalThis.completedCallRow)`));
  assert.match(await evaluate(`${streamedGroup}.textContent`), /Running.*edit.*formatDate\.ts/);
  assert.doesNotMatch(await evaluate(`${streamedGroup}.textContent`), /Streamed calls/);
  await evaluate(`${streamedGroup}.click()`);
  await waitFor(`${streamedGroup}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${streamedGroup}.textContent`), 'Streamed calls');
  assert.ok(await evaluate(`${single}.contains(globalThis.completedCallRow) &&
    globalThis.completedCallRow.getAttribute('aria-expanded') === 'true' &&
    document.getElementById(globalThis.completedCallRow.getAttribute('aria-controls'))?.textContent === 'Date formatter source'`));

  await evaluate(`${streamedGroup}.click()`);
  await waitFor(`${streamedGroup}.getAttribute('aria-expanded') === 'false'`);

  // Verify the named recipes themselves, not unrelated status examples on the page.
  const section = `document.querySelector('#chat-tool-calls-examples')`;
  assert.equal(await evaluate(`${section}.querySelector('h2').textContent`), 'ChatToolCalls');
  const showcase = `${section}.querySelector('h2').nextElementSibling`;
  assert.match(await evaluate(`${showcase}.textContent`), /git diff --stat.*read.*formatDate\.ts.*edit/s);
  assert.equal(await evaluate(`${showcase}.querySelector('button').getAttribute('aria-expanded')`), 'true');
  const statuses = `Array.from(${section}.querySelectorAll('h3')).find(h => h.textContent === 'ChatToolCalls — Statuses').nextElementSibling`;
  assert.deepEqual(await evaluate(`Array.from(${statuses}.querySelectorAll('[data-status]'), el => el.dataset.status)`),
    ['pending', 'running', 'complete', 'error']);
  assert.equal(await evaluate(`${statuses}.querySelector('button').getAttribute('aria-expanded')`), 'true');
  assert.ok(await evaluate(`Array.from(${statuses}.querySelectorAll('[data-status]')).every(el => el.getBoundingClientRect().height > 0 && el.closest('[hidden]') === null)`));

  // Simple: the inline call stays visible while only the three-call group toggles.
  const simple = `Array.from(${section}.querySelectorAll('h3')).find(h => h.textContent === 'ChatToolCalls — Simple').nextElementSibling`;
  const simpleCalls = `${simple}.querySelectorAll('.astryx-chat-tool-calls')`;
  const inlineSimple = `${simpleCalls}[0]`;
  const groupedSimple = `${simpleCalls}[1]`;
  const simpleHeader = `${groupedSimple}.querySelector('button')`;
  const simplePanel = `document.getElementById(${simpleHeader}.getAttribute('aria-controls'))`;
  assert.equal(await evaluate(`${simpleCalls}.length`), 2);
  assert.equal(await evaluate(`${inlineSimple}.querySelector('button, [aria-expanded]')`), null);
  assert.match(await evaluate(`${inlineSimple}.textContent`), /bash.*git status.*1\.2s/);
  assert.equal(await evaluate(`${simpleHeader}.getAttribute('aria-expanded')`), 'true');
  assert.equal(await evaluate(`${simpleHeader}.textContent`), '3 tool calls');
  assert.equal(await evaluate(`${simplePanel}.hidden`), false);
  assert.deepEqual(await evaluate(`Array.from(${simplePanel}.querySelectorAll('.astryx-chat-tool-calls__row'), row => ({
    name: row.querySelector('.astryx-chat-tool-calls__name').textContent,
    target: row.querySelector('.astryx-chat-tool-calls__target').textContent,
    status: row.querySelector('[data-status]').dataset.status,
    added: row.querySelector('.astryx-chat-tool-calls__added')?.textContent ?? null,
    removed: row.querySelector('.astryx-chat-tool-calls__removed')?.textContent ?? null,
    duration: row.lastElementChild.textContent,
  }))`), [
    {name: 'read', target: 'src/components/DataGrid.tsx', status: 'complete', added: null, removed: null, duration: '30ms'},
    {name: 'edit', target: 'src/components/DataGrid.tsx', status: 'complete', added: '+24', removed: '-8', duration: '85ms'},
    {name: 'edit', target: 'src/components/DataGrid.test.tsx', status: 'complete', added: '+45', removed: null, duration: '60ms'},
  ]);
  await evaluate(`${simpleHeader}.click()`);
  await waitFor(`${simplePanel}.hidden && ${simpleHeader}.getAttribute('aria-expanded') === 'false'`);
  assert.match(await evaluate(`${simpleHeader}.textContent`), /edit.*src\/components\/DataGrid\.test\.tsx.*3 tool calls/);
  assert.ok(await evaluate(`${inlineSimple}.getBoundingClientRect().height > 0 && !${inlineSimple}.closest('[hidden]')`));
  await evaluate(`${simpleHeader}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${simpleHeader}`));
  // Native buttons need Enter's text event for CDP's default activation path.
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`!${simplePanel}.hidden && ${simpleHeader}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${simplePanel}.querySelector('.astryx-chat-tool-calls__removed').textContent`), '-8');

  const expandableRows = `Array.from(${expandable}.querySelectorAll('button[aria-expanded]'))`;
  const diffRow = `${expandableRows}.find(button => button.textContent.includes('formatDate.ts'))`;
  const commandRow = `${expandableRows}.find(button => button.textContent.includes('yarn test'))`;
  const result = row => `document.getElementById(${row}.getAttribute('aria-controls'))`;
  assert.equal(await evaluate(`${diffRow}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${commandRow}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${expandable}.querySelectorAll('.astryx-chat-tool-calls__detail').length`), 0);
  await evaluate(`${diffRow}.click()`);
  await waitFor(`${result(diffRow)}?.querySelector('[data-diff="added"]') !== null && ${diffRow}.getAttribute('aria-expanded') === 'true'`);
  assert.ok(await evaluate(`${result(diffRow)}.querySelector('[data-diff="removed"]') !== null`));
  assert.match(await evaluate(`${result(diffRow)}.textContent`), /Intl\.DateTimeFormat/);
  assert.equal(await evaluate(`${commandRow}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${commandRow}.click()`);
  await waitFor(`${result(commandRow)}?.textContent.includes('14 passed')`);
  assert.match(await evaluate(`${result(commandRow)}.textContent`), /Test Suites: 2 passed, 2 total/);
  await evaluate(`${diffRow}.click()`);
  await waitFor(`!${diffRow}.hasAttribute('aria-controls')`);
  assert.equal(await evaluate(`${expandable}.querySelector('[data-diff="added"]')`), null);
  assert.equal(await evaluate(`${commandRow}.getAttribute('aria-expanded')`), 'true');
  await evaluate(`${commandRow}.click()`);
  await waitFor(`${expandable}.querySelectorAll('.astryx-chat-tool-calls__detail').length === 0`);
  assert.deepEqual(exceptions, []);
  console.log('ChatToolCalls: preview, keyboard disclosure, metadata, streaming identity, diff and command output passed');
});
