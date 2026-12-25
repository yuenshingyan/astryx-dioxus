// Rust WASM factory in Node without a DOM: no native or component SSR claim.
import assert from 'node:assert/strict';

assert.equal(typeof window, 'undefined');
assert.equal(typeof document, 'undefined');
const factory = await import('../rust-runtime-contracts/factory.mjs');
assert.deepEqual(Object.keys(factory).sort(), ['createAnimator', 'createAttachableAnimator']);
assert.equal(typeof factory.createAnimator, 'function');
assert.equal(typeof factory.createAttachableAnimator, 'function');
const rest = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
const zero = {x: 0, y: 0, scale: 0, rotate: 0, opacity: 0};
const pair = factory.createAttachableAnimator();
const {animator, attach} = pair;
try {
  assert.deepEqual(Object.keys(pair).sort(), ['animator', 'attach']);
  assert.deepEqual(Object.keys(animator).sort(),
    ['animate', 'decay', 'destroy', 'get', 'getVelocity', 'set', 'stop']);
  for (const method of Object.values(animator)) assert.equal(typeof method, 'function');
  assert.equal(typeof attach, 'function');
  assert.deepEqual(animator.get(), rest);
  assert.deepEqual(animator.getVelocity(), zero);
  const methods = Object.values(animator);
  for (const values of [{x: 80, scale: 2, opacity: 0}, {}, {width: 20, scaleX: 3, y: NaN}]) {
    animator.set(values);
    assert.equal(await animator.animate(values, {velocity: {x: 900}}), undefined);
    assert.equal(await animator.decay(values), undefined);
    animator.stop();
    attach(null);
    assert.equal(pair.animator, animator);
    assert.deepEqual(Object.values(animator), methods);
    assert.deepEqual(animator.get(), rest);
    assert.deepEqual(animator.getVelocity(), zero);
  }
  animator.destroy();
  animator.destroy();
  attach(null);
  // A destroyed owner must not reactivate even if passed a non-null host.
  attach({get style() { assert.fail('a destroyed factory must not inspect the host'); }});
  animator.set({x: 100, y: 50, scale: 2, rotate: 90, opacity: 0});
  assert.equal(await animator.animate({x: 100}), undefined);
  assert.equal(await animator.decay({x: 900, rotate: 90}), undefined);
  animator.stop();
  assert.deepEqual(animator.get(), rest);
  assert.deepEqual(animator.getVelocity(), zero);
  assert.equal(typeof window, 'undefined');
  assert.equal(typeof document, 'undefined');
} finally {
  animator.destroy();
}
console.log('Real factory imports without DOM; inactive attachable identity, methods, rest, zero velocity, void promises and permanent destruction passed. Hook SSR remains untested.');
