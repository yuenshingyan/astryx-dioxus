// Offline Chrome contracts, adapted from pinned 476a315 Layer/inputHold.test.tsx.
// Presentation only: these are not full-dismissal, React-reference or device proofs.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {withTarget} from './card_metrics.mjs';

export const paths = [
  'src/utils/shared_realm.js', 'src/utils/node_type.js', 'src/utils/flat_tree.js',
  'src/utils/touch_queries.js', 'src/utils/coarse_pointer.js', 'src/utils/input_stream.js',
  'src/layer/input_hold.js', 'src/layer/hold_entrance_input.js',
];
export async function fixtureSource() {
  const sources = await Promise.all(paths.map(path => readFile(path, 'utf8')));
  for (let i = 0; i < sources.length; i++) {
    assert.doesNotMatch(sources[i], /^\s*(?:import|export)\s/m, paths[i]);
  }
  return sources.join('\n') + '\nreturn {holdInput, holdsTouch, isInHeldLayer, isInputShield, holdEntranceInput, subscribeInput, sharedKey};';
}

function contracts(source) {
  const check = (value, name) => { if (!value) throw new Error(name); };
  const equal = (a, b, name) => check(JSON.stringify(a) === JSON.stringify(b), `${name}: ${JSON.stringify(a)} != ${JSON.stringify(b)}`);
  const a = new Function(source)(), b = new Function(source)();
  const INIT = {bubbles:true, cancelable:true, composed:true};
  const flush = async () => { for (let i = 0; i < 8; i++) await Promise.resolve(); };
  const deferred = () => { let resolve, reject; const promise = new Promise((r, j) => {resolve=r; reject=j;}); return {promise, resolve, reject}; };
  const pointer = (target, type, pointerType = 'touch', id = 1, buttons = 0, x = 40, y = 40) => {
    const event = new PointerEvent(type, {...INIT, pointerType, pointerId:id, buttons, clientX:x, clientY:y});
    target.dispatchEvent(event); return event;
  };
  const mouse = (target, type = 'click', detail = 1) => {
    const event = new MouseEvent(type, {...INIT, detail}); target.dispatchEvent(event); return event;
  };
  const touch = (target, type, ids, down = ids) => {
    const event = new Event(type, INIT);
    Object.defineProperties(event, {
      changedTouches:{value:ids.map(identifier => ({identifier, target}))},
      touches:{value:down.map(identifier => ({identifier, target}))},
    });
    target.dispatchEvent(event); return event;
  };
  const mount = (doc = document) => {
    const layer = doc.createElement('div'), child = doc.createElement('button');
    layer.append(child); doc.body.append(layer); return {layer, child};
  };
  const never = new Promise(() => {}), stops = [], releases = [];
  const hold = (layer, scope = 'viewport', until = never, api = a) => {
    const release = api.holdInput(layer, {scope, until}); releases.push(release); return release;
  };
  const proto = EventTarget.prototype, add = proto.addEventListener, remove = proto.removeEventListener;
  const live = [];
  const capture = options => typeof options === 'boolean' ? options : Boolean(options?.capture);
  proto.addEventListener = function(type, fn, options) {
    if (this === window && !live.some(r => r.type === type && r.fn === fn && r.capture === capture(options))) live.push({type, fn, capture:capture(options)});
    return add.call(this, type, fn, options);
  };
  proto.removeEventListener = function(type, fn, options) {
    if (this === window) { const i = live.findIndex(r => r.type === type && r.fn === fn && r.capture === capture(options)); if (i !== -1) live.splice(i, 1); }
    return remove.call(this, type, fn, options);
  };
  // Source-clock boundaries without sleeps: inspect inclusive click ownership
  // before delivering timers at the same timestamp.
  const realSet = window.setTimeout, realClear = window.clearTimeout;
  const originalNow = Object.getOwnPropertyDescriptor(performance, 'now');
  let clock = 0, nextTimer = 0;
  const timers = new Map();
  window.setTimeout = (fn, ms = 0) => { const id = ++nextTimer; timers.set(id, {fn, at:clock + ms}); return id; };
  window.clearTimeout = id => timers.delete(id);
  Object.defineProperty(performance, 'now', {configurable:true, value:() => clock});
  const advance = (ms, run = true) => {
    clock += ms;
    if (run) for (const [id, timer] of [...timers]) if (timer.at <= clock) { timers.delete(id); timer.fn(); }
  };
  return (async () => {
    try {
      const {layer, child} = mount();
      const before = live.length;
      for (const options of [
        {scope:'layer', until:never}, {scope:'viewport', focus:'kept-inside', until:never},
        {scope:'other', until:never}, {scope:'surface', until:null},
      ]) {
        let threw = false;
        try { a.holdInput(layer, options); } catch (error) { threw = error instanceof TypeError; }
        check(threw, 'unsupported scope/end rejects');
        equal(layer.children.length, 1, 'rejection allocates no shield');
        equal(live.length, before, 'rejection allocates no subscriptions');
      }
      const end = deferred(), first = hold(layer, 'surface', end.promise);
      let shield = layer.lastElementChild;
      check(a.isInputShield(shield) && b.isInputShield(shield), 'cross-copy shield query');
      equal(shield.style.position, 'absolute', 'surface position');
      equal(shield.style.touchAction, 'pinch-zoom', 'source touch action');
      check(!shield.hasAttribute('popover') && !child.hasAttribute('inert'), 'presentation stays exposed');
      const once = live.length;
      check(once > 0, 'hold subscribes');
      const second = hold(layer, 'viewport', never, b);
      check(!a.isInputShield(shield) && !shield.isConnected, 'viewport replaces surface shield');
      shield = layer.lastElementChild;
      equal(shield.style.position, 'fixed', 'viewport position');
      equal(shield.getAttribute('popover'), 'manual', 'native top-layer shield');
      equal(live.length, once, 'one document subscription set across copies');
      check(a.isInHeldLayer(child) && b.holdsTouch(child), 'cross-copy held queries');
      check(!a.holdsTouch(document.body), 'query is not viewport target policy');
      first(); first(); second(); second();
      check(!a.isInputShield(shield) && !a.isInHeldLayer(child), 'last stacked release');
      equal(live.length, 0, 'no trailing press tears down immediately');
      const reopened = hold(layer);
      end.resolve(); await flush();
      check(a.isInHeldLayer(child), 'stale completed entrance cannot release reopen');
      reopened();
      const rejected = deferred(); hold(layer, 'surface', {finished:rejected.promise});
      rejected.reject(new Error('canceled')); await flush();
      check(!a.isInHeldLayer(child), 'animator rejection releases');

      const outside = document.createElement('button'); document.body.append(outside);
      let heard = [];
      for (const type of ['pointerdown', 'pointermove', 'pointerup', 'touchstart', 'touchmove', 'touchend', 'click', 'keydown']) {
        outside.addEventListener(type, event => heard.push(event.type));
      }
      const subscribers = [];
      stops.push(a.subscribeInput(window, 'pointerdown', event => subscribers.push(event.pointerType)));
      const release = hold(layer);
      // Synthetic capture must not call setPointerCapture (no native active id).
      shield = layer.lastElementChild;
      const nativeCapture = shield.setPointerCapture;
      shield.setPointerCapture = () => { throw new Error('synthetic capture attempted'); };
      for (const kind of ['touch', 'pen']) {
        check(pointer(outside, 'pointerdown', kind, 7).defaultPrevented, `${kind} canceled`);
        pointer(outside, 'pointermove', kind, 7);
        pointer(outside, 'pointerup', kind, 7);
        const click = new PointerEvent('click', {...INIT, pointerType:kind, detail:1}); outside.dispatchEvent(click);
        check(click.defaultPrevented, `${kind} click held`);
      }
      equal(heard, [], 'held events never reach document descendants');
      equal(subscribers, [], 'first claiming precedes existing subscriber');
      shield.setPointerCapture = nativeCapture;
      check(!mouse(outside, 'click', 0).defaultPrevented, 'AT detail-zero live');
      outside.dispatchEvent(new KeyboardEvent('keydown', {...INIT, key:'Enter'}));
      equal(heard, ['click', 'keydown'], 'keyboard live'); heard = [];
      pointer(outside, 'pointerdown', 'mouse', 9, 1);
      pointer(outside, 'pointerup', 'mouse', 9); mouse(outside);
      equal(heard, ['pointerdown', 'pointerup', 'click'], 'mouse judged by own event');
      equal(subscribers, ['mouse'], 'mouse not claimed'); heard = [];
      // Held trailing release and all compatibility types survive shield removal.
      pointer(outside, 'pointerdown', 'touch', 11); release();
      check(!a.isInputShield(shield), 'shield gone immediately');
      pointer(outside, 'pointerup', 'touch', 11);
      for (const type of ['mousedown', 'mouseup', 'click', 'auxclick', 'dblclick', 'contextmenu']) check(mouse(outside, type).defaultPrevented, `compatibility ${type}`);
      advance(800, false);
      check(mouse(outside).defaultPrevented, '800ms inclusive ownership');
      advance(0.001);
      check(!mouse(outside).defaultPrevented, 'after 800ms click free');
      stops.splice(0).forEach(stop => stop());
      equal(live.length, 0, 'compatibility tail unsubscribed');
      heard = [];
      const stray = hold(layer);
      pointer(outside, 'pointerdown', 'pen', 15); stray();
      advance(9999);
      check(live.length > 0 && mouse(outside).defaultPrevented, 'stray tracked before 10000ms');
      advance(1);
      equal(live.length, 0, 'stray stops exactly at 10000ms');
      check(!mouse(outside).defaultPrevented, 'stray no longer claims');
      const rearm = hold(layer);
      pointer(outside, 'pointerdown', 'touch', 16); rearm();
      pointer(outside, 'pointerdown', 'touch', 16); // reused id, new free press
      pointer(outside, 'pointerup', 'touch', 16);
      check(!mouse(outside).defaultPrevented, 'next free pointer press rearms');
      equal(live.length, 0, 'free pointer clears trailing subscription');
      const touchRelease = hold(layer);
      check(!touch(outside, 'touchstart', [1]).defaultPrevented, 'touchstart never canceled');
      check(touch(outside, 'touchmove', [1]).defaultPrevented, 'one finger no pan');
      check(!touch(outside, 'touchstart', [2], [1,2]).defaultPrevented, 'second start uncanceled');
      check(!touch(outside, 'touchmove', [1,2]).defaultPrevented, 'two finger move preserves pinch');
      touch(outside, 'touchcancel', [1,2], []); touchRelease();
      advance(800);
      equal(live.length, 0, 'touchcancel tail ends');
      const reused = hold(layer); touch(outside, 'touchstart', [0]); reused();
      touch(outside, 'touchstart', [0]);
      check(!touch(outside, 'touchend', [0], []).defaultPrevented, 'reused free touch identifier');
      equal(live.length, 0, 'free touch clears tail');

      // Historical mouse point survives a finger and a key. Earlier-down
      // openings follow only presses not already owned by another hold.
      for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel']) stops.push(a.subscribeInput(window, type, () => {}));
      pointer(outside, 'pointermove', 'mouse', 30, 0, 100, 100);
      outside.dispatchEvent(new KeyboardEvent('keydown', {...INIT, key:'Tab'}));
      pointer(outside, 'pointerdown', 'touch', 31, 1, 103, 101);
      const holes = hold(layer);
      shield = layer.lastElementChild;
      equal(shield.style.clipPath, 'polygon(0px 0px, 100% 0px, 100% 100%, 0px 100%, 0px 98px, 98px 98px, 98px 103px, 105px 103px, 105px 98px, 0px 98px)', 'overlapping mouse/earlier press openings merged');
      pointer(outside, 'pointermove', 'touch', 31, 1, 200, 200);
      check(shield.style.clipPath.includes('198px 198px'), 'earlier opening follows motion');
      pointer(outside, 'pointerup', 'touch', 31, 0, 200, 200);
      check(!shield.style.clipPath.includes('198px 198px'), 'earlier opening closes on lift');
      check(shield.style.clipPath.includes('98px 98px'), 'remembered mouse hole remains after touch');
      pointer(shield, 'pointerdown', 'mouse', 32, 1);
      pointer(shield, 'pointermove', 'mouse', 32, 1);
      equal(shield.style.pointerEvents, 'auto', 'mouse drag does not lower shield');
      check(a.holdsTouch(shield), 'shield query includes mouse');
      pointer(shield, 'pointerup', 'mouse', 32);
      pointer(outside, 'pointermove', 'mouse', 32, 0, 110, 110);
      equal(shield.style.pointerEvents, 'none', 'no-button motion lowers shield');
      equal(shield.style.clipPath, '', 'lowered shield clears clip');
      pointer(child, 'pointerdown', 'touch', 33);
      equal(shield.style.pointerEvents, 'auto', 'finger raises shield again');
      pointer(child, 'pointercancel', 'touch', 33);
      holes(); advance(800);
      const knownSurface = hold(layer, 'surface');
      equal(layer.lastElementChild.style.pointerEvents, 'none', 'surface with known mouse takes no hits');
      pointer(child, 'pointerdown', 'pen', 34, 1, 250, 250);
      const full = hold(layer);
      check(!layer.lastElementChild.style.clipPath.includes('248px 248px'), 'no opening for previously held press');
      pointer(child, 'pointercancel', 'pen', 34);
      full(); knownSurface(); advance(800);
      stops.splice(0).forEach(stop => stop());
      const surface = hold(layer, 'surface');
      check(!pointer(outside, 'pointerdown', 'touch', 20).defaultPrevented, 'surface page live');
      pointer(outside, 'pointerup', 'touch', 20);
      check(pointer(child, 'pointerdown', 'pen', 21).defaultPrevented, 'surface child held');
      pointer(child, 'pointercancel', 'pen', 21); surface(); advance(800);
      equal(live.length, 0, 'surface cleanup');

      // Shadow/slot queries follow the flat tree, not DOM contains.
      const host = document.createElement('div'), slotted = document.createElement('button');
      host.append(slotted); document.body.append(host);
      const shadow = host.attachShadow({mode:'open'}), inner = document.createElement('div');
      inner.append(document.createElement('slot')); shadow.append(inner);
      const unhold = hold(inner, 'surface');
      check(a.isInHeldLayer(slotted) && a.holdsTouch(slotted), 'flat-tree slotted queries'); unhold();
      const iframe = document.createElement('iframe'); document.body.append(iframe);
      const foreign = mount(iframe.contentDocument), local = hold(layer), remote = hold(foreign.layer);
      local();
      check(!a.isInHeldLayer(child) && a.isInHeldLayer(foreign.child), 'document lifetimes independent');
      remote();
      const detached = hold(layer); layer.remove();
      check(!pointer(outside, 'pointerdown', 'touch', 25).defaultPrevented, 'detached layer takes no new press');
      pointer(outside, 'pointerup', 'touch', 25); detached();
      equal(live.length, 0, 'detached caller release cleans resources');
      equal(timers.size, 0, 'no remaining hold timers');
      return 'input_hold contracts passed';
    } finally {
      releases.forEach(release => release()); stops.forEach(stop => stop());
      proto.addEventListener = add; proto.removeEventListener = remove;
      window.setTimeout = realSet; window.clearTimeout = realClear;
      if (originalNow) Object.defineProperty(performance, 'now', originalNow); else delete performance.now;
    }
  })();
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const source = await fixtureSource();
  await withTarget(async ({evaluate, exceptions}) => {
    assert.equal(await evaluate(`(${contracts})(${JSON.stringify(source)})`), 'input_hold contracts passed');
    assert.deepEqual(exceptions, []);
  });
  console.log('input_hold: Chrome presentation contracts passed');
}
