// Run against an existing Chromium CDP endpoint. No preview or Rust build needed.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import { assertMatchingPaint } from './fixtures/use-press-feedback-closure/compare-png.mjs';
import {inputStreamSources} from './internal/input_stream_sources.mjs';

const sources = await Promise.all([
  ...inputStreamSources,
  'src/private_attributes/layer_root.js', 'src/layer/layer_surface_press.js',
  'src/utils/trigger_focus.js', 'src/layer/gesture_counter.js', 'src/layer/use_touch_trigger.js',
  'src/text/truncation_tooltip.js', 'src/tooltip/use_tooltip.js', 'src/motion/theme_timing.js',
  'src/hooks/use_press_feedback/press_feedback.js', 'src/hooks/use_press_feedback/use_press_feedback.js',
].map(path => readFile(path, 'utf8')));
const css = (await Promise.all([
  'assets/styles/shared/container-press.css', 'src/utils/use_press_feedback/interaction_overlay.css',
].map(path => readFile(path, 'utf8')))).join('\n');

const referenceCss = await readFile('tests/fixtures/use-press-feedback-closure/reference.css', 'utf8');

const endpoint = process.env.CDP_URL ?? 'http://127.0.0.1:9222';
const target = await (await fetch(`${endpoint}/json/new?about:blank`, { method: 'PUT' })).json();
const socket = new WebSocket(target.webSocketDebuggerUrl);
let sequence = 0;
const requests = new Map();
socket.addEventListener('message', ({ data }) => {
  const message = JSON.parse(data);
  const request = requests.get(message.id);
  if (!request) return;
  requests.delete(message.id);
  clearTimeout(request.timer);
  if (message.error) request.reject(new Error(message.error.message));
  else request.resolve(message.result);
});
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const id = ++sequence;
  const timer = setTimeout(() => { requests.delete(id); reject(new Error(`CDP timeout: ${method}`)); }, 10000);
  requests.set(id, { resolve, reject, timer });
  socket.send(JSON.stringify({ id, method, params }));
});
async function evaluate(expression) {
  const result = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  assert.equal(result.exceptionDetails, undefined, JSON.stringify(result.exceptionDetails));
  return result.result.value;
}
async function waitFor(expression) {
  const deadline = Date.now() + 3000;
  while (Date.now() < deadline) {
    if (await evaluate(expression)) return;
    await new Promise(resolve => setTimeout(resolve, 16));
  }
  assert.fail(`Timed out: ${expression}`);
}

