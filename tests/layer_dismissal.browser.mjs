import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {moduleUrl} from './fixtures/layer-dismissal/module_url.mjs';
import {orderingCases} from './fixtures/layer-dismissal/order_cases.mjs';

assert.ok(process.env.LAYER_DISMISSAL_URL, 'managed compiled layer-dismissal example is required');
const stackUrl = await moduleUrl(new URL('../src/layer/layer_stack.js', import.meta.url), 'A');
const controllerUrl = await moduleUrl(new URL('../src/layer/use_layer_dismissal.js', import.meta.url), 'A');
const copyUrl = await moduleUrl(new URL('../src/layer/use_layer_dismissal.js', import.meta.url), 'B');
const dialogUrl = await moduleUrl(new URL('../src/dialog/dialog_dismissal.js', import.meta.url), 'A');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    }
  };
  // These cases execute the actual JS module graph in real documents. They
  // are separate from the compiled Rust/Dioxus bridge cases below.
  await evaluate(`(async () => {
    window.stack = await import(${JSON.stringify(stackUrl)});
    window.Controller = (await import(${JSON.stringify(controllerUrl)})).LayerDismissalController;
    window.Copy = (await import(${JSON.stringify(copyUrl)})).LayerDismissalController;
    document.body.innerHTML = '<div id="outer"><div id="inner"><button id="focus">Focus</button></div></div><div id="other"></div>';
    window.el = id => document.getElementById(id);
    window.calls = [];
    window.controllers = [];
    window.make = (name, root, depth = 0, Type = Controller) => {
      const controller = new Type({getContainer: () => root, onDismiss: () => calls.push(name)});
      controller.setOptions(true, depth);
      controllers.push(controller);
      return controller;
    };
    window.clear = () => { for (const controller of controllers) controller.dispose(); controllers = []; calls = []; };
    window.key = (target = el('focus'), properties = {}) => {
      const event = new target.ownerDocument.defaultView.KeyboardEvent('keydown', {
        key: 'Escape', bubbles: true, cancelable: true, ...properties,
      });
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
  })()`);
  await evaluate(`window.inner = make('inner', el('inner'), 2); window.outer = make('outer', el('outer'), 0)`);
  assert.equal(await evaluate('key()'), true);
  assert.deepEqual(await evaluate('calls'), ['inner'], 'logical depth wins over child-first registration');
  await evaluate(`clear(); inner = make('inner', el('inner')); outer = make('outer', el('outer'))`);
  await escape();
  assert.deepEqual(await evaluate('calls'), ['inner'], 'DOM containment recovers bare trap nesting');

  await evaluate(`clear(); window.a = make('a', el('outer')); window.b = make('b', el('other'), 0, Copy);
    a.setOptions(true, 0, 'block'); key();`);
  assert.deepEqual(await evaluate('calls'), ['b'], 'behavior re-registration does not promote an older active identity');
  await evaluate(`a.setOptions(false, 0); a.setOptions(true, 0); key()`);
  assert.deepEqual(await evaluate('calls'), ['b', 'a'], 'a fresh active cycle moves above independent peers across copies');
  await evaluate(`a.setCallbacks({getContainer: () => el('outer'), onDismiss: () => calls.push('fresh')}); key()`);
  assert.deepEqual(await evaluate('calls'), ['b', 'a', 'fresh'], 'callbacks are read live without re-registration');
  await evaluate(`a.setOptions(true, 0, 'block'); key()`);
  assert.deepEqual(await evaluate('calls'), ['b', 'a', 'fresh'], 'block consumes without dismissing or falling through');
  await evaluate(`a.setOptions(true, 0, 'block', false); key()`);
  assert.deepEqual(await evaluate('calls'), ['b', 'a', 'fresh', 'b'], 'disabled registration is not a block layer');

  await evaluate(`clear(); a = make('refusing', el('outer')); key(); key()`);
  assert.deepEqual(await evaluate('calls'), ['refusing', 'refusing'], 'controlled refusal retains registration');
  await evaluate(`calls = []; el('focus').addEventListener('keydown', event => event.preventDefault(), {once:true}); key()`);
  assert.deepEqual(await evaluate('calls'), [], 'content cancellation is honored');
  assert.equal(await evaluate(`el('focus').addEventListener('keydown', event => event.stopPropagation(), {once:true}); key()`), false);
  assert.deepEqual(await evaluate('calls'), [], 'stopped content never reaches the stack');
  await evaluate(`window.seenOnWindow = []; window.observe = event => seenOnWindow.push(event.defaultPrevented);
    window.addEventListener('keydown', observe); key(); window.removeEventListener('keydown', observe)`);
  assert.deepEqual(await evaluate('seenOnWindow'), [true], 'claiming does not stop propagation');
  await evaluate(`calls = []`);
  assert.equal(await evaluate(`key(el('focus'), {isComposing:true})`), true);
  assert.equal(await evaluate(`key(el('focus'), {keyCode:229})`), true);
  assert.deepEqual(await evaluate('calls'), [], 'both IME signals claim without dismissal');

  await evaluate(`window.frame = document.createElement('iframe'); document.body.append(frame);
    window.second = frame.contentDocument;
    second.body.innerHTML = '<div><button id="second-focus">Second</button></div>';
    window.secondFocus = second.getElementById('second-focus');
    window.otherLayer = make('second', secondFocus.parentElement, 10, Copy);
    key();`);
  assert.deepEqual(await evaluate('calls'), ['refusing'], 'a deeper layer in another document does not steal the page press');
  await evaluate('key(secondFocus)');
  assert.deepEqual(await evaluate('calls'), ['refusing', 'second']);
  await evaluate(`secondFocus.dispatchEvent(new frame.contentWindow.CompositionEvent('compositionstart',{bubbles:true}))`);
  assert.equal(await evaluate('a.shouldDismissOnCloseRequest()'), false, 'source close requests observe composition across registered documents');
  await evaluate(`secondFocus.dispatchEvent(new frame.contentWindow.FocusEvent('blur'))`);
  assert.equal(await evaluate('a.shouldDismissOnCloseRequest()'), true, 'blur clears a missed compositionend');
  await evaluate(`clear(); window.movedRoot = document.createElement('div');
    document.body.append(movedRoot); a = make('moved', movedRoot);
    second.body.append(second.adoptNode(movedRoot));
    a.setOptions(true, 0, 'close', true, second); key(document.body)`);
  assert.deepEqual(await evaluate('calls'), [], 'explicit document rekey removes the old document registration');
  await evaluate('key(secondFocus)');
  assert.deepEqual(await evaluate('calls'), ['moved'], 'rekeyed container participates in its new document');
  await evaluate(`frame.remove(); clear()`);
  assert.equal(await evaluate('key()'), false, 'last-layer cleanup leaves Escape and native defaults alone');
  assert.equal(await evaluate('stack.isTextComposing()'), false);

  // Observe actual listener lifetime, without suppressing any event or work.
  await evaluate(`window.counts = Object.fromEntries(['keydown','compositionstart','compositionend','blur'].map(type=>[type,0]));
    window.add = document.addEventListener; window.remove = document.removeEventListener;
    document.addEventListener = function(type, ...args) { if(type in counts) counts[type]++; return add.call(this,type,...args); };
    document.removeEventListener = function(type, ...args) { if(type in counts) counts[type]--; return remove.call(this,type,...args); };
    a = make('a', el('outer')); b = make('b', el('other'), 0, Copy)`);
  assert.deepEqual(await evaluate('counts'), {keydown:1, compositionstart:1, compositionend:1, blur:1});
  await evaluate(`el('focus').dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}));
    a.setOptions(true, 1, 'block'); b.dispose(); a.setOptions(true, 2, 'close')`);
  assert.equal(await evaluate('stack.isTextComposing()'), true, 'active depth/behavior changes retain a running composition');
  assert.equal(await evaluate('a.shouldDismissOnCloseRequest()'), false);
  assert.deepEqual(await evaluate('counts'), {keydown:1, compositionstart:1, compositionend:1, blur:1});
  await evaluate('a.dispose(); a.dispose()');
  assert.deepEqual(await evaluate('counts'), {keydown:0, compositionstart:0, compositionend:0, blur:0});
  await evaluate('b.dispose()');
  assert.deepEqual(await evaluate('counts'), {keydown:0, compositionstart:0, compositionend:0, blur:0});
  await evaluate(`document.addEventListener = add; document.removeEventListener = remove; clear()`);

  const cancelChannels = await evaluate(`(async () => {
    const {DialogDismissalController: DialogController} = await import(${JSON.stringify(dialogUrl)});
    const results = [];
    for (const fallback of [false, true]) {
      const root = document.createElement('dialog');
      root.innerHTML = '<button>Cancel-channel focus</button>'; document.body.append(root);
      if (fallback) Object.defineProperty(root, 'requestClose', {value:undefined, configurable:true});
      let requests = 0; const events = [];
      const controller = new DialogController(root, () => requests++);
      controller.setOptions(true, false, false, 0);
      root.addEventListener('cancel', event => events.push({prevented:event.defaultPrevented, trusted:event.isTrusted}));
      root.showModal();
      const claimed = key(root.querySelector('button'));
      results.push({fallback, requests, events, claimed, stillOpen:root.open});
      controller.dispose(); root.close(); root.remove();
    }
    return results;
  })()`);
  console.log('Dialog-owned cancel capability paths:', JSON.stringify(cancelChannels));
  assert.equal(cancelChannels.length, 2);
  for (const result of cancelChannels) {
    assert.equal(result.requests, 1, JSON.stringify(result));
    assert.equal(result.events.length, 1, JSON.stringify(result));
    assert.equal(result.events[0].prevented, true, JSON.stringify(result));
    assert.equal(result.claimed, true, JSON.stringify(result));
    assert.equal(result.stillOpen, true, 'cancel notification does not bypass caller-controlled refusal');
    if (result.fallback) assert.equal(result.events[0].trusted, false, 'legacy capability fallback is an explicit synthetic notification');
  }

  const orders = await evaluate(`(${orderingCases})(Controller, Copy)`);
  assert.equal(orders.length, 102, 'all registration/replacement permutations, fresh cycles and boundary fixtures run');
  for (const result of orders) {
    assert.equal(result.claimed, true, JSON.stringify(result));
    assert.deepEqual(result.calls, [result.expected], JSON.stringify(result));
  }

  await send('Page.navigate', {url:process.env.LAYER_DISMISSAL_URL});
  await waitFor(`document.getElementById('dismissal-open')`);
  const counts = () => evaluate(`document.getElementById('dismissal-counts').textContent`);
  const parent = `document.querySelector('dialog[aria-label="Dismissal parent"]')`;
  const click = async id => {
    const {x,y} = await evaluate(`(() => { const element=document.getElementById(${JSON.stringify(id)});
      element.scrollIntoView({block:'center'}); const r=element.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
    for (const type of ['mousePressed','mouseReleased']) {
      await send('Input.dispatchMouseEvent',{type,x,y,button:'left',clickCount:1});
    }
  };
  await click('dismissal-open');
  await waitFor(`${parent}.matches(':modal')`);
  await click('dismissal-trap-open');
  await waitFor(`document.activeElement?.id === 'dismissal-trap-focus'`);
  await escape();
  await waitFor(`!document.getElementById('dismissal-trap')`);
  assert.equal(await counts(), '0:1:0', 'compiled child trap gets the first Escape, not the required parent');
  assert.equal(await evaluate(`${parent}.matches(':modal')`), true);
  await escape();
  assert.equal(await counts(), '0:1:0', 'required parent blocks the next Escape');
  assert.equal(await evaluate(`${parent}.matches(':modal')`), true);

  await click('dismissal-refuse');
  await click('dismissal-trap-open');
  await waitFor(`document.activeElement?.id === 'dismissal-trap-focus'`);
  await escape();
  await escape();
  await waitFor(`document.getElementById('dismissal-counts').textContent === '0:3:0'`);
  assert.equal(await evaluate(`!!document.getElementById('dismissal-trap') && ${parent}.matches(':modal')`), true);
  await evaluate(`window.retainedTrapNode = document.getElementById('dismissal-trap')`);
  await click('dismissal-callback');
  assert.equal(await evaluate(`document.getElementById('dismissal-trap') === retainedTrapNode`), true,
    'callback replacement does not remount the trap');
  await evaluate(`document.getElementById('dismissal-trap-focus').focus()`);
  await escape();
  await waitFor(`document.getElementById('dismissal-counts').textContent === '0:3:1'`);
  await click('dismissal-refuse');
  await evaluate(`document.getElementById('dismissal-trap-focus').focus()`);
  await escape();
  await waitFor(`!document.getElementById('dismissal-trap')`);
  assert.equal(await counts(), '0:3:2', 'live Rust callbacks and retained controlled registration survive updates');
  await click('dismissal-purpose');
  await click('dismissal-refuse');
  await escape();
  await escape();
  await waitFor(`document.getElementById('dismissal-counts').textContent === '2:3:2'`);
  assert.equal(await evaluate(`${parent}.matches(':modal')`), true, 'refused Dialog requests keep it present and registered');
  await evaluate(`document.getElementById('dismissal-purpose').click()`);
  await waitFor(`${parent}.dataset.purpose === 'required'`);
  await evaluate(`(() => {
    const root = ${parent}; root.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}));
    document.getElementById('dismissal-purpose').click();
  })()`);
  await waitFor(`${parent}.dataset.purpose === 'info'`);
  assert.equal(await evaluate(`(() => {
    const event = new Event('cancel',{cancelable:true}); ${parent}.dispatchEvent(event);
    return event.defaultPrevented;
  })()`), true, 'composing native close requests are canceled after active purpose reconfiguration');
  assert.equal(await counts(), '2:3:2', 'composition prevents a native request from dismissing the Dialog');
  await evaluate(`(() => {
    const root = ${parent}; root.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true}));
    root.dispatchEvent(new Event('cancel',{cancelable:true}));
  })()`);
  await waitFor(`document.getElementById('dismissal-counts').textContent === '3:3:2'`);
  await click('dismissal-unmount');
  await waitFor(`!${parent}`);
  await escape();
  assert.equal(await counts(), '3:3:2', 'owner removal releases native and stack channels');
  await click('dismissal-inline');
  await escape();
  assert.equal(await counts(), '3:3:2', 'inline Dialog is not a dismissal layer');

  await click('dismissal-pair');
  const pairParent = `document.querySelector('dialog[aria-label="Pair parent"]')`;
  const pairChild = `document.querySelector('dialog[aria-label="Pair child"]')`;
  await waitFor(`${pairParent}.open && ${pairChild}.open`);
  await escape();
  await waitFor(`!${pairChild}.open`);
  assert.equal(await evaluate(`${pairParent}.open`), true, 'same-render nesting beats registration/show order');
  await escape();
  await waitFor(`!${pairParent}.open`);
  // Retain the original failed case and strengthen it with the approved exact
  // leaf/sequence winner. Neither the ancestor guard nor earlier cases change.
  const conflict = await evaluate(`(async () => {
    const {LayerDismissalController: Type} = await import(${JSON.stringify(controllerUrl)});
    const host = document.createElement('div');
    host.innerHTML = '<div data-order="ancestor"><div data-order="child"></div></div><div data-order="peer"></div>';
    document.body.append(host);
    const calls = [];
    const layers = ['child','peer','ancestor'].map(name => {
      const controller = new Type({getContainer: () => host.querySelector('[data-order="'+name+'"]'), onDismiss: () => calls.push(name)});
      controller.setOptions(true,0); return controller;
    });
    const event = new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true});
    document.body.dispatchEvent(event);
    layers.forEach(layer => layer.dispose()); host.remove();
    return {calls,claimed:event.defaultPrevented};
  })()`);
  assert.equal(conflict.claimed, true);
  assert.equal(conflict.calls.length, 1);
  assert.notEqual(conflict.calls[0], 'ancestor', 'a present child must not lose to its ancestor through an unrelated registration cycle');
  assert.deepEqual(conflict.calls, ['peer'], 'newest eligible leaf wins the approved mixed nesting/peer case');
  assert.deepEqual(exceptions, []);
  console.log('Layer dismissal: shared-copy/document ordering, composition/cancellation/cleanup; compiled depth, required/controlled Dialog and live FocusTrap routing');
});
