// Native factory contract only; reduction/remount and deck interaction have separate owners.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.CREATE_ANIMATOR_URL, 'CREATE_ANIMATOR_URL is required');
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'no-preference'}],
  });
  await send('Page.navigate', {url: process.env.CREATE_ANIMATOR_URL});
  await waitFor(`Boolean(window.__animatorFactory && ['factory-a','factory-b'].every(id => {
    const e = document.getElementById(id); return e && e.isConnected && e.getBoundingClientRect().width === 48;
  }))`);
  const run = fn => evaluate('(' + fn.toString() + ')()');
  // CDP observes real listeners without replacing EventTarget or the engine.
  const pointerListeners = async () => {
    const counts = [];
    for (const id of ['factory-a', 'factory-b']) {
      const {result} = await send('Runtime.evaluate', {
        expression: `document.getElementById(${JSON.stringify(id)})`,
      });
      try {
        const {listeners} = await send('DOMDebugger.getEventListeners', {objectId: result.objectId});
        counts.push(listeners.filter(l => /^(pointer|touch|mouse)/.test(l.type)).map(l => l.type).sort());
      } finally {
        await send('Runtime.releaseObject', {objectId: result.objectId});
      }
    }
    return counts;
  };
  const beforeListeners = await pointerListeners();
  try {
    await run(() => {
      window.__factoryListenerProbe = window.__animatorFactory.create(document.getElementById('factory-a'));
      void window.__factoryListenerProbe.animate({x: 200});
      return true;
    });
    try {
      assert.deepEqual(await pointerListeners(), beforeListeners, 'active factory adds no pointer listeners');
    } finally {
      await run(() => {
        window.__factoryListenerProbe.destroy();
        delete window.__factoryListenerProbe;
        return true;
      });
    }
    const report = await run(async () => {
      const F = window.__animatorFactory;
      const box = document.getElementById('factory-a');
      const other = document.getElementById('factory-b');
      const owned = new Set();
      const rest = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
      const zero = {x: 0, y: 0, scale: 0, rotate: 0, opacity: 0};
      const deadline = performance.now() + 70_000;
      const check = (ok, message) => { if (!ok) throw new Error(message); };
      const equal = (a, b, message) => check(JSON.stringify(a) === JSON.stringify(b),
        message + ': ' + JSON.stringify({actual: a, expected: b}));
      const close = (a, b, digits, message) => check(Math.abs(a - b) < .5 * 10 ** -digits,
        message + ': ' + JSON.stringify({actual: a, expected: b, digits}));
      const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
      const until = async (predicate, message) => {
        const end = Math.min(deadline, performance.now() + 12_000);
        while (!predicate()) {
          check(performance.now() < end, message);
          await frame();
        }
      };
      const create = node => { const a = F.create(node); owned.add(a); return a; };
      const destroy = a => { a.destroy(); owned.delete(a); };
      const motionStyles = node => {
        const s = getComputedStyle(node);
        return {translate: s.translate, scale: s.scale, rotate: s.rotate, opacity: s.opacity};
      };
      const layout = node => {
        const s = getComputedStyle(node);
        return Object.fromEntries(['position', 'top', 'left', 'width', 'height', 'backgroundColor',
          'borderRadius', 'boxShadow', 'touchAction', 'cursor'].map(p => [p, s[p]]));
      };
      const settled = promise => {
        const state = {done: false, value: 'pending'};
        promise.then(value => { state.done = true; state.value = value; });
        return state;
      };
      const done = async (state, message) => {
        await until(() => state.done, message);
        check(state.value === undefined, message + ': Promise<void>');
      };
      const started = async node => {
        await until(() => node.getAnimations().some(a => a.startTime !== null && Number(a.currentTime) > 0),
          'native animation never started');
      };
      const output = {};
      try {
        box.style.cssText = ''; other.style.cssText = '';
        const originalLayout = [layout(box), layout(other)];
        equal(originalLayout.map(s => [s.left, s.top, s.width, s.height]),
          [['0px', '40px', '48px', '64px'], ['0px', '140px', '48px', '64px']], 'fixture layout');
        const a = create(box), b = create(other);
        equal(Object.keys(a).sort(), ['animate', 'decay', 'destroy', 'get', 'getVelocity', 'set', 'stop'], 'public methods only');
        check(Object.values(a).every(method => typeof method === 'function'), 'all methods callable');
        equal(a.get(), rest, 'five-channel identity'); equal(a.getVelocity(), zero, 'five zero velocities');
        a.set({x: 40, y: 8, scale: .5, rotate: 90, opacity: .3});
        equal(a.get(), {x: 40, y: 8, scale: .5, rotate: 90, opacity: .3}, 'set snapshot');
        // The source unit fixture keeps "0.5 0.5" literally; native CSSOM
        // canonically serializes equal axes as "0.5". Let the same native
        // property parse the original declaration, without a custom formatter.
        const nativeScale = document.createElement('div').style;
        nativeScale.scale = '0.5 0.5';
        equal([box.style.translate, box.style.scale, box.style.rotate, box.style.opacity],
          ['40px 8px', nativeScale.scale, '90deg', '0.3'], 'native canonical inline styles');
        a.set({width: 200, scaleX: 3, x: NaN, y: Infinity, scale: -Infinity, opacity: '0'});
        equal(a.get(), {x: 40, y: 8, scale: .5, rotate: 90, opacity: .3}, 'finite known channels only');
        check(box.style.width === '', 'unknown width did not become inline layout');
        for (const values of [{}, {width: 10, scaleX: 9, x: NaN, y: Infinity}]) {
          check(await a.animate(values) === undefined, 'empty/invalid animate resolves void');
          check(await a.decay(values) === undefined, 'empty/invalid decay resolves void');
        }
        check(box.getAnimations().length === 0, 'invalid calls create no native effects');
        equal(b.get(), rest, 'independent second node');
        b.set({x: -20}); equal(a.get().x, 40, 'second node cannot write first');
        equal([layout(box), layout(other)], originalLayout, 'factory supplies no layout/card/input styles');
        destroy(a); destroy(b);

        // Hold real WAAPI after its first committed frame. Model reads intentionally
        // are not compared with seek time: the factory has no public seek clock.
        box.style.cssText = '';
        const seek = create(box);
        const seekPromise = settled(seek.animate({x: 300}));
        await started(box);
        const animations = box.getAnimations();
        check(animations.length === 1, 'translate uses one native effect');
        for (const animation of animations) animation.pause();
        await Promise.all(animations.map(animation => animation.ready));
        const curve = F.spring.solveSpring(F.spring.toSpring(F.springs.stateChange), {from: 0, to: 300});
        const rows = [];
        for (const ms of [40, 120, 250, 400, 650]) {
          for (const animation of animations) animation.currentTime = ms;
          const shown = Number.parseFloat(getComputedStyle(box).translate);
          const expected = curve.value(ms / 1000);
          check(Math.abs(shown - expected) < .5, `original seek bound at ${ms}ms: ${shown} vs ${expected}`);
          rows.push({ms, shown, expected});
        }
        check(rows[0].shown < rows.at(-1).shown, 'seek samples actually move');
        destroy(seek); await done(seekPromise, 'destroy resolves paused pending animate');
        output.seek = rows;

        box.style.cssText = ''; other.style.cssText = '';
        const spring = create(box), independent = create(other);
        const target = {x: 120, y: -80, scale: 1.5, rotate: 45, opacity: .25};
        const finish = settled(spring.animate(target));
        await started(box);
        check(!finish.done, 'animate pending during motion');
        equal(independent.get(), rest, 'moving first node leaves second at rest');
        await done(finish, 'spring arrival');
        for (const channel of Object.keys(target)) close(spring.get()[channel], target[channel], 3, 'target ' + channel);
        // Translation is independently visible even when bounds also include rotation/scale.
        close(Number.parseFloat(getComputedStyle(box).translate), 120, 0, 'native translate rests at target');
        equal(spring.getVelocity(), zero, 'arrival zero velocity');
        destroy(spring); destroy(independent);

        // A handed release velocity must change the actual baked curve, not just get().
        box.style.cssText = '';
        const handed = create(box);
        const handedPending = settled(handed.animate({x: 100}, {velocity: {x: 900, y: Infinity, scaleX: 20}}));
        await started(box);
        const handedAnimations = box.getAnimations();
        for (const animation of handedAnimations) animation.pause();
        await Promise.all(handedAnimations.map(animation => animation.ready));
        const withVelocity = F.spring.solveSpring(F.spring.toSpring(F.springs.stateChange),
          {from: 0, to: 100, velocity: 900});
        for (const ms of [40, 120, 250]) {
          for (const animation of handedAnimations) animation.currentTime = ms;
          check(Math.abs(Number.parseFloat(getComputedStyle(box).translate) - withVelocity.value(ms / 1000)) < .5,
            'native handed-velocity curve at ' + ms);
        }
        destroy(handed); await done(handedPending, 'handed spring destruction');

        box.style.cssText = '';
        const takeover = create(box);
        const first = settled(takeover.animate({x: 300, rotate: 90}));
        await started(box);
        takeover.set({x: 10});
        await done(first, 'set takes over whole promise');
        equal(takeover.get().x, 10, 'set addressed x');
        check(takeover.getVelocity().rotate !== 0, 'unaddressed rotate continues');
        const second = settled(takeover.animate({x: -100}));
        await started(box);
        const third = settled(takeover.decay({x: 800}));
        await done(second, 'decay interrupts animate');
        const fourth = settled(takeover.animate({x: 0}));
        await done(third, 'animate interrupts decay');
        takeover.set({x: 0, rotate: 0});
        await done(fourth, 'set interrupts later animate');
        const stopping = settled(takeover.animate({x: 200, rotate: 30}));
        await until(() => takeover.get().x > 0 && takeover.get().x < 200,
          'stop fixture never moved between endpoints');
        takeover.stop(); await done(stopping, 'stop resolves animate');
        const frozen = takeover.get(), frozenStyle = motionStyles(box);
        check(frozen.x > 0 && frozen.x < 200, 'stop holds in-flight value, not an endpoint');
        equal(takeover.getVelocity(), zero, 'stop zeros all velocities');
        await frame(); await frame();
        equal(takeover.get(), frozen, 'stop model frozen');
        equal(motionStyles(box), frozenStyle, 'stop native styles frozen');
        check(box.getAnimations().length === 0, 'stop retires native effects');
        destroy(takeover);

        // Natural completion, not seek/finish(), proves analytic rests and void promises.
        box.style.cssText = ''; other.style.cssText = '';
        const coast = create(box), endpoints = create(other);
        const velocities = {x: 900, y: -600, scale: .8, rotate: 90};
        const coastDone = settled(coast.decay(velocities));
        endpoints.set({opacity: .5});
        const low = settled(endpoints.decay({opacity: -5}));
        await done(low, 'lower opacity endpoint');
        equal(endpoints.get().opacity, 0, 'opacity stops at zero');
        equal(getComputedStyle(other).opacity, '0', 'native opacity zero');
        endpoints.set({opacity: .5});
        await done(settled(endpoints.decay({opacity: 5})), 'upper opacity endpoint');
        equal(endpoints.get().opacity, 1, 'opacity stops at one');
        equal(getComputedStyle(other).opacity, '1', 'native opacity one');
        await done(coastDone, 'all decay channels naturally stop');
        const precisions = {x: 0, y: 0, scale: 3, rotate: 1};
        for (const channel of Object.keys(velocities)) {
          const expected = F.decay.solveDecay({from: rest[channel], velocity: velocities[channel]}).rest;
          close(coast.get()[channel], expected, precisions[channel], 'decay rest ' + channel);
        }
        check(Math.abs(Number.parseFloat(getComputedStyle(box).translate) - F.decay.solveDecay({from: 0, velocity: 900}).rest) < 1,
          'original native decay rest bound');
        equal(coast.getVelocity(), zero, 'decay rests with zero velocity');
        destroy(coast); destroy(endpoints);

        box.style.cssText = '';
        const mixed = create(box);
        const mixedDone = settled(mixed.decay({x: 1200, rotate: 90}));
        await started(box);
        mixed.set({x: 0});
        await done(mixedDone, 'mixed decay resolves on addressed-axis takeover');
        equal(mixed.get().x, 0, 'mixed takeover x');
        check(mixed.getVelocity().rotate > 0, 'mixed unaddressed coast continues');
        const pending = settled(mixed.animate({x: 200, opacity: .2}));
        await started(box);
        mixed.destroy();
        await done(pending, 'destroy resolves pending channels');
        const destroyed = mixed.get(), destroyedStyle = motionStyles(box);
        check(box.getAnimations().length === 0, 'destroy cancels all native effects');
        mixed.set({x: 999, y: 50, scale: 2, rotate: 180, opacity: 0});
        check(await mixed.animate({x: 999}) === undefined, 'destroyed animate void');
        check(await mixed.decay({x: 500, scale: 1}) === undefined, 'destroyed decay void');
        mixed.stop(); mixed.destroy();
        await frame(); await frame();
        equal(mixed.get(), destroyed, 'destroy permanently inert snapshot');
        equal(motionStyles(box), destroyedStyle, 'destroy permanently inert DOM');
        equal(mixed.getVelocity(), zero, 'destroy zero velocities');
        check(box.getAnimations().length === 0, 'destroy cannot restart effects');
        owned.delete(mixed);

        box.style.cssText = 'will-change: contents';
        const promotion = create(box);
        promotion.set({x: 40, scale: .5});
        const promoted = box.style.willChange.split(',').map(s => s.trim());
        check(['contents', 'translate', 'scale'].every(p => promoted.includes(p)), 'native promotion merges caller will-change');
        await until(() => box.style.willChange === 'contents', 'native promotion does not restore caller value');
        output.promotion = {merged: promoted, restored: box.style.willChange};
        // This observes restoration, not the upstream fake-clock 499/500ms boundary.
        destroy(promotion);
        box.style.cssText = ''; other.style.cssText = '';
        return output;
      } finally {
        for (const animator of owned) animator.destroy();
      }
    });
    assert.deepEqual(await pointerListeners(), beforeListeners, 'factory adds no pointer listeners');
    assert.deepEqual(exceptions, []);
    console.log('Real factory: five channels, filtering, exact styles, independent nodes, native stateChange seek (<0.5px), handed velocity, arrival/takeover promises, decay rests/endpoints, stop/destroy and promotion restoration passed. ' + JSON.stringify(report));
  } finally {
    await run(() => { window.__animatorFactory?.cleanup(); return true; });
  }
  assert.equal(await evaluate('document.getAnimations().length'), 0);
});
