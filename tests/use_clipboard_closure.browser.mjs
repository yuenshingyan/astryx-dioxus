// Boundary tests of the production bridges; no browser, OS clipboard, or Rust UI is simulated.
// Real trusted gesture/policy coverage remains in use_clipboard.browser.mjs.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import vm from 'node:vm';

const bridge = async name => readFile(new URL(`../src/hooks/use_clipboard/${name}.js`, import.meta.url), 'utf8');
const [writeSource, resetSource] = await Promise.all([bridge('write'), bridge('reset')]);
const text = '  Copié 📋\n<value>\t';

function writer({allowed = true, active = true, asyncWrite, command = 'success', policyName = 'permissionsPolicy'} = {}) {
  const listeners = new Set();
  const calls = {async: [], command: [], payload: [], removed: 0, logs: []};
  const context = vm.createContext({
    console: Object.fromEntries(['log', 'warn', 'error', 'info', 'debug'].map(level =>
      [level, (...args) => calls.logs.push([level, ...args])])),
    DOMException,
    navigator: {
      userActivation: {isActive: active},
      ...(asyncWrite ? {clipboard: {writeText: async value => {
        calls.async.push(value);
        return asyncWrite();
      }}} : {}),
    },
    document: {
      [policyName]: {allowsFeature: feature => {
        assert.equal(feature, 'clipboard-write');
        return allowed;
      }},
      execCommand: name => {
        calls.command.push(name);
        if (command === 'throw') throw new Error('copy command refused');
        if (command !== 'no-event') {
          const event = {
            clipboardData: command === 'no-data' ? null : {setData: (type, value) => calls.payload.push([type, value])},
            preventDefault() { this.prevented = true; },
            stopImmediatePropagation() { this.stopped = true; },
          };
          for (const listener of listeners) listener(event);
          if (command !== 'no-data') {
            assert.equal(event.prevented, true);
            assert.equal(event.stopped, true);
          }
        }
        return command !== 'false';
      },
    },
    window: {
      addEventListener: (name, listener, capture) => {
        assert.equal(name, 'copy');
        assert.equal(capture, true);
        listeners.add(listener);
      },
      removeEventListener: (name, listener, capture) => {
        assert.equal(name, 'copy');
        assert.equal(capture, true);
        assert.equal(listeners.delete(listener), true);
        calls.removed++;
      },
    },
    dioxus: {recv: async () => text},
  });
  return {run: () => vm.runInContext(`(async () => {${writeSource}\n})()`, context), calls, listeners};
}

test('async_success_returns_true_without_copy_command', async () => {
  const fixture = writer({asyncWrite: async () => {}});
  assert.equal(await fixture.run(), true);
  assert.deepEqual(fixture.calls.async, [text]);
  assert.deepEqual(fixture.calls.command, []);
});

test('policy_or_missing_api_fallback_requires_command_and_writable_event', async () => {
  for (const policyName of ['permissionsPolicy', 'featurePolicy']) {
    for (const command of ['success', 'false', 'no-event', 'no-data', 'throw']) {
      const fixture = writer({allowed: false, policyName, command, asyncWrite: async () => {}});
      assert.equal(await fixture.run(), command === 'success', `${policyName}: ${command}`);
      assert.deepEqual(fixture.calls.async, []);
      assert.deepEqual(fixture.calls.command, ['copy']);
      assert.equal(fixture.listeners.size, 0);
      assert.equal(fixture.calls.removed, 1);
      if (command === 'success') assert.deepEqual(fixture.calls.payload, [['text/plain', text]]);
    }
  }
  const unavailable = writer();
  assert.equal(await unavailable.run(), true);
  assert.deepEqual(unavailable.calls.payload, [['text/plain', text]]);
});

test('permission_rejection_falls_back_only_while_gesture_is_active', async () => {
  for (const active of [true, false]) {
    const fixture = writer({active, asyncWrite: async () => {
      throw new DOMException('Permission refused', 'NotAllowedError');
    }});
    assert.equal(await fixture.run(), active);
    assert.deepEqual(fixture.calls.async, [text]);
    assert.deepEqual(fixture.calls.command, active ? ['copy'] : []);
    assert.equal(fixture.listeners.size, 0);
  }
  const inactive = writer({allowed: false, active: false});
  assert.equal(await inactive.run(), false);
  assert.deepEqual(inactive.calls.command, []);
  assert.equal(inactive.calls.removed, 0);
});

test('other_rejections_are_false_without_fallback_or_logging', async () => {
  for (const error of [new Error('Unavailable'), new DOMException('Denied', 'SecurityError')]) {
    const fixture = writer({asyncWrite: async () => { throw error; }});
    assert.equal(await fixture.run(), false);
    assert.deepEqual(fixture.calls.command, []);
    assert.deepEqual(fixture.calls.logs, []);
    assert.equal(fixture.listeners.size, 0);
  }
});

function clock() {
  let now = 0, nextId = 0;
  const timers = new Map();
  const start = async delay => {
    let first = true, cancel;
    const cancellation = new Promise(resolve => { cancel = resolve; });
    const context = vm.createContext({
      dioxus: {recv: () => {
        if (!first) return cancellation;
        first = false;
        return Promise.resolve(delay);
      }},
      setTimeout: (fire, duration) => {
        timers.set(++nextId, {fire, at: now + duration});
        return nextId;
      },
      clearTimeout: id => timers.delete(id),
    });
    const done = vm.runInContext(`(async () => {${resetSource}\n})()`, context);
    await new Promise(resolve => setImmediate(resolve));
    return {done, cancel};
  };
  const advance = async time => {
    now = time;
    for (const timer of timers.values()) if (timer.at <= now) timer.fire();
    // Drain the cross-context Promise.race and its finally block.
    await new Promise(resolve => setImmediate(resolve));
  };
  return {start, advance, timers};
}

test('reset_bridge_replacement_waits_full_window_and_disposal_clears_timer', async () => {
  const {start, advance, timers} = clock();
  const original = await start(2000);
  await advance(1500);
  assert.equal(timers.size, 1);
  original.cancel(false);
  await original.done;
  assert.equal(timers.size, 0);
  const replacement = await start(2000);
  await advance(2000);
  assert.deepEqual([...timers.values()].map(timer => timer.at), [3500]);
  await advance(3499);
  assert.equal(timers.size, 1);
  await advance(3500);
  assert.equal(await replacement.done, null);
  assert.equal(timers.size, 0);
  const custom = await start(400);
  assert.deepEqual([...timers.values()].map(timer => timer.at), [3900]);
  custom.cancel(false);
  await custom.done;
  assert.equal(timers.size, 0);
  await advance(5000);
  assert.equal(timers.size, 0);
});
