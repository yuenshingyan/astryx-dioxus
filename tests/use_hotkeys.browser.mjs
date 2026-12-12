// Node 22+ against a running showcase with UseHotkeysExamples mounted and an isolated Chrome CDP endpoint.
import assert from 'node:assert/strict';

const endpoint = process.env.CDP_URL ?? 'http://127.0.0.1:9222';
const target = await (await fetch(`${endpoint}/json/new?about:blank`, {method: 'PUT'})).json();
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.onopen = resolve;
  socket.onerror = reject;
});

let serial = 0;
const pending = new Map();
const errors = [];
socket.onmessage = ({data}) => {
  const message = JSON.parse(data);
  if (message.method === 'Runtime.exceptionThrown') errors.push(message.params);
  const request = pending.get(message.id);
  if (!request) return;
  pending.delete(message.id);
  clearTimeout(request.timer);
  if (message.error) request.reject(new Error(JSON.stringify(message.error)));
  else request.resolve(message.result);
};

function send(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++serial;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`CDP timeout: ${method}`));
    }, 15_000);
    pending.set(id, {resolve, reject, timer});
    socket.send(JSON.stringify({id, method, params}));
  });
}

async function evaluate(expression) {
  const result = await send('Runtime.evaluate', {expression, returnByValue: true});
  assert.equal(result.exceptionDetails, undefined, JSON.stringify(result.exceptionDetails));
  return result.result.value;
}

async function waitFor(expression) {
  const end = Date.now() + 15_000;
  while (Date.now() < end) {
    if (await evaluate(expression)) return;
    await new Promise(resolve => setTimeout(resolve, 25));
  }
  assert.fail(`Timed out: ${expression}`);
}

const press = (key, init = {}, target = 'window', preempt = false) =>
  evaluate(`(() => {
    const event = new KeyboardEvent('keydown', ${JSON.stringify({key, bubbles: true, cancelable: true, ...init})});
    if (${preempt}) event.preventDefault();
    (${target}).dispatchEvent(event);
    return event.defaultPrevented;
  })()`);
const byId = id => `document.getElementById(${JSON.stringify(id)})`;
const click = id => evaluate(`${byId(id)}.click()`);
const help = byId('hotkeys-help');
const search = byId('hotkeys-search');
const keySwitch = byId('hotkeys-single-keys');
const palette = `document.querySelector('dialog[aria-label="Project command palette"]')`;
const project = name => waitFor(`${byId('hotkeys-project')}.textContent === 'Project: ${name}'`);
const listenerCounts = () => evaluate('[window.__hotkeysAdded, window.__hotkeysRemoved]');

