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
    const run = (fn, arg) => evaluate(`(${fn.toString()})(${JSON.stringify(arg) ?? ''})`);
    await send('Page.bringToFront');
    for (const mode of ['normal', 'coarse', 'fine']) {
    await send('Emulation.setDeviceMetricsOverride', {width: 800, height: 600, deviceScaleFactor: 1, mobile: mode === 'coarse'});
    await send('Emulation.setTouchEmulationEnabled', {enabled: mode === 'coarse', maxTouchPoints: 1});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: mode === 'normal' ? 'no-preference' : 'reduce'}]});
    await send('Page.navigate', {url: process.env.CREATE_ANIMATOR_URL});
    await waitFor('Boolean(window.__animatorFactory && document.getElementById("factory-b"))');

    // Separate evaluations let fixture teardown and module-local task/frame
    // caches settle on their ORIGINAL clock before the model clock is installed.
    await run(async mode => {
      if (matchMedia('(pointer: coarse)').matches !== (mode === 'coarse')
        || matchMedia('(prefers-reduced-motion: reduce)').matches !== (mode !== 'normal')) {
        throw new Error('Expected native CDP media for ' + mode);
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
    }, mode);

    const result = await run(async mode => {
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
      let failure = null, evidence = null;
      const nodes = [], handles = [];
      const fresh = (prepare = () => {}) => {
        const node = document.createElement('div');
        nodes.push(node);
        prepare(node);
        document.body.append(node);
        const animator = F.create(node);
        handles.push(animator);
        return {node, animator};
      };
      const close = (actual, expected, digits, label) => check(
        Number.isFinite(actual) && Math.abs(actual - expected) < 0.5 * 10 ** -digits,
        label, {actual, expected, digits});
      const equal = (actual, expected, label) => check(
        JSON.stringify(actual) === JSON.stringify(expected), label, {actual, expected});
      // Independent critical response (.55 s, damping ratio 1), not F.spring
      // or the engine's runtime solver. Values remain raw model data.
      const critical = (from, to, velocity, t) => {
        const omega = 2 * Math.PI / 0.55;
        const displacement = from - to;
        const slope = velocity + omega * displacement;
        const attenuation = Math.exp(-omega * t);
        return {value: to + (displacement + slope * t) * attenuation,
          velocity: (velocity - omega * slope * t) * attenuation};
      };
      const coast = (from, velocity, t) => {
        const lambda = -1000 * Math.log(0.998);
        return {value: from + velocity * (1 - Math.exp(-lambda * t)) / lambda,
          velocity: velocity * Math.exp(-lambda * t), rest: from + velocity / lambda};
      };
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
        callbacks.set(id, {id, kind, callback, args, due, interval, createdAt: new Error().stack});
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
        check(matchMedia('(pointer: coarse)').matches === (mode === 'coarse')
          && matchMedia('(prefers-reduced-motion: reduce)').matches === (mode !== 'normal'),
          'Native model media matches mode', mode);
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
            keyframes, options, owner: this,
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
        const started = async () => {
          await advance(FRAME_MS);
          const start = recorded.at(-1)?.startTime;
          check(start != null, 'Actual recorded start exists');
          return start;
        };
        if (mode === 'normal') {
          let current = fresh();
          a = current.animator;
          const target = {x: 120, y: -80, scale: 1.5, rotate: 45, opacity: 0.25};
          const from = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
          void a.animate(target);
          let start = await started();
          await advance(150);
          const sample = a.get(), speeds = a.getVelocity();
          for (const channel of Object.keys(target)) {
            const expected = critical(from[channel], target[channel], 0, (time - start) / 1000);
            close(sample[channel], expected.value, 6, channel + ' stateChange value at 150ms');
            close(speeds[channel], expected.velocity, 4, channel + ' stateChange velocity at 150ms');
            check(Math.abs(sample[channel] - target[channel]) >= 0.005, channel + ' still moving', sample);
          }
          a.destroy();
          a = fresh().animator;
          void a.animate({x: 100}, {velocity: {x: 900}});
          start = await started();
          await advance(100);
          const expected = critical(0, 100, 900, (time - start) / 1000);
          close(a.get().x, expected.value, 6, 'Given 900px/s value');
          close(a.getVelocity().x, expected.velocity, 4, 'Given 900px/s velocity');
          const inherited = a.getVelocity().x;
          check(inherited !== 0, 'Retarget inherits nonzero on-screen velocity');
          void a.animate({x: 0});
          close(a.getVelocity().x, inherited, 4, 'Immediate retarget velocity inheritance');
          a.destroy();

          a = fresh().animator;
          let arrived = false;
          void a.animate({x: 60, opacity: 0.5}).then(() => { arrived = true; });
          await started();
          await advance(200);
          check(!arrived, 'Arrival promise pending at 200ms');
          await advance(3000);
          check(arrived, 'Arrival promise resolved after 3000ms more');
          close(a.get().x, 60, 3, 'Arrived x');
          close(a.get().opacity, 0.5, 3, 'Arrived opacity');
          a.destroy();

          a = fresh().animator;
          const settled = [];
          void a.animate({x: 300}).then(() => settled.push('first animate'));
          await started();
          await advance(60);
          const before = a.get().x;
          void a.animate({x: -100}).then(() => settled.push('second animate'));
          await advance(0);
          equal(settled, ['first animate'], 'Animate takes over animate promise');
          close(a.get().x, before, 0, 'Retarget position continuity');
          await advance(40);
          void a.decay({x: 800}).then(() => settled.push('decay'));
          await advance(0);
          equal(settled, ['first animate', 'second animate'], 'Decay takes over animate promise');
          await advance(40);
          void a.animate({x: 0});
          await advance(0);
          equal(settled, ['first animate', 'second animate', 'decay'], 'Animate takes over decay promise');
          a.destroy();

          for (const release of [{x: 1500, y: -600}, {scale: 0.8, rotate: 90}]) {
            a = fresh().animator;
            let done = false;
            void a.decay(release).then(() => { done = true; });
            start = await started();
            await advance(250);
            for (const [channel, velocity] of Object.entries(release)) {
              const expected = coast(channel === 'scale' ? 1 : 0, velocity, (time - start) / 1000);
              close(a.get()[channel], expected.value, channel === 'rotate' ? 3 : 4,
                channel + ' normal decay value at 250ms');
              if (channel === 'x' || channel === 'y') {
                close(a.getVelocity()[channel], expected.velocity, 2, channel + ' normal decay velocity');
              }
            }
            await advance(10_000);
            check(done, 'Decay resolves at rest', release);
            for (const [channel, velocity] of Object.entries(release)) {
              close(a.get()[channel], coast(channel === 'scale' ? 1 : 0, velocity, 0).rest,
                channel === 'scale' ? 3 : channel === 'rotate' ? 1 : 0, channel + ' decay rest');
            }
            a.destroy();
          }
          for (const takeOver of [true, false]) {
            a = fresh().animator;
            let done = false;
            void a.decay({x: 1200, rotate: 90}).then(() => { done = true; });
            await started();
            await advance(takeOver ? 50 : 500);
            check(!done, 'Mixed decay pending before interruption or arrival');
            if (takeOver) {
              const rotate = a.get().rotate;
              a.set({x: 0});
              await advance(0);
              check(done && a.get().x === 0, 'Taking only x settles mixed decay promise');
              await advance(50);
              check(a.get().rotate > rotate && a.getVelocity().rotate > 0, 'Untaken rotate continues moving');
            } else {
              await advance(10_000);
              check(done, 'Uninterrupted mixed decay resolves after both stop');
            }
            a.destroy();
          }
          a = fresh().animator;
          let takenOver = false;
          void a.animate({x: 300, rotate: 90}).then(() => { takenOver = true; });
          await started();
          await advance(50);
          const untakenRotate = a.get().rotate;
          a.set({x: 10});
          await advance(0);
          check(takenOver && a.get().x === 10, 'Set x settles mixed animate promise');
          await advance(50);
          check(a.get().rotate > untakenRotate && a.getVelocity().rotate > 0,
            'Set x leaves untaken spring rotate moving');
          a.destroy();

          for (const velocity of [-5, 5]) {
            a = fresh().animator;
            a.set({opacity: 0.5});
            let done = false;
            void a.decay({opacity: velocity}).then(() => { done = true; });
            await started();
            await advance(10_000);
            check(done && a.get().opacity === (velocity < 0 ? 0 : 1), 'Opacity decay endpoint', {velocity, value: a.get()});
            check(a.getVelocity().opacity === 0, 'Opacity endpoint velocity zero');
            a.destroy();
          }

          for (const operation of ['stop', 'destroy']) {
            current = fresh();
            a = current.animator;
            let done = false;
            void a.animate({x: 200, rotate: 30}).then(() => { done = true; });
            await started();
            await advance(120);
            a[operation]();
            check(recorded.filter(animation => animation.owner === current.node)
              .every(animation => animation.cancelled), operation + ' cancels owned recordings immediately');
            const held = a.get();
            check(held.x > 0 && held.x < 200, operation + ' holds intermediate x', held);
            equal(a.getVelocity(), {x: 0, y: 0, scale: 0, rotate: 0, opacity: 0}, operation + ' zeros every velocity');
            await advance(2000);
            equal(a.get(), held, operation + ' freezes all channels');
            check(done, operation + ' settles pending promise');
            a.destroy();
            const count = recorded.length;
            const style = current.node.style.cssText;
            await a.animate({x: 0});
            await a.decay({x: 500});
            await a.decay({scale: 1});
            a.set({y: 50});
            a.stop();
            a.destroy();
            equal(a.get(), held, 'Destroyed handle inert values');
            check(recorded.length === count && current.node.style.cssText === style,
              'Destroyed handle creates no recordings or style writes');
          }

          // Real CSS declarations; no computed-style replacement. The 0ms
          // advance flushes readSheetWillChangeLater before the first set.
          const sheet = document.createElement('style');
          nodes.push(sheet);
          sheet.textContent = '.astryx-model-promotion-base { will-change: contents; }';
          document.head.append(sheet);
          for (const base of ['inline', 'stylesheet']) {
            current = fresh(node => {
              if (base === 'inline') node.style.willChange = 'contents';
              else node.className = 'astryx-model-promotion-base';
            });
            a = current.animator;
            const node = current.node;
            await advance(0);
            await advance(1000); // Deadline starts at motion, not construction.
            const promoted = () => {
              const reasons = node.style.willChange.split(',').map(reason => reason.trim());
              check(reasons.includes('contents') && reasons.includes('translate'), base + ' merges promotion', reasons);
            };
            const restored = () => {
              check(node.style.willChange === (base === 'inline' ? 'contents' : ''), base + ' restores inline base', node.style.willChange);
              check(getComputedStyle(node).willChange === 'contents', base + ' preserves actual CSS base');
            };
            a.set({x: 1});
            await advance(0);
            promoted();
            await advance(499);
            promoted();
            await advance(1);
            restored();
            await advance(FRAME_MS); // Flush post-demotion stylesheet read.
            a.set({x: 2});
            await advance(250);
            a.set({x: 3});
            await advance(250); // Original T+500 must no longer demote.
            promoted();
            await advance(249);
            promoted();
            await advance(1); // Repeated set's T+750 exactly.
            restored();
            await advance(FRAME_MS);
            void a.animate({x: 200});
            await started();
            await advance(100);
            promoted();
            a.destroy();
            restored(); // Destroy demotes synchronously, not after linger.
          }
          evidence = {kind: 'controlled-model-only', mode, frameMs: FRAME_MS,
            springSample: sample, springVelocities: speeds, takeover: settled,
            precision: 'original unit digits; independent critical/normal-decay closed forms',
            promotion: '499/500ms; repeated set 500/749/750ms; inline and stylesheet contents; immediate destroy'};
        } else if (mode === 'fine') {
          a = fresh().animator;
          let done = false;
          void a.animate({x: 200, scale: 2}).then(() => { done = true; });
          check(a.get().x === 200 && a.get().scale === 2, 'Fine reduced motion lands synchronously', a.get());
          await advance(FRAME_MS);
          check(done, 'Fine reduced motion promise resolves');
          evidence = {kind: 'controlled-model-only', mode, final: a.get(), done};
        } else {
          a = fresh().animator;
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
          evidence = {kind: 'controlled-model-only', mode, frameMs: FRAME_MS, samples, minimum, jump, final, done};
          a.destroy();
          a = fresh().animator;
          void a.decay({x: 1200});
          const start = await started();
          await advance(200);
          close(a.get().x, coast(0, 1200, (time - start) / 1000).value, 4,
            'Coarse reduced motion retains release momentum at original precision');
        }
      } catch (error) {
        // Do not patch document.timeline to hide a browser/jsdom discrepancy.
        failure = new Error('Controlled MODEL failed (native document.timeline is unchanged; currentTime='
          + document.timeline?.currentTime + ', modelTime=' + time + '): ' + error.message, {cause: error});
      } finally {
        try {
          // Destroy the actual objects while their platform clock still exists.
          for (const animator of handles) animator.destroy();
          F?.cleanup();
          await advance(2 * FRAME_MS);
          check(recorded.every(animation => animation.cancelled), 'Owned recording animations cancelled');
          const pending = [...callbacks.values()].map(({kind, due, createdAt}) => ({kind, due, createdAt}));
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
          for (const node of nodes) node.remove();
          delete window.__animatorModelFactory;
        }
      }
      if (failure) throw failure;
      check(document.getAnimations().length === 0, 'Actual DOM left without native animations');
      return evidence;
    }, mode);
    assert.equal(await evaluate('Object.hasOwn(window, "__animatorModelFactory")'), false);
    assert.equal(await evaluate('document.getAnimations().length'), 0);
    assert.deepEqual(exceptions, []);
    console.log('Factory controlled MODEL passed (not native compositor proof): ' + JSON.stringify(result));
    }
  });
} finally { clearTimeout(budget); }