try {
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve, { once: true });
    socket.addEventListener('error', reject, { once: true });
  });
  await send('Page.bringToFront');
  await send('Emulation.setDeviceMetricsOverride', { width: 800, height: 600, deviceScaleFactor: 1, mobile: false });
  await evaluate(`(() => {
    const stylesheet = document.createElement('style');
    stylesheet.textContent = ${JSON.stringify(css)}
      + ':root { --color-overlay-hover: rgb(10, 20, 30); --color-overlay-pressed: rgb(40, 50, 60); --duration-exit: 240ms; --ease-exit: linear; }'
      + 'button, #outer { padding: 12px; } #scroll { margin-top: 20px; height: 100px; overflow: auto; }';
    document.head.append(stylesheet);
    document.body.innerHTML = \`
      <div id="outer" data-astryx-pressable data-astryx-local-press-id="outer" class="astryx-interaction-overlay--background-color">
        <button id="direct" data-astryx-pressable data-astryx-local-press-id="direct" class="astryx-interaction-overlay--background-image" style="background-color:rgb(100,110,120)" aria-describedby="hint">Nested surface</button>
        <span id="hint">Caller description</span>
      </div>
      <div id="scroll">
        <button id="delayed" data-astryx-pressable data-astryx-local-press-id="delayed" class="astryx-interaction-overlay--pressed-background-color">Inside scroller</button>
        <div style="height:300px"></div>
      </div>\`;
    window.el = id => document.getElementById(id);
    window.state = id => el(id).getAttribute('data-astryx-press');
    window.runtime = () => document[Symbol.for('astryx.dioxus.button.runtime')];
    const run = new (Object.getPrototypeOf(async function () {}).constructor)('dioxus', ${JSON.stringify(sources.join('\n'))});
    window.mount = async id => {
      let dispose;
      const unmount = new Promise(resolve => { dispose = resolve; });
      let initial = true;
      const done = run({ recv: () => {
        if (!initial) return unmount;
        initial = false;
        return Promise.resolve([id, '', null, false, false, false]);
      } });
      window.unmount[id] = () => { dispose('dispose'); return done; };
      await Promise.resolve();
      return Boolean(runtime()?.records.has(el(id)));
    };
    window.unmount = {};
    // Observe real listener registrations, not just the singleton's identity.
    // Keep tracking scoped to production mounts; CDP and test listeners are excluded.
    window.mountListeners = [];
    window.mountAbortSubscriptions = [];
    const addListener = EventTarget.prototype.addEventListener;
    EventTarget.prototype.addEventListener = function (type, handler, options) {
      if (window.isTrackingMount) {
        // Signal-to-subscription cleanup is not an element input listener.
        // Keep it visible separately; all actual input registrations retain
        // the original document/window-only and live-signal assertions.
        if (this instanceof AbortSignal) mountAbortSubscriptions.push({target:this,type,once:options?.once});
        else mountListeners.push({target:this,type,signal:options?.signal});
      }
      return addListener.call(this, type, handler, options);
    };
    const mountProduction = window.mount;
    window.mount = async id => {
      window.isTrackingMount = true;
      try { return await mountProduction(id); }
      finally { window.isTrackingMount = false; }
    };
    window.pointer = (id, action, type = 'touch', dy = 0) => {
      const element = el(id);
      const box = element.getBoundingClientRect();
      element.dispatchEvent(new PointerEvent('pointer' + action, {
        bubbles: true, isPrimary: true, pointerType: type, button: 0,
        pointerId: type === 'mouse' ? 1 : 23, clientX: box.left + 16, clientY: box.top + 16 + dy,
      }));
      return state(id);
    };
    return true;
  })()`);

  assert.equal(await evaluate('Boolean(runtime())'), false);
  assert.equal(await evaluate('mount("direct")'), true);
  assert.equal(await evaluate(`(() => {
    window.firstListenerCount = mountListeners.length;
    return firstListenerCount > 0
      && mountListeners.every(({ target, signal }) =>
        (target === document || target === window) && signal && !signal.aborted);
  })()`), true, 'first mount installs only shared document/window listeners with live cleanup signals');
  assert.equal(await evaluate(`mountAbortSubscriptions.length > 0 && mountAbortSubscriptions.every(entry => entry.type === 'abort' && entry.once === true && !entry.target.aborted)`), true,
    'shared subscriptions retain one-shot live consumer cleanup');
  assert.equal(await evaluate('window.firstRuntime = runtime(); mount("outer")'), true);
  assert.equal(await evaluate('mount("delayed")'), true);
  assert.equal(await evaluate('runtime() === firstRuntime'), true);
  assert.equal(await evaluate('mountListeners.length'), await evaluate('firstListenerCount'),
    'additional mounted surfaces add no listeners, including per-element listeners');
  assert.equal(await evaluate('matchMedia("(pointer: fine)").matches'), true);
  const { x, y } = await evaluate('(() => { const r = el("direct").getBoundingClientRect(); return { x:r.left+12, y:r.top+12 }; })()');
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: 1 });
  assert.deepEqual(await evaluate('[state("direct"), getComputedStyle(el("direct")).backgroundImage, getComputedStyle(el("direct")).backgroundColor, getComputedStyle(el("outer")).backgroundColor]'),
    [null, 'linear-gradient(rgb(40, 50, 60), rgb(40, 50, 60))', 'rgb(100, 110, 120)', 'rgb(10, 20, 30)']);
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });

  await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 1 });
  await waitFor('matchMedia("(pointer: coarse)").matches');
  await send('DOM.enable');
  await send('CSS.enable');
  const { root } = await send('DOM.getDocument');
  const { nodeId } = await send('DOM.querySelector', { nodeId: root.nodeId, selector: '#delayed' });
  const atRest = await evaluate('getComputedStyle(el("delayed")).backgroundColor');
  await send('CSS.forcePseudoState', { nodeId, forcedPseudoClasses: ['active', 'hover'] });
  assert.equal(await evaluate('getComputedStyle(el("delayed")).backgroundColor'), atRest, 'coarse CSS active and custom hover do not press');
  await send('CSS.forcePseudoState', { nodeId, forcedPseudoClasses: [] });

  assert.deepEqual(await evaluate('[pointer("direct", "down"), state("outer")]'), ['on', null]);
  assert.equal(await evaluate('getComputedStyle(el("direct")).getPropertyValue("--_astryx-press-strength").trim()'), '1');
  assert.equal(await evaluate('pointer("direct", "up")'), 'fading');
  assert.equal(await evaluate(`(() => {
    const surface = el('direct');
    const animation = surface.getAnimations().find(a => a.animationName === 'astryx-container-press-release');
    if (!animation) return false;
    animation.currentTime = 120;
    const strength = Number(getComputedStyle(surface).getPropertyValue('--_astryx-press-strength'));
    return strength > 0 && strength < 1;
  })()`), true);
  await waitFor('state("direct") === null');

  assert.equal(await evaluate('pointer("outer", "down")'), 'on', 'outside a scroller paints on touchdown');
  assert.deepEqual(await evaluate('[pointer("direct", "down"), state("outer")]'), ['on', null], 'the inner surface replaces existing outer paint');
  assert.equal(await evaluate('pointer("direct", "cancel")'), null);
  assert.deepEqual(await evaluate(`(() => {
    el('direct').setAttribute('aria-disabled', 'true');
    pointer('outer', 'down');
    const result = [pointer('direct', 'down'), state('outer')];
    el('direct').removeAttribute('aria-disabled');
    return result;
  })()`), [null, null], 'disabled innermost marker owns the touch without painting or falling through to its ancestor');
  assert.deepEqual(await evaluate('[pointer("delayed", "down"), pointer("delayed", "up")]'), [null, 'on'], 'quick tap flashes at lift');
  await waitFor('state("delayed") === "fading"');
  // The next touch must start unpainted even while the preceding tap fades.
  assert.equal(await evaluate('pointer("delayed", "down")'), null);
  await waitFor('state("delayed") === "on"');
  assert.equal(await evaluate('pointer("delayed", "move", "touch", 4)'), 'on', 'small jitter keeps a held press');
  await evaluate('el("scroll").scrollTop = 4');
  await waitFor('state("delayed") === null');
  assert.equal(await evaluate('el("delayed").getAnimations().length'), 0, 'scroll cancellation is not a release');
  assert.equal(await evaluate('pointer("delayed", "down")'), null, 'scroller hold starts without paint');
  await waitFor('state("delayed") === "on"');
  assert.equal(await evaluate(`(async () => {
    await new Promise(resolve => setTimeout(resolve, 200));
    return state('delayed');
  })()`), 'on', 'a held finger stays painted beyond the onset and flash clocks');
  assert.equal(await evaluate('pointer("delayed", "up")'), 'fading', 'a held finger fades only at release');
  await waitFor('state("delayed") === null');
  assert.equal(await evaluate(`(async () => {
    const observer = new MutationObserver(() => {});
    observer.observe(el('delayed'), { attributes: true, attributeFilter: ['data-astryx-press'] });
    pointer('delayed', 'down'); pointer('delayed', 'move', 'touch', 20); pointer('delayed', 'up');
    const writes = observer.takeRecords().length;
    observer.disconnect();
    await new Promise(resolve => setTimeout(resolve, 175));
    return writes === 0 && state('delayed') === null;
  })()`), true, 'flick never paints, even after the old onset deadline');

  assert.equal(await evaluate('pointer("delayed", "down", "mouse")'), 'on');
  assert.equal(await evaluate('pointer("delayed", "move", "mouse", 40)'), 'on', 'mouse does not run the touch slop path');
  assert.equal(await evaluate('pointer("delayed", "up", "mouse")'), 'fading');
  await evaluate('el("direct").focus()');
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', text: ' ', windowsVirtualKeyCode: 32 });
  assert.deepEqual(await evaluate('[state("direct"), state("outer")]'), ['on', null]);
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
  assert.equal(await evaluate('state("direct")'), 'fading');
  await waitFor('state("direct") === null');
  await evaluate(`el('direct').addEventListener('keydown', e => e.preventDefault(), { once: true })`);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', text: ' ', windowsVirtualKeyCode: 32 });
  assert.equal(await evaluate('state("direct")'), null, 'caller-cancelled Space does not press');
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
  assert.equal(await evaluate('pointer("direct", "down")'), 'on');

  assert.deepEqual(await evaluate(`(async () => {
    await unmount.direct();
    const description = el('direct').getAttribute('aria-describedby');
    return [runtime() === firstRuntime, description, state('direct'), pointer('direct', 'down'), state('outer')];
  })()`), [true, 'hint', null, null, null], 'disposing the inner binding does not redirect its marked press or change its description');
  assert.equal(await evaluate('mountListeners.every(({ signal }) => !signal.aborted)'), true,
    'disposing one surface keeps the shared listeners live for remaining surfaces');
  assert.equal(await evaluate('(async () => { await unmount.delayed(); await unmount.outer(); return Boolean(runtime()); })()'), false);
  assert.equal(await evaluate('mountListeners.every(({ signal }) => signal.aborted)'), true,
    'last unmount aborts every listener installed by the first mount');
  assert.equal(await evaluate('mountAbortSubscriptions.every(entry => entry.target.aborted)'), true,
    'last unmount also closes every consumer-to-stream cleanup subscription');
  assert.equal(await evaluate('pointer("outer", "down")'), null, 'the last release removes the delegated writer');
  assert.equal(await evaluate('mount("outer")'), true);
  assert.equal(await evaluate('runtime() !== firstRuntime && pointer("outer", "down") === "on"'), true);
  assert.equal(await evaluate('mountListeners.length === firstListenerCount * 2'), true,
    'a new lifetime installs exactly one replacement listener set');
  await evaluate('unmount.outer()');
  assert.equal(await evaluate('mountListeners.every(({ signal }) => signal.aborted)'), true);

  // Source-derived reference captures, not a DOM/computed-style proxy for paint.
  // Capture at the SAME device coordinates: Chromium can dither translucent
  // gradients in screen space, so equal paint at two positions need not encode
  // identical pixels. Alternate visibility, not geometry, between captures.
  await evaluate(`(() => {
    document.body.innerHTML = '';
    const style = document.createElement('style');
    style.textContent = ${JSON.stringify(referenceCss)} + \`
      :root { --color-overlay-hover: rgba(20, 40, 60, .12); --color-overlay-pressed: rgba(30, 50, 70, .24); }
      body { margin: 0; background: white; }
      .sample { position: absolute; top: 16px; width: 96px; height: 48px; }
      #actual, #reference { left: 16px; visibility: hidden; }
    \`;
    document.head.append(style);
    CSS.registerProperty({ name: '--reference-press-alpha', syntax: '<number>', inherits: true, initialValue: '0' });
    for (const id of ['actual', 'reference']) {
      const surface = document.createElement('div');
      surface.id = id;
      surface.setAttribute('data-astryx-pressable', '');
      document.body.append(surface);
    }
  })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 700, y: 500 });
  const { root: visualRoot } = await send('DOM.getDocument');
  const visualNodes = await Promise.all(['actual', 'reference'].map(async id => {
    const { nodeId } = await send('DOM.querySelector', { nodeId: visualRoot.nodeId, selector: '#' + id });
    return nodeId;
  }));
  const capture = async id => {
    const surfaces = await evaluate(`(() => {
      return [el('actual'), el('reference')].map(surface => {
        surface.style.visibility = surface.id === ${JSON.stringify(id)} ? 'visible' : 'hidden';
        const box = surface.getBoundingClientRect();
        return [surface.id, getComputedStyle(surface).visibility, box.x, box.y, box.width, box.height];
      });
    })()`);
    assert.deepEqual(surfaces, [
      ['actual', id === 'actual' ? 'visible' : 'hidden', 16, 16, 96, 48],
      ['reference', id === 'reference' ? 'visible' : 'hidden', 16, 16, 96, 48],
    ], 'reference and actual must occupy the same clip with exactly one visible');
    const { data } = await send('Page.captureScreenshot', {
      format: 'png', clip: { x: 16, y: 16, width: 96, height: 48, scale: 1 },
    });
    return Buffer.from(data, 'base64');
  };
  for (const isCoarse of [false, true]) {
    await send('Emulation.setTouchEmulationEnabled', { enabled: isCoarse, maxTouchPoints: 1 });
    await waitFor(`matchMedia('(pointer: ${isCoarse ? 'coarse' : 'fine'})').matches`);
    for (const [variant, reference] of [
      ['background-color', 'color'], ['background-image', 'image'], ['pressed-background-color', 'custom'],
    ]) {
      let restCapture;
      for (const phase of ['rest', 'hover', 'active', 'on', 'fading']) {
        await Promise.all(visualNodes.map(nodeId => send('CSS.forcePseudoState', {
          nodeId, forcedPseudoClasses: phase === 'active' ? ['hover', 'active'] : phase === 'hover' ? ['hover'] : [],
        })));
        await evaluate(`(() => {
          const actual = el('actual'), reference = el('reference');
          actual.className = 'sample astryx-interaction-overlay--${variant}';
          reference.className = 'sample ref ref-${reference}';
          for (const surface of [actual, reference]) {
            surface.getAnimations().forEach(animation => animation.cancel());
            surface.removeAttribute('data-astryx-press');
            surface.style.backgroundColor = ${JSON.stringify(variant === 'background-image' ? 'rgb(100, 110, 120)' : '')};
            if (${JSON.stringify(phase)} === 'on' || ${JSON.stringify(phase)} === 'fading') {
              surface.setAttribute('data-astryx-press', ${JSON.stringify(phase)});
            }
          }
          // Freeze the two independent animations at the same half-release.
          for (const surface of [actual, reference]) {
            for (const animation of surface.getAnimations()) {
              animation.pause(); animation.currentTime = 120;
            }
          }
        })()`);
        const actualCapture = await capture('actual');
        const referenceCapture = await capture('reference');
        assertMatchingPaint(actualCapture, referenceCapture,
          `source-derived pixel comparison: ${isCoarse ? 'coarse' : 'fine'} / ${variant} / ${phase}`);
        if (phase === 'rest') restCapture = referenceCapture;
        if (phase === 'on' || phase === 'fading') {
          assert.throws(() => assertMatchingPaint(referenceCapture, restCapture, 'paint versus rest'),
            { name: 'AssertionError' }, `${phase} capture must differ from rest beyond quantization`);
        }
      }
    }
  }
  console.log('usePressFeedback browser contract and 30 source-derived PNG comparisons passed');
} finally {
  socket.close();
  await fetch(`${endpoint}/json/close/${target.id}`);
}