try {
  await send('Page.enable');
  await send('Runtime.enable');
  // /json/new creates a background target. Chrome can update activeElement there
  // without delivering focus events, so explicitly emulate an active page.
  await send('Emulation.setFocusEmulationEnabled', {enabled: true});
  await send('Page.bringToFront');
  for (const isApple of [true, false]) {
    const init = {ctrlKey: !isApple, metaKey: isApple};
    const opposite = {ctrlKey: isApple, metaKey: !isApple};
    const name = isApple ? 'Command + K' : 'Control + K';
    const {identifier} = await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
      // Prefer named client hints to the conflicting legacy value; fall back for Unknown.
      Object.defineProperty(navigator, 'platform', {value: 'Win32'});
      Object.defineProperty(navigator, 'userAgentData', {value: {platform: '${isApple ? 'macOS' : 'Unknown'}'}});
      window.__hotkeysAdded = 0;
      window.__hotkeysRemoved = 0;
      const add = window.addEventListener;
      const remove = window.removeEventListener;
      window.addEventListener = function(type, ...args) {
        if (type === 'keydown') ++window.__hotkeysAdded;
        return add.call(this, type, ...args);
      };
      window.removeEventListener = function(type, ...args) {
        if (type === 'keydown') ++window.__hotkeysRemoved;
        return remove.call(this, type, ...args);
      };
    })()`});
    await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
    await waitFor(`${byId('hotkeys-mod-display')}?.getAttribute('aria-label') === '${name}' && window.__hotkeysAdded > 0`);
    await send('Page.removeScriptToEvaluateOnNewDocument', {identifier});
    const baselineCounts = await listenerCounts();

    assert.equal(await press('K', opposite), false, 'does not match the wrong platform modifier');
    assert.equal(await press('k', {...init, altKey: true}), false, 'extra non-Shift modifier prevents matching');
    assert.equal(await press('k', init, 'window', true), true);
    assert.equal(await evaluate(`${palette}.dataset.open`), 'false', 'preempted event does not invoke the callback');
    assert.equal(await press('K', {...init, shiftKey: true}), true, 'case insensitive with optional Shift');
    await waitFor(`${palette}?.open`);
    assert.equal(await press('ArrowDown', {altKey: true}), false, 'palette suspends app navigation');
    await project('Atlas');
    assert.equal(await press('?'), false, 'palette suspends the separate help registration');
    assert.equal(await evaluate(`${help}.dataset.open`), 'false');
    await evaluate(`${palette}.dispatchEvent(new Event('cancel', {cancelable: true}))`);
    await waitFor(`!${palette}.open`);

    // A control outside the hook's showcase subtree proves this is window-wide,
    // not list/grid navigation tied to focus inside the registering component.
    const outside = byId('hotkeys-outside-control');
    await evaluate(`(() => {
      const button = document.createElement('button');
      button.id = 'hotkeys-outside-control';
      button.textContent = 'Unrelated control';
      document.body.append(button);
      button.focus();
      button.addEventListener('keydown', event => event.preventDefault(), {once: true});
    })()`);
    assert.equal(await press('ArrowDown', {altKey: true}, outside), true);
    await project('Atlas'); // target's preventDefault suppresses the window callback
    assert.equal(await press('ArrowDown', {}, outside), false, 'bare widget navigation is not registered');
    assert.equal(await press('ArrowDown', {altKey: true}, outside), true, 'global shortcut bubbles from an unrelated focused control');
    await project('Beacon');
    assert.equal(await evaluate(`document.activeElement === ${outside}`), true, 'global action does not move widget focus');
    await evaluate(`${outside}.remove()`);
    assert.equal(await press('ArrowDown', {altKey: true}), true);
    await project('Cedar'); // the second press uses the new closure, not the initial index
    assert.equal(await press('ArrowUp', {altKey: true}), true);
    await project('Beacon');

    // Dialog dismissal may restore focus to Search. Establish a fresh focus transition
    // on a focused document so activeElement alone cannot stand in for a focus event.
    assert.equal(await evaluate('document.hasFocus()'), true, 'CDP fixture has page focus before testing native focus ordering');
    await evaluate(`${search}.blur()`);
    assert.equal(await evaluate(`document.activeElement === ${search}`), false);
    assert.deepEqual(await evaluate(`(() => {
      const event = new KeyboardEvent('keydown', {key: '/', bubbles: true, cancelable: true});
      let didFocus = false;
      let preventedAtFocus = false;
      ${search}.addEventListener('focus', () => {
        didFocus = true;
        preventedAtFocus = event.defaultPrevented;
      }, {once: true});
      window.dispatchEvent(event);
      return [document.activeElement === ${search}, didFocus, preventedAtFocus];
    })()`), [true, true, true], 'search receives a fresh focus event only after the original event is prevented');
    assert.equal(await press('/', {}, search), false);
    assert.equal(await press('?', {shiftKey: true}, search), false);
    await send('Input.insertText', {text: '/?'});
    await waitFor(`${search}.value === '/?'`);
    await evaluate(`${search}.blur()`);

    // Event targets cover all typing surfaces, including an inherited editing host.
    assert.deepEqual(await evaluate(`(() => {
      const host = document.createElement('div');
      host.innerHTML = '<textarea></textarea><select><option>One</option></select><div contenteditable><span>edit</span></div>';
      document.body.append(host);
      const prevented = [...host.querySelectorAll('textarea,select,span')].map(target => {
        const event = new KeyboardEvent('keydown', {key: '?', bubbles: true, cancelable: true, shiftKey: true});
        target.dispatchEvent(event);
        return event.defaultPrevented;
      });
      host.remove();
      return prevented;
    })()`), [false, false, false]);
    assert.equal(await evaluate(`${help}.dataset.open`), 'false');

    assert.equal(await press('/', {shiftKey: true, code: 'Slash'}), true, 'produced slash still matches Search, even with Shift');
    assert.equal(await evaluate(`${help}.dataset.open`), 'false', 'Shift plus physical Slash does not substitute for produced question mark');
    await evaluate(`${search}.blur()`);
    assert.equal(await press('?', {shiftKey: true, code: 'KeyQ'}), true, 'produced question mark matches Help regardless of physical key code');
    await waitFor(`${help}.open`);
    assert.equal(await press('/', {code: 'Slash'}), false, 'search is suspended while help owns the keyboard');
    assert.equal(await press('k', init), false, 'help suspends the separate palette registration');
    assert.equal(await evaluate(`${palette}.dataset.open`), 'false');
    assert.equal(await press('ArrowDown', {altKey: true}), false, 'help suspends navigation without unmounting');
    await project('Beacon');
    await evaluate(`(() => {
      const field = document.createElement('textarea');
      field.id = 'hotkeys-modal-editor';
      ${help}.append(field);
      field.focus();
    })()`);
    const field = byId('hotkeys-modal-editor');
    assert.equal(await press('Escape', {isComposing: true}, field), false);
    assert.equal(await press('Escape', {keyCode: 229}, field), false);
    assert.equal(await evaluate(`${help}.dataset.open`), 'true');
    assert.equal(await press('Escape', {}, field), true, 'enabled in a typing target');
    await waitFor(`!${help}.open`);
    await evaluate(`${field}.remove()`);

    // The opt-in policy applies to every typing surface, not just textarea.
    for (const markup of [
      '<input>',
      '<textarea></textarea>',
      '<select><option>One</option></select>',
      '<div contenteditable><span>nested editor</span></div>',
    ]) {
      assert.equal(await press('?'), true, 'help registration resumes after dismissal');
      await waitFor(`${help}.open`);
      await evaluate(`(() => {
        const host = document.createElement('div');
        host.id = 'hotkeys-opt-in-host';
        host.innerHTML = ${JSON.stringify(markup)};
        ${help}.append(host);
      })()`);
      const typingTarget = `${byId('hotkeys-opt-in-host')}.querySelector('input,textarea,select,span')`;
      assert.equal(await press('Escape', {}, typingTarget), true, `allowInInputs permits Escape from ${markup}`);
      await waitFor(`!${help}.open`);
      await evaluate(`${byId('hotkeys-opt-in-host')}.remove()`);
    }
    assert.equal(await press('ArrowDown', {altKey: true}), true, 'navigation resumes on the same mounted hook');
    await project('Cedar');
    assert.deepEqual(await listenerCounts(), baselineCounts, 'modal suspend/resume never remounts or resubscribes the hook');

    await click('hotkeys-single-keys');
    await waitFor(`!${keySwitch}.checked`);
    assert.equal(await press('?'), false, 'user can opt out without unmounting');
    assert.equal(await press('/'), false);
    await click('hotkeys-single-keys');
    await waitFor(`${keySwitch}.checked`);
    assert.equal(await press('/'), true, 'same hook resumes handling the shortcut');
    assert.deepEqual(await listenerCounts(), baselineCounts, 'rerenders do not churn the listener');

    await click('hotkeys-toggle-examples');
    await waitFor(`!${search}`);
    assert.deepEqual(await listenerCounts(), [baselineCounts[0], baselineCounts[1] + 1]);
    assert.equal(await press('k', init), false, 'unmounted hook leaves no live listener');
    await click('hotkeys-toggle-examples');
    await waitFor(`${search} && window.__hotkeysAdded === ${baselineCounts[0] + 1}`);
    assert.deepEqual(await listenerCounts(), [baselineCounts[0] + 1, baselineCounts[1] + 1]);
    assert.equal(await press('k', init), true, 'exactly one listener restored for the remount');
    await waitFor(`${palette}.open`);
  }
  assert.deepEqual(errors, []);
  console.log('useHotkeys: platform/Kbd, input policy, modal priority and opt-out, native event ordering, punctuation and IME, current handlers, and listener lifetime.');
} finally {
  socket.close();
  await fetch(`${endpoint}/json/close/${target.id}`);
}
