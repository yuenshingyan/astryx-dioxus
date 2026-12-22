// Controlled MODEL port of createAnimator.test.ts at Astryx
// 476a3153417dbf75c565f7df05b0784e94ddd59e (FRAME_MS = 16).
// Real DOM, factory, shared engine, planner and curves; only the external
// clock/timers/rAF and HTMLElement.animate are stand-ins, as in the unit setup.
// Not native CSS/compositor evidence, nor execution of the original Vitest suite.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.CREATE_ANIMATOR_URL, 'Set CREATE_ANIMATOR_URL to the compiled Dioxus fixture');
const budget = setTimeout(() => { throw new Error('Factory controlled model exceeded 75s'); }, 75_000);
try {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    const run = fn => evaluate(`(${fn.toString()})()`);
    await send('Page.bringToFront');
    await send('Emulation.setDeviceMetricsOverride', {width: 800, height: 600, deviceScaleFactor: 1, mobile: true});
    await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
    await send('Page.navigate', {url: process.env.CREATE_ANIMATOR_URL});
    await waitFor('Boolean(window.__animatorFactory && document.getElementById("factory-b"))');

    // Separate evaluations let fixture teardown and module-local task/frame
    // caches settle on their ORIGINAL clock before the model clock is installed.
    await run(async () => {
      if (!matchMedia('(pointer: coarse)').matches
        || !matchMedia('(prefers-reduced-motion: reduce)').matches) {
        throw new Error('Expected native CDP coarse pointer and reduced-motion media');
      }
      if (Object.hasOwn(window, '__animatorModelFactory')) throw new Error('Model factory slot already occupied');
      window.__animatorModelFactory = window.__animatorFactory;
      try {
        window.__animatorModelFactory.cleanup(); // Includes deck and extra exit instances.
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        await new Promise(resolve => setTimeout(resolve, 0));
        if (window.__animatorFactory || document.getAnimations().length !== 0) {
          throw new Error('Fixture teardown left native animations or its public fixture global');
        }
      } catch (error) {
        delete window.__animatorModelFactory;
        throw error;
      }
    });

    const result = await run(async () => {
      const check = (ok, label, evidence) => {
        if (!ok) throw new Error(label + ': ' + JSON.stringify(evidence));
      };
      const F = window.__animatorModelFactory;
      const nativeTimeout = window.setTimeout.bind(window);
      const drainMicrotasks = () => new Promise(resolve => nativeTimeout(resolve, 0));
      const saved = [];
      const callbacks = new Map(), recorded = [];
      const FRAME_MS = 16;
      let time = 0, sequence = 0, isDispatching = false, a = null;
      let box = null, failure = null, evidence = null;
      const replace = (owner, key, value) => {
        const descriptor = Object.getOwnPropertyDescriptor(owner, key);
        saved.push({owner, key, descriptor});
        Object.defineProperty(owner, key, {configurable: true, writable: true, value});
      };
      const delayMs = delay => {
        const value = Number(delay);
        return Number.isFinite(value) ? Math.max(0, value) : 0;
      };
      // The scheduler knows only platform deadlines and insertion order. It
      // neither samples curves nor decides landings or promise completion.
      const schedule = (kind, callback, delay, args = []) => {
        check(typeof callback === 'function', 'Model scheduler requires function callbacks', kind);
        const id = ++sequence;
        const interval = kind === 'interval' ? Math.max(1, delayMs(delay)) : null;
        const due = kind === 'frame'
          ? (Math.floor(time / FRAME_MS) + 1) * FRAME_MS
          : time + Math.max(delayMs(delay), isDispatching ? 1 : 0);
        callbacks.set(id, {id, kind, callback, args, due, interval});
        return id;
      };
      const advance = async ms => {
        const target = time + ms;
        let dispatched = 0;
        await drainMicrotasks();
        for (;;) {
          const next = [...callbacks.values()].filter(entry => entry.due <= target)
            .sort((left, right) => left.due - right.due || left.id - right.id)[0];
          if (!next) break;
          check(++dispatched <= 10_000, 'Runaway external model scheduler', {time, target, pending: callbacks.size});
          time = next.due;
          if (next.interval == null) callbacks.delete(next.id);
          else next.due += next.interval;
          isDispatching = true;
          try {
            if (next.kind === 'frame') next.callback(time);
            else next.callback.apply(window, next.args);
          } finally { isDispatching = false; }
          // Preserve queueMicrotask and promises. A saved native task drains
          // actual engine promise chains before selecting the next deadline.
          await drainMicrotasks();
        }
        time = target;
        await drainMicrotasks();
      };
      try {
        check(Boolean(F), 'Retained actual factory exists');
        check(matchMedia('(pointer: coarse)').matches
          && matchMedia('(prefers-reduced-motion: reduce)').matches, 'Native model media');
        replace(performance, 'now', () => time);
        replace(window, 'setTimeout', (callback, delay, ...args) => schedule('timeout', callback, delay, args));
        replace(window, 'clearTimeout', id => { callbacks.delete(id); });
        replace(window, 'setInterval', (callback, delay, ...args) => schedule('interval', callback, delay, args));
        replace(window, 'clearInterval', id => { callbacks.delete(id); });
        replace(window, 'requestAnimationFrame', callback => schedule('frame', callback));
        replace(window, 'cancelAnimationFrame', id => { callbacks.delete(id); });
        replace(HTMLElement.prototype, 'animate', function (keyframes, options) {
          let start = null, resolveReady;
          const animation = {
            keyframes, options,
            get startTime() { return start; },
            set startTime(value) { start = value; resolveReady(); },
            cancelled: false,
            get playState() { return this.cancelled ? 'idle' : 'running'; },
            ready: new Promise(resolve => { resolveReady = resolve; }),
            finish() {},
            cancel() { this.cancelled = true; },
          };
          requestAnimationFrame(() => {
            if (start == null && !animation.cancelled) {
              start = performance.now();
              resolveReady();
            }
          });
          recorded.push(animation);
          return animation;
        });
        box = document.createElement('div');
        document.body.append(box);
        a = F.create(box);
        let done = false;
        void a.animate({x: 200}).then(() => { done = true; });
        await advance(FRAME_MS);
        check(recorded.at(-1)?.startTime != null, 'Original started() model precondition', recorded);
        const samples = [];
        for (let i = 0; i < 40; i++) {
          await advance(FRAME_MS);
          const {x, opacity} = a.get();
          samples.push({x, opacity});
        }
        check(samples.every(sample => sample.x === 0 || sample.x === 200), 'Endpoint-only MODEL x', samples);
        const minimum = Math.min(...samples.map(sample => sample.opacity));
        check(minimum < 0.05, 'Original MODEL minimum opacity <0.05', samples);
        const jump = samples.findIndex(sample => sample.x === 200);
        check(jump > 0, 'Original MODEL first jump after in-place samples', samples);
        check(samples[jump].opacity < 0.05, 'Original MODEL jump opacity <0.05', samples);
        await advance(1000);
        const final = a.get();
        check(done && final.x === 200 && final.opacity === 1, 'Original MODEL final and resolved promise', {done, final});
        evidence = {kind: 'controlled-model-only', frameMs: FRAME_MS, samples, minimum, jump, final, done};
      } catch (error) {
        // Do not patch document.timeline to hide a browser/jsdom discrepancy.
        failure = new Error('Controlled MODEL failed (native document.timeline is unchanged; currentTime='
          + document.timeline?.currentTime + ', modelTime=' + time + '): ' + error.message, {cause: error});
      } finally {
        try {
          // Destroy the actual objects while their platform clock still exists.
          a?.destroy();
          F?.cleanup();
          await advance(2 * FRAME_MS);
          check(recorded.every(animation => animation.cancelled), 'Owned recording animations cancelled');
          const pending = [...callbacks.values()].map(({kind, due}) => ({kind, due}));
          // These are callbacks captured during the controlled window, not a
          // claim about all unrelated runtime timers in the native page.
          check(pending.length === 0, 'Captured model callbacks remain after owned teardown and two frames', pending);
        } catch (error) {
          failure = failure ? new AggregateError([failure, error], 'Model assertion and cleanup failed') : error;
        } finally {
          callbacks.clear();
          for (const {owner, key, descriptor} of saved.reverse()) {
            if (descriptor) Object.defineProperty(owner, key, descriptor);
            else Reflect.deleteProperty(owner, key);
          }
          box?.remove();
          delete window.__animatorModelFactory;
        }
      }
      if (failure) throw failure;
      check(document.getAnimations().length === 0, 'Actual DOM left without native animations');
      return evidence;
    });
    assert.equal(await evaluate('Object.hasOwn(window, "__animatorModelFactory")'), false);
    assert.equal(await evaluate('document.getAnimations().length'), 0);
    assert.deepEqual(exceptions, []);
    console.log('Factory controlled MODEL reduction passed (not native compositor proof): ' + JSON.stringify(result));
  });
} finally { clearTimeout(budget); }
