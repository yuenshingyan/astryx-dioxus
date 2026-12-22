// Thin typed boundary over the shipped source factory; no animation behavior lives here.
import {createAttachableAnimator} from './create_animator.js';

export function createRustAnimator() {
  return createAttachableAnimator();
}

export function rustAnimatorValues(x, y, scale, rotate, opacity) {
  const values = {};
  for (const [channel, value] of Object.entries({x, y, scale, rotate, opacity})) {
    if (Number.isFinite(value)) values[channel] = value;
  }
  return values;
}

// The Rust once-closure is called on every exit, including synchronous source errors.
// Dropping the Rust future does not remove this callback or cancel the source promise.
function complete(operation, callback) {
  let is_completed = false;
  const finish = is_success => {
    if (is_completed) return;
    is_completed = true;
    callback(is_success);
  };
  try {
    Promise.resolve(operation()).then(() => finish(true), () => finish(false));
  } catch {
    finish(false);
  }
}

export function animateRustAnimator(handle, target, velocity, callback) {
  complete(() => handle.animator.animate(target, {velocity}), callback);
}

export function decayRustAnimator(handle, velocity, callback) {
  complete(() => handle.animator.decay(velocity), callback);
}

export function setRustAnimator(handle, values) {
  handle.animator.set(values);
}

export function snapshotRustAnimator(handle, is_velocity) {
  return is_velocity ? handle.animator.getVelocity() : handle.animator.get();
}

export function readRustAnimatorChannel(snapshot, channel) {
  return snapshot[channel];
}

export function stopRustAnimator(handle) {
  handle.animator.stop();
}

export function destroyRustAnimator(handle) {
  handle.animator.destroy();
}

export function attachRustAnimator(handle, element) {
  handle.attach(element);
}
