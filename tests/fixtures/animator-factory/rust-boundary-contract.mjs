// Actual detached source + thin Rust JS boundary. Promise-provider stubs below
// check interop error routing only, not physics, DOM or native compositor behavior.
import assert from 'node:assert/strict';
import {
  createRustAnimator, rustAnimatorValues, animateRustAnimator, decayRustAnimator,
  setRustAnimator, snapshotRustAnimator, readRustAnimatorChannel, stopRustAnimator,
  destroyRustAnimator, attachRustAnimator,
} from '../../../src/animator/create_animator_dom.js';

const handle = createRustAnimator();
const rest = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
const zero = {x: 0, y: 0, scale: 0, rotate: 0, opacity: 0};
assert.deepEqual(snapshotRustAnimator(handle, false), rest);
assert.deepEqual(snapshotRustAnimator(handle, true), zero);
const finite = rustAnimatorValues(12, NaN, Infinity, -Infinity, -0);
assert.deepEqual(finite, {x: 12, opacity: -0});
setRustAnimator(handle, finite);
assert.deepEqual(snapshotRustAnimator(handle, false), rest, 'detached set is inert');
for (const channel of Object.keys(rest)) assert.equal(readRustAnimatorChannel(rest, channel), rest[channel]);
stopRustAnimator(handle);
attachRustAnimator(handle, null);
destroyRustAnimator(handle);
destroyRustAnimator(handle);
assert.deepEqual(snapshotRustAnimator(handle, false), rest);

const drain = () => new Promise(resolve => setImmediate(resolve));
for (const method of ['animate', 'decay']) {
  for (const outcome of ['fulfilled', 'rejected', 'thrown', 'thenable-twice']) {
    const calls = [], completions = [];
    const facade = {[method]: (...args) => {
      calls.push(args);
      if (outcome === 'thrown') throw new Error('External provider failed');
      if (outcome === 'rejected') return Promise.reject(new Error('External provider rejected'));
      if (outcome === 'thenable-twice') return {then(resolve, reject) { resolve(); reject(); resolve(); }};
      return Promise.resolve();
    }};
    const target = {x: 80}, velocity = {x: 900};
    if (method === 'animate') animateRustAnimator({animator: facade}, target, velocity, ok => completions.push(ok));
    else decayRustAnimator({animator: facade}, velocity, ok => completions.push(ok));
    await drain();
    assert.equal(calls.length, 1);
    assert.deepEqual(calls[0], method === 'animate' ? [target, {velocity}] : [velocity]);
    assert.deepEqual(completions, [!['rejected', 'thrown'].includes(outcome)], 'exactly one completion callback');
  }
  const calls = [];
  if (method === 'animate') animateRustAnimator(handle, {x: 200}, {}, ok => calls.push(ok));
  else decayRustAnimator(handle, {x: 1200}, ok => calls.push(ok));
  await drain();
  assert.deepEqual(calls, [true], 'destroyed actual source completes inertly');
}
console.log('Rust JS boundary: actual detached/destroyed source and finite values passed; eight structural promise-routing cases passed (not native motion proof).');
