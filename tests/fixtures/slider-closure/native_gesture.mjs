// Node-only boundary regression; the coordinator's slider browser suite must
// still verify actual Chromium native range events and Dioxus propagation.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const source = readFileSync(new URL('../../../src/slider/sync_slider.js', import.meta.url), 'utf8');
const start = source.indexOf('function guardNativeGesture(');
const end = source.indexOf("on('input',", start);
assert.ok(start >= 0 && end > start);
const listeners = new Map();
const thumb = {value: '100', dataset: {value: '25'}};
let isDisabled = false;
const controller = Function('track', 'thumbs', 'listen', 'disabled', `
  let gesture = {kind: 'touch', claimed: false};
  ${source.slice(source.indexOf('function sync()'), source.indexOf('function restore()'))}
  ${source.slice(start, end)}
  return state => { gesture = state; };
`)(
  {addEventListener(type, callback, options) { listeners.set(type, {callback, options}); }},
  [thumb], {signal: new AbortController().signal}, () => isDisabled,
);
const dispatch = (type, isTrusted, target = thumb) => {
  let isStopped = false;
  listeners.get(type).callback({isTrusted, target, stopImmediatePropagation() { isStopped = true; }});
  return isStopped;
};
for (const type of ['input', 'change']) {
  assert.equal(listeners.get(type).options.capture, true, 'guard must run before delegated owner handlers');
  assert.ok(listeners.get(type).options.signal instanceof AbortSignal, 'guard must be removed on cleanup');
  thumb.value = '100';
  assert.equal(dispatch(type, true), true, `native ${type} below hysteresis must not reach the owner`);
  assert.equal(thumb.value, '25', 'native jump must reset to the rendered value synchronously');
  thumb.value = '31';
  assert.equal(dispatch(type, false), false, 'controller reports must reach the owner');
  assert.equal(thumb.value, '31');
  assert.equal(dispatch(type, true, {}), false, 'unrelated targets must be untouched');
}
controller({kind: 'touch', settling: true});
assert.equal(dispatch('input', true), true, 'coast must retain custom gesture ownership');
controller(undefined);
thumb.value = '30';
assert.equal(dispatch('input', true), false, 'native assistive input outside gestures must remain supported');
assert.equal(thumb.value, '30');
isDisabled = true;
assert.equal(dispatch('input', true), true, 'disabled native input must not reach the owner');
assert.equal(thumb.value, '25');
console.log('Slider native gesture guard: capture, hysteresis, synthetic reports, coast, assistive input and cleanup registration passed');
