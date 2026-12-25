// Drive the real Rust factory and AnimatorFuture via a structural style/clock/WAAPI host.
import assert from 'node:assert/strict';
import {createAnimator} from '../rust-runtime-contracts/factory.mjs';

function host(outcome) {
  let now = 0, nextTimer = 0, failStyleRead = false;
  const calls = [], timers = new Map(), properties = new Map();
  const style = {
    getPropertyValue(name) {
      if (failStyleRead && name === 'translate') throw new Error('External style read failed');
      return properties.get(name) ?? '';
    },
    getPropertyPriority: () => '',
    setProperty: (name, value) => { properties.set(name, value); },
    removeProperty(name) {
      const value = properties.get(name) ?? '';
      properties.delete(name);
      return value;
    },
  };
  const view = {
    devicePixelRatio: 1, performance: {now: () => now},
    getComputedStyle: () => style, matchMedia: () => ({matches: false}), queueMicrotask,
    setTimeout(callback) { timers.set(++nextTimer, callback); return nextTimer; },
    clearTimeout(id) { timers.delete(id); },
  };
  const element = {
    style, ownerDocument: {defaultView: view}, closest: () => null,
    animate(frames, options) {
      calls.push({frames, options});
      if (outcome === 'thrown') throw new Error('External animation creation failed');
      const ready = outcome === 'thenable-twice'
        ? Promise.resolve({then(resolve, reject) { resolve(); reject(); resolve(); }})
        : Promise.resolve();
      return {startTime: now, get currentTime() { return now; }, ready, cancel() {}};
    },
  };
  return {element, calls, finish() {
    now += 120_000;
    failStyleRead = outcome === 'rejected';
    try {
      const entry = timers.entries().next().value;
      assert.ok(entry, 'Rust scheduled a compositor completion check');
      timers.delete(entry[0]);
      entry[1]();
    } finally { failStyleRead = false; }
  }};
}

const handle = createAnimator();
const rest = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
const zero = {x: 0, y: 0, scale: 0, rotate: 0, opacity: 0};
const finiteAndInvalid = {x: 12, y: NaN, scale: Infinity, rotate: -Infinity, opacity: -0};
assert.deepEqual(handle.snapshot(false), rest);
assert.deepEqual(handle.snapshot(true), zero);
handle.set(finiteAndInvalid);
assert.deepEqual(handle.snapshot(false), rest, 'detached set is inert');
handle.stop();
handle.attach(null);
handle.destroy();
handle.destroy();
assert.deepEqual(handle.snapshot(false), rest);

// Exercise actual input filtering. A bridge that silently drops every value
// cannot pass: the two finite writes must arrive, including signed zero.
const attached = createAnimator();
try {
  attached.attach(host().element);
  attached.set({y: 7, scale: 2, rotate: 30});
  attached.set(finiteAndInvalid);
  assert.deepEqual(attached.snapshot(false), {x: 12, y: 7, scale: 2, rotate: 30, opacity: -0});
} finally {
  attached.destroy();
  attached.free();
}

const drain = () => new Promise(resolve => setImmediate(resolve));
const outcomes = ['fulfilled', 'rejected', 'thrown', 'thenable-twice'];
for (const method of ['animate', 'decay']) {
  const launch = owner => method === 'animate' ? owner.animate({x: 80}, {x: 900}) : owner.decay({x: 900});
  for (const outcome of outcomes) {
    const source = host(outcome);
    const owner = createAnimator();
    try {
      owner.attach(source.element);
      const completions = [];
      const finished = launch(owner).then(
        value => { assert.equal(value, undefined); completions.push(true); },
        error => { assert.match(error.message, /operation failed/); completions.push(false); },
      );
      assert.equal(source.calls.length, 1, 'Rust called host animation exactly once');
      const [{frames, options}] = source.calls;
      assert.equal(options.fill, 'both');
      assert.equal(frames[0].translate, '0px');
      if (method === 'animate') assert.equal(frames.at(-1).translate, '80px');
      if (outcome !== 'thrown') {
        assert.ok(Math.abs(owner.snapshot(true).x - 900) < 1e-6, 'release velocity reaches the Rust track');
        await drain();
        assert.deepEqual(completions, [], 'host readiness cannot settle an in-flight Rust operation');
        source.finish();
      }
      await drain();
      assert.deepEqual(completions, [!['rejected', 'thrown'].includes(outcome)], 'exactly one completion callback');
      await finished;
      owner.stop();
      owner.stop();
      await drain();
      assert.equal(completions.length, 1, 'later lifecycle calls cannot settle it twice');
    } finally {
      owner.destroy();
      owner.free();
    }
  }
  const calls = [];
  launch(handle).then(() => calls.push(true), () => calls.push(false));
  await drain();
  assert.deepEqual(calls, [true], 'destroyed actual source completes inertly');
}
handle.free();
console.log('Rust factory boundary: detached/destroyed state, finite writes and eight host completion cases passed.');
