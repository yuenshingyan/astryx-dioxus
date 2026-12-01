// Tests the production Dioxus clipboard bridges in Chrome, without a showcase fixture.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = script => readFile(new URL(`../src/hooks/use_clipboard/${script}.js`, import.meta.url), 'utf8');
const [write, reset] = await Promise.all([source('write'), source('reset')]);

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`
    window.compileBridge = (win, code) => new (win.eval('(async () => {}).constructor'))('dioxus', code);
    window.exampleText = '  <sample>\\nCopié 📋\\t';
    window.frame = document.createElement('iframe');
    frame.setAttribute('allow', "clipboard-write 'none'");
    frame.setAttribute('sandbox', 'allow-scripts allow-same-origin');
    frame.srcdoc = '<button type="button">Copy</button><p>Keep this selection</p>';
    document.body.append(frame);
  `);
  await waitFor("!!frame.contentDocument?.querySelector('button')");
  assert.deepEqual(await evaluate(`(() => {
    const win = frame.contentWindow;
    const doc = win.document;
    const button = doc.querySelector('button');
    const run = compileBridge(win, ${JSON.stringify(write)});
    win.asyncCalls = 0;
    Object.defineProperty(win.navigator, 'clipboard', {value: {async writeText() { win.asyncCalls++; }}});
    win.copyCalls = 0;
    const originalCommand = doc.execCommand.bind(doc);
    doc.execCommand = (...args) => { win.copyCalls++; return originalCommand(...args); };
    win.pageCopies = 0;
    win.addEventListener('copy', () => win.pageCopies++);
    const setData = win.DataTransfer.prototype.setData;
    win.DataTransfer.prototype.setData = function(type, text) {
      win.written = [type, text];
      return setData.call(this, type, text);
    };
    win.runCopy = () => run({recv: async () => exampleText});
    button.onclick = async () => {
      const selection = win.getSelection();
      selection.selectAllChildren(doc.querySelector('p'));
      const before = selection.toString();
      const length = doc.querySelectorAll('*').length;
      const success = await win.runCopy();
      win.result = [success, win.written, doc.activeElement === button,
        selection.toString() === before, doc.querySelectorAll('*').length === length];
    };
    return [(doc.permissionsPolicy ?? doc.featurePolicy).allowsFeature('clipboard-write'), win.navigator.userActivation.isActive];
  })()`), [false, false]);
  assert.equal(await evaluate('frame.contentWindow.runCopy()'), false);
  assert.equal(await evaluate('frame.contentWindow.copyCalls'), 0);

  const [x, y] = await evaluate(`(() => {
    const outer = frame.getBoundingClientRect();
    const button = frame.contentDocument.querySelector('button').getBoundingClientRect();
    return [outer.left + frame.clientLeft + button.left + button.width / 2,
      outer.top + frame.clientTop + button.top + button.height / 2];
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', x, y, clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', x, y, clickCount: 1});
  await waitFor('!!frame.contentWindow.result');
  const text = await evaluate('exampleText');
  const successfulCopy = [true, ['text/plain', text], true, true, true];
  assert.deepEqual(await evaluate('frame.contentWindow.result'), successfulCopy);
  assert.deepEqual(await evaluate('[frame.contentWindow.asyncCalls, frame.contentWindow.copyCalls, frame.contentWindow.pageCopies]'), [0, 1, 0]);
  await evaluate('frame.contentWindow.result = null');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor('!!frame.contentWindow.result');
  assert.deepEqual(await evaluate('frame.contentWindow.result'), successfulCopy);
  assert.equal(await evaluate('frame.contentWindow.copyCalls'), 2);

  assert.deepEqual(await evaluate(`(async () => {
    const run = compileBridge(window, ${JSON.stringify(write)});
    let mode = 'async', written, commands = 0;
    Object.defineProperty(document, 'permissionsPolicy', {value: {allowsFeature: () => !mode.startsWith('no-')}});
    Object.defineProperty(navigator, 'userActivation', {value: {isActive: true}});
    Object.defineProperty(navigator, 'clipboard', {value: {async writeText(text) {
      if (mode === 'denied') throw new DOMException('clipboard permission', 'NotAllowedError');
      if (mode === 'error') throw new Error('clipboard unavailable');
      written = text;
    }}});
    document.execCommand = () => {
      commands++;
      if (mode === 'no-event') return true;
      const event = new ClipboardEvent('copy', {clipboardData: new DataTransfer(), cancelable: true});
      window.dispatchEvent(event);
      written = event.clipboardData.getData('text/plain');
      return mode !== 'no-copy';
    };
    const results = [];
    for (mode of ['async', 'error', 'denied', 'no-event', 'no-copy']) {
      written = null;
      results.push([await run({recv: async () => exampleText}), written, commands]);
    }
    // Outside the command, ordinary page copy events must not be intercepted.
    const ordinary = new ClipboardEvent('copy', {clipboardData: new DataTransfer(), cancelable: true});
    window.dispatchEvent(ordinary);
    return [results, ordinary.defaultPrevented];
  })()`), [[[true, text, 0], [false, null, 0], [true, text, 1], [false, null, 2], [false, text, 3]], false]);

  assert.deepEqual(await evaluate(`(async () => {
    const run = compileBridge(window, ${JSON.stringify(reset)});
    let nextId = 0, now = 0;
    const timers = new Map();
    window.setTimeout = (fire, delay) => { timers.set(++nextId, {fire, at: now + delay}); return nextId; };
    window.clearTimeout = id => timers.delete(id);
    const advance = async to => {
      now = to;
      for (const timer of timers.values()) if (timer.at <= now) timer.fire();
      await Promise.resolve();
      await Promise.resolve();
    };
    const start = async delay => {
      let cancel, first = true;
      const cancelled = new Promise(resolve => { cancel = resolve; });
      const done = run({recv: () => {
        if (!first) return cancelled;
        first = false;
        return Promise.resolve(delay);
      }});
      await Promise.resolve();
      return {done, cancel};
    };
    const first = await start(2000);
    await advance(1500);
    const beforeRecopy = timers.size;
    first.cancel(false);
    await first.done;
    const replacement = await start(2000);
    await advance(2000);
    const atOriginalDeadline = [...timers.values()].map(timer => timer.at);
    await advance(3500);
    await replacement.done;
    const afterExpiry = timers.size;
    const custom = await start(400);
    const customDeadline = [...timers.values()].map(timer => timer.at);
    custom.cancel(false);
    await custom.done;
    return [beforeRecopy, atOriginalDeadline, afterExpiry, customDeadline, timers.size];
  })()`), [1, [3500], 0, [3900], 0]);
  assert.deepEqual(exceptions, []);
});
