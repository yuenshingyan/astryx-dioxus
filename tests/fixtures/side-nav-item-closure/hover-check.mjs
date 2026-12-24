// Deterministic shared hover-controller checks, not native input or motion proof.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const source = await readFile(new URL('../../../src/hooks/use_menu_hover.js', import.meta.url), 'utf8');
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;

async function check(guard, detail, elapsed, expectedPin) {
  class Element extends EventTarget {
    dataset = {showDelay:'150', hideDelay:'200', ...(guard === undefined ? {} : {clickGuardMs:guard})};
    isConnected = true;
    isOpen = false;
    listeners = new Map();
    contains(node) { return this === node; }
    matches() { return this.isOpen; }
    addEventListener(name, callback, options) {
      super.addEventListener(name, callback, options);
      this.listeners.set(callback, name);
    }
    removeEventListener(name, callback, options) {
      super.removeEventListener(name, callback, options);
      this.listeners.delete(callback);
    }
  }
  let now = 0;
  let nextId = 0;
  const timers = new Map();
  const tick = amount => {
    const end = now + amount;
    while (true) {
      const next = [...timers].filter(([, timer]) => timer.at <= end).sort((a,b) => a[1].at-b[1].at)[0];
      if (!next) break;
      timers.delete(next[0]); now = next[1].at; next[1].callback();
    }
    now = end;
  };
  const panel = new Element();
  const trigger = new Element();
  const document = new Element();
  document.getElementById = id => id === 'panel' ? panel : id === 'panel-trigger' ? trigger : null;
  const sent = [];
  let dispose;
  let first = true;
  const closed = new Promise(resolve => { dispose = resolve; });
  const dioxus = {
    recv: () => { if (first) { first = false; return Promise.resolve('panel'); } return closed; },
    send: next => { sent.push(next); panel.isOpen = next; },
  };
  const task = new AsyncFunction('dioxus','document','Node','matchMedia','performance','setTimeout','clearTimeout', source)(
    dioxus, document, Element, () => ({matches:true}), {now:() => now},
    (callback, delay) => { const id=++nextId; timers.set(id,{callback,at:now+delay}); return id; },
    id => timers.delete(id),
  );
  await Promise.resolve();
  const pointer = (type, pointerType='mouse', relatedTarget=null) => {
    const event = new Event(type);
    Object.assign(event,{pointerType,relatedTarget});
    return event;
  };
  trigger.dispatchEvent(pointer('pointerenter', 'touch')); tick(150);
  assert.deepEqual(sent, [], 'touch never starts hover');
  trigger.dispatchEvent(pointer('pointerenter')); tick(149);
  assert.deepEqual(sent, [], 'show waits150ms'); tick(1);
  assert.deepEqual(sent, [true]); tick(elapsed);
  const click = new Event('click');
  let didStop = false;
  Object.assign(click, {detail, stopPropagation:() => {didStop=true;}});
  trigger.dispatchEvent(click);
  assert.equal(didStop, expectedPin, `guard=${guard},detail=${detail},elapsed=${elapsed}`);
  trigger.dispatchEvent(pointer('pointerleave', 'mouse', panel)); tick(300);
  assert.deepEqual(sent, [true], 'handoff to panel does not close');
  // A second preview tests the actual hide delay after activation cleared the first preview.
  panel.isOpen = false;
  trigger.dispatchEvent(pointer('pointerenter')); tick(150);
  panel.dispatchEvent(pointer('pointerleave')); tick(199);
  assert.deepEqual(sent, [true,true]); tick(1);
  assert.deepEqual(sent, [true,true,false], 'hide waits200ms');
  trigger.dispatchEvent(pointer('pointerenter'));
  dispose(); await task; tick(1000);
  assert.deepEqual(sent, [true,true,false], 'dispose cancels pending show');
  for (const node of [document,trigger,panel]) assert.equal(node.listeners.size,0);
  assert.equal(timers.size,0);
}

export async function checkSideNavHover() {
  await check(undefined,1,0,true);
  await check(undefined,1,499,true);
  await check(undefined,1,500,false);
  await check(undefined,0,600,true);
  await check('0',1,0,false);
  await check('0',0,0,false);
  await check('invalid',1,0,true);
  console.log('Shared hover: unchanged500ms/default keyboard pin, opt-in0,150/200ms, handoff, touch and cleanup');
}
if (process.argv[1] === new URL(import.meta.url).pathname) await checkSideNavHover();
