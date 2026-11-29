import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {setImmediate} from 'node:timers/promises';
import {runInNewContext} from 'node:vm';

const script = readFileSync(new URL('../src/radio_list/sync_radios.js', import.meta.url), 'utf8');
const form = new EventTarget();
const group = new EventTarget();
const radio = (owner, controlled, checked) => ({
  matches: () => controlled,
  closest: () => owner,
  getAttribute(name) { return name === 'aria-disabled' && this.isDisabled ? 'true' : null; },
  dataset: {radioChecked: String(checked)},
  isDisabled: true,
  checked,
});
const selected = radio(group, true, true);
const unselected = radio(group, true, false);
const unmanaged = radio(group, false, false);
const nested = radio(new EventTarget(), true, false);
group.closest = selector => selector === 'form' ? form : null;
group.querySelectorAll = () => [selected, unselected, nested];

let dispose;
const untilDisposed = new Promise(resolve => { dispose = resolve; });
let receiveCount = 0;
const timers = new Set();
const flush = () => {
  for (const run of timers) {
    timers.delete(run);
    run();
  }
};
const done = runInNewContext(`(async () => { ${script} })()`, {
  dioxus: {recv: () => receiveCount++ === 0 ? Promise.resolve('group-id') : untilDisposed},
  CSS: {escape: value => value},
  document: {querySelector: () => group},
  MutationObserver: class { observe() {} disconnect() {} },
  setTimeout: run => { timers.add(run); return run; },
  clearTimeout: run => timers.delete(run),
});
await setImmediate();

assert.equal(form.dispatchEvent(new Event('reset', {cancelable: true})), true);
// Stand in for the native default action, which runs after reset dispatch.
selected.checked = false;
unselected.checked = true;
unmanaged.checked = true;
nested.checked = true;
assert.equal(selected.checked, false, 'does not run during reset dispatch');
flush();
assert.deepEqual([selected.checked, unselected.checked, unmanaged.checked, nested.checked], [true, false, true, true]);

const dispatchFromRadio = (type, radio) => {
  const event = new Event(type, {cancelable: true});
  Object.defineProperty(event, 'target', {value: radio});
  return group.dispatchEvent(event);
};
assert.equal(dispatchFromRadio('click', unselected), false, 'owned aria-disabled activation is canceled');
assert.equal(dispatchFromRadio('click', unmanaged), true, 'unmanaged inputs are not guarded');
assert.equal(dispatchFromRadio('click', nested), true, 'nested groups retain control');
unselected.checked = true;
selected.checked = false;
dispatchFromRadio('change', unselected);
assert.deepEqual([selected.checked, unselected.checked], [true, false], 'uncancelable change restores checkedness immediately');

unselected.isDisabled = false;
assert.equal(dispatchFromRadio('click', unselected), true, 'enabled radios keep native activation');
unselected.checked = true;
selected.checked = false;
dispatchFromRadio('change', unselected);
assert.equal(unselected.checked, true, 'enabled changes give the caller time to accept selection');
flush();
assert.deepEqual([selected.checked, unselected.checked], [true, false], 'a rejected selection is reconciled');
unselected.isDisabled = true;

form.dispatchEvent(new Event('reset'));
assert.equal(timers.size, 1);
dispose();
await done;
assert.equal(timers.size, 0, 'unmount cancels queued reconciliation');
form.dispatchEvent(new Event('reset'));
assert.equal(timers.size, 0, 'unmount removes the reset listener');
assert.equal(dispatchFromRadio('click', unselected), true, 'unmount removes the click guard');
console.log('RadioList: disabled activation, deferred reset reconciliation, ownership boundaries, and cleanup passed');
