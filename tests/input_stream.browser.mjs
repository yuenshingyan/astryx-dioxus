// Offline, real-CDP contracts of concatenated utility sources, not a React
// reference/visual capture or a hardware touch/pen/pinch verification.
// Source: meta/astryx 476a3153417dbf75c565f7df05b0784e94ddd59e, utils/:
// inputStream.ts SHA256 c6219b7bc1023554b5753fb2b7f16d9306e5b4e96c3b9eaf19883d00cd5ca186
// inputStream.test.ts SHA256 85a43cf5206db3f3950b2ed74314ef77cbe98479caf2598254b37d7e99105969
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const paths = [
  'src/utils/shared_realm.js', 'src/utils/node_type.js', 'src/utils/flat_tree.js',
  'src/utils/touch_queries.js', 'src/utils/coarse_pointer.js', 'src/utils/input_stream.js',
];
const sources = await Promise.all(paths.map(path => readFile(path, 'utf8')));
for (let i = 0; i < sources.length; i++) {
  assert.doesNotMatch(sources[i], /^\s*(?:import|export)\s/m, paths[i]);
  assert.match(sources[i], /476a3153417dbf75c565f7df05b0784e94ddd59e/, paths[i]);
}
assert.match(sources[0], /Symbol\.for\(`astryx\.dioxus\.shared\/\$\{name\}\/v\$\{version\}`\)/);
assert.doesNotMatch(sources.join('\n'), /@astryxdesign\/core\//);
assert.doesNotMatch(sources[4], /const TOUCH_QUERY/);
const apiNames = [
  'sharedKey', 'realmValue', 'subscribeInput', 'getLastPointerType', 'getLastMousePoint',
  'getDownPresses', 'listenInput', 'isCoarsePointer', 'parentAcrossShadow',
  'containsAlongFlatTree', 'isNode', 'isElement', 'isDocument',
];
const factory = `${sources.join('\n')}\nreturn {${apiNames.join(',')}};`;

function contracts(factorySource) {
  const equal = (actual, expected, label) => {
    if (JSON.stringify(actual) !== JSON.stringify(expected)) {
      throw new Error(`${label}: ${JSON.stringify(actual)} != ${JSON.stringify(expected)}`);
    }
  };
  const check = (value, label) => equal(Boolean(value), true, label);
  const make = () => new Function(factorySource)();
  const a = make(), b = make();
  const proto = EventTarget.prototype;
  const originalAdd = proto.addEventListener, originalRemove = proto.removeEventListener;
  const live = [], added = [], removed = [], stops = [];
  const originalReport = globalThis.reportError;
  const key = a.sharedKey('input-stream', 1);
  const state = globalThis[key];
  const body = document.body;
  body.innerHTML = '<button id="press">Press</button><div id="host"><span id="slotted">Slot</span></div><iframe></iframe>';
  const button = document.getElementById('press');
  const cap = options => typeof options === 'boolean' ? options : Boolean(options?.capture);
  proto.addEventListener = function(type, listener, options) {
    added.push({target:this, type, listener, options});
    if (!live.some(r => r.target === this && r.type === type && r.listener === listener && r.capture === cap(options))) {
      live.push({target:this, type, listener, capture:cap(options)});
    }
    return originalAdd.call(this, type, listener, options);
  };
  proto.removeEventListener = function(type, listener, options) {
    removed.push({target:this, type, listener, options});
    const index = live.findIndex(r => r.target === this && r.type === type && r.listener === listener && r.capture === cap(options));
    if (index !== -1) live.splice(index, 1);
    return originalRemove.call(this, type, listener, options);
  };
  const sub = (api, type, fn, options, view = window) => {
    const stop = api.subscribeInput(view, type, fn, options); stops.push(stop); return stop;
  };
  const listen = (target, type, fn, options) => {
    const stop = a.listenInput(target, type, fn, options); stops.push(stop); return stop;
  };
  const pointer = (type, pointerType = 'touch', pointerId = 31, x = 10, y = 20, target = button) => {
    const event = new PointerEvent(type, {bubbles:true, cancelable:true, pointerType, pointerId, clientX:x, clientY:y});
    target.dispatchEvent(event); return event;
  };
  const clear = () => { for (const stop of stops.splice(0)) { stop(); stop(); } };
  const windowAdds = type => added.filter(r => r.target === window && r.type === type);
  try {
    check(a.sharedKey('same', 1) === b.sharedKey('same', 1), 'registered key identity');
    check(a.sharedKey('same', 1) !== b.sharedKey('same', 2), 'protocol versions isolated');
    const ownKey = a.sharedKey('fixture', 1), own = {};
    globalThis[ownKey] = own;
    check(a.realmValue(ownKey, () => ({})) === own, 'realm existing identity');
    const rejected = a.realmValue(ownKey, () => ({fallback:true}), () => false);
    check(rejected.fallback && globalThis[ownKey] === own, 'collision untouched');
    delete globalThis[ownKey];
    const firstValue = a.realmValue(ownKey, () => ({created:true}));
    check(b.realmValue(ownKey, () => null) === firstValue, 'realm created once');
    delete globalThis[ownKey];

    const countBeforeHistory = added.length;
    equal(a.getLastPointerType(window), null, 'initial pointer history');
    equal(a.getLastMousePoint(window), null, 'initial mouse history');
    equal([...a.getDownPresses(window)], [], 'initial presses');
    equal(added.length, countBeforeHistory, 'getters create no listener');

    const calls = [];
    const normal = sub(a, 'pointerdown', () => { calls.push('normal'); return true; });
    const other = sub(b, 'pointerdown', () => calls.push('copy'));
    equal(windowAdds('pointerdown').length, 1, 'separate copies share one native channel');
    const firstOptions = windowAdds('pointerdown')[0].options;
    equal({capture:firstOptions.capture, passive:firstOptions.passive}, {capture:true, passive:true}, 'default passive capture');
    check(firstOptions.signal instanceof AbortSignal && !firstOptions.signal.aborted, 'native channel has a live cleanup lease');
    let held = false;
    sub(b, 'pointerdown', () => { calls.push('first-1'); return held; }, {first:true});
    sub(a, 'pointerdown', () => calls.push('first-2'), {first:true});
    pointer('pointerdown');
    equal(calls, ['first-1', 'first-2', 'normal', 'copy'], 'first order, normal true does not claim');
    calls.length = 0; held = true;
    pointer('pointerdown', 'pen', 32);
    equal(calls, ['first-1'], 'first true claims');
    equal(b.getLastPointerType(window), 'pen', 'history recorded even when claimed');
    normal(); other(); clear();
    equal(live.length, 0, 'last subscriber removes native listener');
    check(firstOptions.signal.aborted, 'last subscriber closes native channel lease');

    let cancelCalls = 0;
    sub(a, 'touchmove', () => {});
    const cancel = sub(b, 'touchmove', event => { cancelCalls++; event.preventDefault(); }, {cancels:true});
    equal(windowAdds('touchmove').map(r => r.options.passive), [true, false], 'nonpassive upgrade');
    const touch = new Event('touchmove', {bubbles:true, cancelable:true}); button.dispatchEvent(touch);
    check(touch.defaultPrevented && cancelCalls === 1, 'cancel takes effect');
    cancel();
    equal(windowAdds('touchmove').map(r => r.options.passive), [true, false, true], 'passive downgrade');
    const leases = windowAdds('touchmove').map(r => r.options.signal);
    check(leases.every(signal => signal === leases[0] && !signal.aborted), 'passivity switches retain the shared channel lease');
    clear();
    check(leases.every(signal => signal.aborted), 'final unsubscribe aborts every passivity version');

    const reported = [], dispatchCalls = [];
    globalThis.reportError = error => reported.push(error.message);
    let stopLate, didAdd = false;
    sub(a, 'click', () => {
      dispatchCalls.push('early'); stopLate();
      if (!didAdd) { didAdd = true; sub(b, 'click', () => dispatchCalls.push('new')); }
    });
    sub(b, 'click', () => { dispatchCalls.push('throw'); throw new Error('isolated'); }, {first:true});
    stopLate = sub(b, 'click', () => dispatchCalls.push('removed'));
    button.click();
    equal(dispatchCalls, ['throw', 'early'], 'removed skipped, new deferred, error isolated');
    dispatchCalls.length = 0; button.click();
    equal(dispatchCalls, ['throw', 'early', 'new'], 'addition on next dispatch');
    equal(reported, ['isolated', 'isolated'], 'errors reported once each');
    clear(); globalThis.reportError = originalReport;

    let selfStop, replacementStop, replacements = 0;
    selfStop = sub(a, 'click', () => {
      selfStop();
      replacementStop = sub(b, 'click', () => replacements++);
    });
    button.click(); equal(replacements, 0, 'new channel waits for next event');
    button.click(); equal(replacements, 1, 'replacement survives old channel teardown');
    selfStop(); replacementStop(); clear();

    for (const [target, method] of [[document, 'stopPropagation'], [document, 'stopImmediatePropagation'], [window, 'stopPropagation']]) {
      const app = event => event[method]();
      target.addEventListener('pointerdown', app, {capture:true});
      let heard = 0;
      sub(a, 'pointerdown', () => heard++); sub(b, 'pointerdown', () => heard++);
      pointer('pointerdown'); equal(heard, 2, `capture survives ${method}`);
      target.removeEventListener('pointerdown', app, {capture:true}); clear();
    }

    const histories = [];
    for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'keydown']) {
      sub(a, type, () => histories.push(a.getLastPointerType(window)));
    }
    pointer('pointermove', 'mouse', 1, 40, 60);
    pointer('pointerdown', 'touch', 31, 10, 20);
    pointer('pointerdown', 'pen', 32, 30, 40);
    pointer('pointerdown', 'mouse', 33, 50, 60);
    pointer('pointermove', 'touch', 34, 70, 80);
    pointer('pointermove', 'touch', 31, 12, 22);
    equal([...b.getDownPresses(window)], [[31,{x:12,y:22}], [32,{x:30,y:40}]], 'down/moving touch and pen only');
    button.dispatchEvent(new KeyboardEvent('keydown', {bubbles:true, key:'Tab'}));
    equal(b.getLastPointerType(window), 'touch', 'keyboard preserves pointer modality');
    equal(b.getLastMousePoint(window), {x:50,y:60}, 'touch and keyboard preserve stationary mouse');
    equal(histories, ['mouse','touch','pen','mouse','touch','touch','touch'], 'history before callbacks');
    pointer('pointerup', 'touch', 31); pointer('pointercancel', 'pen', 32);
    equal([...a.getDownPresses(window)], [], 'up/cancel remove presses');
    pointer('pointerdown', 'touch', 35); clear();
    equal([...a.getDownPresses(window)], [], 'end channel removal clears stale presses');
    pointer('pointermove', 'pen');
    equal(a.getLastPointerType(window), 'touch', 'no subscribers means no history update');

    let blur = 0, focus = 0, captureBlur = 0, documentBlur = 0, documentOnly = 0;
    listen(window, 'blur', function() { check(this === window, 'window callback receiver'); blur++; }, {passive:true});
    listen(window, 'focus', () => focus++, {passive:true});
    listen(window, 'blur', () => captureBlur++, {capture:true, passive:true});
    listen(document, 'blur', () => documentBlur++, {capture:true, passive:true});
    listen(document, 'fixture', () => documentOnly++, {passive:true});
    button.dispatchEvent(new FocusEvent('blur')); button.dispatchEvent(new FocusEvent('focus'));
    equal([blur,focus,captureBlur,documentBlur], [0,0,1,1], 'noncapture window ignores descendant focus/blur');
    button.dispatchEvent(new FocusEvent('blur', {bubbles:true}));
    button.dispatchEvent(new FocusEvent('focus', {bubbles:true}));
    equal([blur,focus,captureBlur,documentBlur], [0,0,2,2], 'synthetic bubbling focus/blur still filtered');
    window.dispatchEvent(new FocusEvent('blur')); window.dispatchEvent(new FocusEvent('focus'));
    window.dispatchEvent(new Event('fixture')); document.dispatchEvent(new Event('fixture', {bubbles:true}));
    equal([blur,focus,captureBlur,documentBlur,documentOnly], [1,1,3,2,1], 'document excludes window-only events');
    clear();

    let scrolled = 0, visibility = 0;
    sub(a, 'scroll', () => scrolled++); sub(b, 'visibilitychange', () => visibility++);
    button.dispatchEvent(new Event('scroll'));
    document.dispatchEvent(new Event('visibilitychange', {bubbles:true}));
    equal([scrolled,visibility], [1,1], 'raw stream includes descendant nonbubbling scroll and document events'); clear();

    const abort = new AbortController(); let once = 0;
    listen(window, 'click', () => { once++; button.click(); }, {once:true, signal:abort.signal, passive:true});
    button.click(); button.click(); abort.abort();
    equal(once, 1, 'once removes before reentrant callback');
    equal(live.length, 0, 'once removes channel and abort listener'); clear();
    const aborted = new AbortController(); aborted.abort();
    const addedBeforeAbort = added.length;
    listen(document, 'click', () => { throw new Error('aborted'); }, {signal:aborted.signal});
    equal(added.length, addedBeforeAbort, 'already aborted creates no listeners'); clear();
    const activeAbort = new AbortController(); let abortedCalls = 0;
    const documentAddsBefore = added.filter(r => r.target === document && r.type === 'click').length;
    const windowAddsBefore = windowAdds('click').length;
    listen(document, 'click', function(event) {
      check(this === document && event.currentTarget === document && event.eventPhase === Event.CAPTURING_PHASE, 'document keeps native receiver and capture phase');
      abortedCalls++;
    }, {signal:activeAbort.signal, capture:true, passive:true});
    equal(added.filter(r => r.target === document && r.type === 'click').length, documentAddsBefore + 1, 'document callback retains native registration');
    equal(windowAdds('click').length, windowAddsBefore + 1, 'document consumer leases one shared history channel');
    button.click(); activeAbort.abort(); button.click();
    equal(abortedCalls, 1, 'abort unsubscribes shared listener'); clear();

    const keyEvents = [];
    const cancelAtTarget = event => event.preventDefault();
    button.addEventListener('keydown', cancelAtTarget);
    listen(document, 'keydown', function(event) {
      keyEvents.push([this === document, event.currentTarget === document, event.eventPhase, event.defaultPrevented]);
    });
    button.dispatchEvent(new KeyboardEvent('keydown', {key:' ', bubbles:true, cancelable:true}));
    equal(keyEvents, [[true,true,Event.BUBBLING_PHASE,true]], 'bubble adapter preserves caller cancellation and native phase');
    button.removeEventListener('keydown', cancelAtTarget); clear();

    let guardedCalls = 0;
    listen(document, 'pointerdown', () => guardedCalls++, {capture:true});
    const legacyWindowGuard = event => event.stopImmediatePropagation();
    window.addEventListener('pointerdown', legacyWindowGuard, true);
    try {
      pointer('pointerdown');
      equal(guardedCalls, 0, 'later native Window entrance guard still precedes Document Core callbacks');
      equal(a.getLastPointerType(window), 'touch', 'shared history is recorded before the legacy guard');
    } finally { window.removeEventListener('pointerdown', legacyWindowGuard, true); }
    pointer('pointerdown');
    equal(guardedCalls, 1, 'Document callback resumes when existing guard ends'); clear();

    const ownAdd = Object.getOwnPropertyDescriptor(document, 'addEventListener');
    Object.defineProperty(document, 'addEventListener', {configurable:true,value() {throw new Error('fixture native registration failure');}});
    let registrationFailed = false;
    try { listen(document, 'fixture-fail', () => {}); }
    catch (error) { registrationFailed = error.message === 'fixture native registration failure'; }
    finally {
      if (ownAdd) Object.defineProperty(document, 'addEventListener', ownAdd);
      else delete document.addEventListener;
    }
    check(registrationFailed, 'native registration error remains observable');
    equal(live.length, 0, 'failed native registration releases the already allocated history lease');

    const beforeElement = windowAdds('pointerdown').length;
    const elementAbort = new AbortController(); let elementCalls = 0;
    listen(button, 'pointerdown', function(event) {
      check(this === button && event.currentTarget === button, 'native element receiver/currentTarget');
      elementCalls++; event.preventDefault();
    }, {once:true, passive:false, signal:elementAbort.signal});
    check(pointer('pointerdown').defaultPrevented, 'native element cancellation');
    pointer('pointerdown'); elementAbort.abort();
    equal(elementCalls, 1, 'native once cleanup');
    equal(windowAdds('pointerdown').length, beforeElement, 'elements do not create window channels');
    clear();
    let adapterPrevented = false;
    const adapterStop = listen(window, 'pointerdown', event => { event.preventDefault(); adapterPrevented = event.defaultPrevented; }, {passive:false});
    pointer('pointerdown'); check(adapterPrevented, 'adapter passive false declares cancellation');
    equal(windowAdds('pointerdown').at(-1).options.passive, false, 'adapter native nonpassivity');
    adapterStop(); clear();
    listen(window, 'pointerdown', () => {}, {passive:true});
    equal(windowAdds('pointerdown').at(-1).options.passive, true, 'adapter passive true declaration'); clear();

    const host = document.getElementById('host'), slotted = document.getElementById('slotted');
    const shadow = host.attachShadow({mode:'open'});
    shadow.innerHTML = '<div><slot></slot><button>Shadow</button></div>';
    const slot = shadow.querySelector('slot'), inner = shadow.querySelector('button');
    check(a.parentAcrossShadow(slotted) === slot, 'assigned slot parent');
    check(a.parentAcrossShadow(shadow.firstChild) === host, 'shadow child crosses to host');
    check(a.containsAlongFlatTree(host, inner) && !host.contains(inner), 'flat containment crosses shadow');
    check(a.containsAlongFlatTree(slot, slotted), 'slot containment');
    check(a.containsAlongFlatTree(inner, inner), 'self containment');
    check(!a.containsAlongFlatTree(inner, slotted), 'unrelated containment false');
    equal(a.parentAcrossShadow(document), null, 'root parent null');
    const frame = document.querySelector('iframe'), foreignDoc = frame.contentDocument, foreign = foreignDoc.createElement('button');
    foreignDoc.body.append(foreign);
    check(a.isNode(foreign) && a.isElement(foreign) && a.isDocument(foreignDoc), 'foreign realm guards');
    check(!a.isNode(null) && !a.isNode(window) && !a.isElement(document) && !a.isDocument(button), 'negative guards');
    document.body.append(foreign);
    check(a.isElement(foreign), 'adopted node guard');
    let foreignHeard = 0;
    sub(a, 'pointerdown', () => foreignHeard++, {}, frame.contentWindow);
    foreignDoc.body.dispatchEvent(new frame.contentWindow.PointerEvent('pointerdown', {bubbles:true, pointerType:'pen'}));
    equal(foreignHeard, 1, 'separate document channel');
    equal(a.getLastPointerType(frame.contentWindow), 'pen', 'per-window history');
    check(a.getLastPointerType(window) !== 'pen', 'history isolated between windows'); clear();
    equal(a.isCoarsePointer(null), false, 'missing view');
    equal(a.isCoarsePointer({}), false, 'missing matchMedia');
    let query;
    check(a.isCoarsePointer({matchMedia(value) { query = value; return {matches:true}; }}), 'coarse decision');
    equal(query, '(pointer: coarse)', 'existing touch query');
    equal(a.isCoarsePointer(window), matchMedia('(pointer: coarse)').matches, 'real media query');

    // Guarded collision fallback must neither replace nor join malformed state.
    globalThis[key] = {streams:new WeakMap()};
    const collision = globalThis[key], isolated = make();
    const isolatedStop = sub(isolated, 'pointermove', () => {});
    pointer('pointermove', 'pen');
    equal(isolated.getLastPointerType(window), 'pen', 'collision copy usable');
    check(globalThis[key] === collision, 'input registry collision left intact');
    check(a.getLastPointerType(window) !== 'pen', 'collision fallback isolated');
    isolatedStop(); clear(); globalThis[key] = state;
    equal(live.length, 0, 'no leaked listeners across all targets, signals and copies');
    equal(added.filter(r => r.target === window).length, removed.filter(r => r.target === window).length, 'balanced native window registrations');
    return {ok:true};
  } finally {
    clear(); globalThis[key] = state; globalThis.reportError = originalReport;
    proto.addEventListener = originalAdd; proto.removeEventListener = originalRemove;
    body.innerHTML = '';
  }
}

await withTarget(async ({evaluate, send, exceptions}) => {
  assert.deepEqual(await evaluate(`(${contracts.toString()})(${JSON.stringify(factory)})`), {ok:true});
  // Trusted CDP mouse input is separate from the deterministic pointer/pen
  // dispatch matrix above. No page resources or external network are loaded.
  await evaluate(`window.streamFixture = new Function(${JSON.stringify(factory)})();
    window.streamStop = streamFixture.subscribeInput(window, 'pointermove', () => {});`);
  try {
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:123, y:234});
    assert.deepEqual(await evaluate('streamFixture.getLastMousePoint(window)'), {x:123,y:234});
    assert.equal(await evaluate('streamFixture.getLastPointerType(window)'), 'mouse');
  } finally {
    await evaluate('streamStop(); streamStop(); delete window.streamStop; delete window.streamFixture;');
  }
  assert.deepEqual(exceptions, [], 'no unhandled browser exceptions');
});
console.log('input stream utility contracts passed');
