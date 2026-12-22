// Native Chromium evidence for the factory pinned to Astryx
// 476a3153417dbf75c565f7df05b0784e94ddd59e. Coarse pointer is CDP
// emulation, not physical-device, React/hydration, or WebKit acceptance.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.CREATE_ANIMATOR_URL, 'Set CREATE_ANIMATOR_URL to the compiled Dioxus fixture');
const budget = setTimeout(() => { throw new Error('Factory reduction exceeded 75s'); }, 75_000);
try {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    const run = (fn, arg) => evaluate(`(${fn.toString()})(${JSON.stringify(arg)})`);
    await send('Page.bringToFront');
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
    await send('Page.navigate', {url: process.env.CREATE_ANIMATOR_URL});
    await waitFor('Boolean(window.__animatorFactory && document.getElementById("factory-b"))');

    async function reducedCase({coarse, tempo}) {
      const check = (ok, label, evidence) => {
        if (!ok) throw new Error(label + ': ' + JSON.stringify(evidence));
      };
      check(matchMedia('(prefers-reduced-motion: reduce)').matches, 'native reduced media');
      check(matchMedia('(pointer: coarse)').matches === coarse, 'native pointer media');
      if (!coarse) check(matchMedia('(pointer: fine)').matches, 'native fine media');
      const F = window.__animatorFactory, box = document.getElementById('factory-a');
      box.style.cssText = '';
      box.style.setProperty('--_astryx-motion-tempo', String(tempo));
      const a = F.create(box), seen = new Set(), effects = [];
      const inspect = () => {
        for (const animation of box.getAnimations()) {
          check(animation instanceof Animation && animation.effect instanceof KeyframeEffect, 'native WAAPI');
          if (seen.has(animation)) continue;
          seen.add(animation);
          const frames = animation.effect.getKeyframes();
          const properties = [...new Set(frames.flatMap(frame => Object.keys(frame)
            .filter(key => !['offset', 'computedOffset', 'easing', 'composite'].includes(key))))];
          // The source's 60s end hold is not transition time.
          effects.push({properties, ms: Number(animation.effect.getTiming().duration) - 60_000});
        }
      };
      const sample = () => {
        inspect();
        const style = getComputedStyle(box), rect = box.getBoundingClientRect();
        const scale = style.scale === 'none' ? 1 : parseFloat(style.scale);
        const x = style.translate === 'none' ? 0 : parseFloat(style.translate);
        return {x, scale, opacity: Number(style.opacity), center: rect.left + rect.width / 2};
      };
      const frames = [], landed = [];
      const style = box.style, originalDescriptor = Object.getOwnPropertyDescriptor(style, 'setProperty');
      const setProperty = style.setProperty.bind(style);
      // Observe the actual source-owned style write; never replace the clock,
      // physics, media queries, Element.animate, or compositor.
      style.setProperty = (property, value, priority) => {
        const before = style.getPropertyValue(property);
        const opacity = Number(getComputedStyle(box).opacity);
        setProperty(property, value, priority);
        const isTargetWrite = (property === 'translate' && parseFloat(value) === 300)
          || (property === 'scale' && parseFloat(value) === 2);
        // Initial identity bookkeeping is not a travel landing.
        if (isTargetWrite && style.getPropertyValue(property) !== before) {
          landed.push({property, opacity, value});
        }
      };
      try {
        let done = false;
        const promise = a.animate({x: 300, scale: 2}).then(() => { done = true; });
        const sameTask = {values: a.get(), shown: sample()};
        frames.push(sameTask.shown);
        while (!done) {
          await new Promise(requestAnimationFrame);
          frames.push(sample());
        }
        await promise;
        if (!coarse) {
          check(sameTask.values.x === 300 && sameTask.values.scale === 2, 'fine same-task model', sameTask);
          check(sameTask.shown.x === 300 && sameTask.shown.scale === 2, 'fine same-task DOM', sameTask);
          check(effects.length === 0, 'fine creates no animation', effects);
        } else {
          check(frames.every(f => (f.x === 0 || f.x === 300) && (f.scale === 1 || f.scale === 2)), 'endpoint-only x AND scale', frames);
          check(frames.every(f => Math.abs(f.center - (24 + f.x)) < 0.05), 'native center follows endpoint translate', frames);
          const jump = frames.findIndex(f => f.x === 300);
          check(jump > 0, 'dip starts in place', frames);
          const before = frames.slice(0, jump), after = frames.slice(jump);
          check(before.every((f, i) => i === 0 || f.opacity <= before[i - 1].opacity + 0.01), 'monotonic fade out', before);
          check(after.every((f, i) => i === 0 || f.opacity >= after[i - 1].opacity - 0.01), 'monotonic fade in', after);
          // Pinned native interaction test: style-write landing opacity <0.1.
          // The separate controlled MODEL suite retains both original <0.05
          // assertions; a native CSS read is not that model observable.
          for (const property of ['translate', 'scale']) {
            const writes = landed.filter(row => row.property === property);
            check(writes.length === 1 && writes[0].opacity < 0.1, 'single native source landing below0.1 ' + property, writes);
          }
          check(effects.length === 2 && effects.every(e => e.properties.length === 1 && e.properties[0] === 'opacity'), 'only two native opacity fades', effects);
          check(Math.abs(effects[0].ms - 100) < 0.001 && effects[1].ms > 0 && effects[1].ms <= 100, 'dip fixed 200ms cap, not tempo-scaled', effects);
        }
        check(a.get().x === 300 && a.get().scale === 2 && Number(getComputedStyle(box).opacity) === 1, 'dip final', a.get());
        seen.clear(); effects.length = 0;
        let opacityDone = false;
        const opacityPromise = a.animate({opacity: 0.25}).then(() => { opacityDone = true; });
        inspect();
        if (coarse) {
          const native = box.getAnimations();
          check(native.length === 1, 'opacity-only native effect');
          await Promise.all(native.map(animation => animation.ready));
        } else {
          check(Number(getComputedStyle(box).opacity) === 0.25, 'fine opacity lands same task');
        }
        while (!opacityDone) { await new Promise(requestAnimationFrame); inspect(); }
        await opacityPromise;
        check(Number(getComputedStyle(box).opacity) === 0.25, 'opacity-only final');
        if (coarse) check(effects.length === 1 && effects[0].properties.join() === 'opacity' && Math.abs(effects[0].ms - 200) < 0.001, 'opacity-only fixed 200ms unscaled by tempo', effects);
        return {coarse, tempo, frames: frames.length, landed, opacityEffects: effects};
      } finally {
        if (originalDescriptor) Object.defineProperty(style, 'setProperty', originalDescriptor);
        else delete style.setProperty;
        a.destroy();
      }
    }

    const results = [await run(reducedCase, {coarse: false, tempo: 4})];
    await send('Emulation.setDeviceMetricsOverride', {width: 800, height: 600, deviceScaleFactor: 1, mobile: true});
    await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
    await waitFor('matchMedia("(pointer: coarse)").matches');
    for (const tempo of [1, 4]) results.push(await run(reducedCase, {coarse: true, tempo}));

    async function decayCase(coarse) {
      const check = (ok, label, evidence) => { if (!ok) throw new Error(label + ': ' + JSON.stringify(evidence)); };
      check(matchMedia('(prefers-reduced-motion: reduce)').matches && matchMedia('(pointer: coarse)').matches === coarse, 'actual decay media');
      const F = window.__animatorFactory, box = document.getElementById('factory-a');
      box.style.cssText = '';
      box.style.setProperty('--_astryx-motion-tempo', '4');
      const a = F.create(box), lambda = -1000 * Math.log(0.998);
      const expected = {scale: 1 + 0.8 / lambda, rotate: 90 / lambda, opacity: 0.5 - 0.4 / lambda};
      const rows = [], transitionEffects = new Map();
      try {
        a.set({opacity: 0.5});
        let done = false;
        const pending = a.decay({x: 1200, y: -600, scale: 0.8, rotate: 90, opacity: -0.4}).then(() => { done = true; });
        const native = box.getAnimations();
        const translate = native.find(animation => 'translate' in animation.effect.getKeyframes()[0]);
        check(Boolean(translate), 'reduction retains real native translate coast');
        await Promise.all(native.map(animation => animation.ready));
        while (Number(translate.currentTime) < 300) {
          await new Promise(requestAnimationFrame);
          const t = Number(translate.currentTime) / 1000;
          const style = getComputedStyle(box), rect = box.getBoundingClientRect();
          const xy = (style.translate === 'none' ? '0 0' : style.translate).split(/\s+/).map(parseFloat);
          const before = performance.now(), values = a.get(), velocity = a.getVelocity(), after = performance.now();
          const row = {t, xy, values, velocity}; rows.push(row);
          for (const [axis, v0, index] of [['x', 1200, 0], ['y', -600, 1]]) {
            const position = v0 * -Math.expm1(-lambda * t) / lambda;
            check(Math.abs(xy[index] - position) < 0.5, 'native decay independent exponential ' + axis, row);
            const low = Math.exp(-lambda * Math.max(0, (before - Number(translate.startTime)) / 1000));
            const high = Math.exp(-lambda * Math.max(0, (after - Number(translate.startTime)) / 1000));
            check(velocity[axis] / v0 <= low + 0.001 && velocity[axis] / v0 >= high - 0.001, 'actual velocity independent exponential ' + axis, row);
          }
          check(Math.abs(rect.left + rect.width / 2 - 24 - xy[0]) < 0.05 && Math.abs(rect.top + rect.height / 2 - 72 - xy[1]) < 0.05, 'native decay centers', row);
          for (const key of ['scale', 'rotate', 'opacity']) {
            if (key === 'opacity') continue; // Opacity is the replacement fade, not the original coast.
            const value = key === 'scale' ? (style.scale === 'none' ? 1 : parseFloat(style.scale)) : (style.rotate === 'none' ? 0 : parseFloat(style.rotate));
            check(Math.min(Math.abs(value - (key === 'scale' ? 1 : 0)), Math.abs(value - expected[key])) < 0.0001, 'non-translate decay is endpoint-only ' + key, row);
          }
          for (const animation of box.getAnimations()) {
            const keys = Object.keys(animation.effect.getKeyframes()[0]).filter(key => !['offset', 'computedOffset', 'easing', 'composite'].includes(key));
            check(keys.every(key => ['translate', 'opacity'].includes(key)), 'no native scale/rotate coast under reduction', keys);
            if (keys.includes('opacity')) transitionEffects.set(animation, Number(animation.effect.getTiming().duration) - 60_000);
          }
        }
        check(!done && a.getVelocity().x > 0, 'coast survives planned transition', rows.at(-1));
        for (const key of Object.keys(expected)) check(Math.abs(a.get()[key] - expected[key]) < 0.0001, 'planned non-translate rest ' + key, a.get());
        check(coarse ? transitionEffects.size > 0 && [...transitionEffects.values()].every(ms => ms <= 100) : transitionEffects.size === 0, 'coarse fade / fine instant transition', [...transitionEffects.values()]);
        await pending;
        check(done, 'actual decay promise settles');
        const final = a.get(), rect = box.getBoundingClientRect();
        check(Math.abs(final.x - 1200 / lambda) < 0.001 && Math.abs(final.y + 600 / lambda) < 0.001, 'source analytic decay rest', final);
        check(Math.abs(rect.left + rect.width / 2 - 24 - final.x) < 0.05 && Math.abs(rect.top + rect.height / 2 - 72 - final.y) < 0.05, 'native coast final position', final);
        return {coarse, samples: rows.length, final};
      } finally { a.destroy(); }
    }
    const coasts = [await run(decayCase, true)];
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await waitFor('matchMedia("(pointer: fine)").matches && !matchMedia("(pointer: coarse)").matches');
    coasts.push(await run(decayCase, false));

    // Lifecycle motion must actually run, rather than be made instant by
    // reduction. Factory destroy is permanent; internal dispose is reusable.
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
    const lifecycle = await run(async () => {
      const check = (ok, label, evidence) => { if (!ok) throw new Error(label + ': ' + JSON.stringify(evidence)); };
      check(!matchMedia('(prefers-reduced-motion: reduce)').matches, 'native lifecycle media');
      const F = window.__animatorFactory, first = document.getElementById('factory-a'), second = document.getElementById('factory-b');
      first.style.cssText = ''; second.style.cssText = '';
      const {animator: a, attach} = F.attachable();
      const fresh = document.createElement('div');
      fresh.style.cssText = 'position:absolute;left:0;top:240px;width:48px;height:64px';
      document.body.append(fresh);
      const rest = {x: 0, y: 0, scale: 1, rotate: 0, opacity: 1};
      const isRest = () => JSON.stringify(a.get()) === JSON.stringify(rest);
      try {
        a.set({x: 25, scale: 2}); a.stop();
        await Promise.all([a.animate({x: 100}), a.decay({x: 1200, scale: 1})]);
        check(isRest() && first.getAnimations().length === 0 && second.getAnimations().length === 0, 'inactive before attach', a.get());
        attach(first); a.set({x: 35, y: 8, scale: 1.25, rotate: 12, opacity: 0.6});
        const held = {translate: first.style.translate, scale: first.style.scale, rotate: first.style.rotate, opacity: first.style.opacity};
        const pending = a.animate({x: 300, scale: 2, opacity: 0.3});
        const native = first.getAnimations();
        check(native.length > 0, 'attached animator creates native motion');
        await Promise.all(native.map(animation => animation.ready));
        attach(first); // Same node must not reset or cancel.
        check(first.getAnimations().length > 0, 'same attach preserves pending native motion');
        attach(second);
        await pending;
        check(isRest(), 'replacement resets public model', a.get());
        check(first.getAnimations().length === 0 && native.every(animation => animation.playState === 'idle'), 'replacement cancels outgoing native animations');
        check(Object.entries(held).every(([key, value]) => first.style[key] === value), 'old node keeps inline channel styles', {held, actual: first.style.cssText});
        check(Math.abs(second.getBoundingClientRect().left) < 0.05 && Math.abs(second.getBoundingClientRect().width - 48) < 0.05, 'new node starts at native rest');
        a.set({x: 80, opacity: 0.7});
        const coast = a.decay({x: 900, rotate: 60});
        const secondNative = second.getAnimations();
        await Promise.all(secondNative.map(animation => animation.ready));
        attach(null);
        await coast;
        check(isRest() && second.getAnimations().length === 0, 'null attachment settles pending coast and resets', a.get());
        const detachedStyles = second.style.cssText;
        a.set({x: 99}); await a.animate({x: 111}); await a.decay({x: 800});
        check(isRest() && second.style.cssText === detachedStyles, 'detached calls inactive');
        attach(second);
        // Original attach() rebuilds non-default/held-identity channels only.
        // Reusing a detached node preserves its old nonidentity inline styles,
        // although the factory model reset to REST. Do not silently repair that
        // upstream quirk or call model reset native reused-node paint parity.
        const reusedView = getComputedStyle(second);
        check(isRest() && second.style.translate === '80px' && second.style.opacity === '0.7'
          && Number.parseFloat(reusedView.translate) === 80 && Number(reusedView.opacity) === 0.7,
          'reused-node source nonidentity style/model distinction', {model:a.get(),detachedStyles,actual:second.style.cssText});
        // A held identity is separately released back to its matching sheet.
        check(second.style.rotate === '' && reusedView.rotate === 'none', 'source rotate identity release');
        attach(fresh);
        check(isRest() && Math.abs(fresh.getBoundingClientRect().left) < 0.05, 'fresh remount starts at native rest');
        const finalPending = a.animate({x: 250, opacity: 0.2});
        const finalNative = fresh.getAnimations();
        await Promise.all(finalNative.map(animation => animation.ready));
        a.destroy(); await finalPending;
        const destroyed = a.get(), destroyedStyles = fresh.style.cssText, oldStyles = first.style.cssText, secondStyles = second.style.cssText;
        check(fresh.getAnimations().length === 0 && finalNative.every(animation => animation.playState === 'idle'), 'destroy cancels native motion');
        check(Object.values(a.getVelocity()).every(value => value === 0), 'destroy clears all velocities');
        attach(first); attach(null); attach(second);
        a.set({x: 999, y: 44}); a.stop(); a.destroy();
        await Promise.all([a.animate({x: 333}), a.decay({x: 1200, scale: 2})]);
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        check(JSON.stringify(a.get()) === JSON.stringify(destroyed), 'destroy permanent despite later attach', a.get());
        check(first.style.cssText === oldStyles && second.style.cssText === secondStyles && fresh.style.cssText === destroyedStyles && first.getAnimations().length === 0 && second.getAnimations().length === 0 && fresh.getAnimations().length === 0, 'destroy cannot affect later nodes');
        // Fixture teardown calls the actual tracked objects' destroy, including
        // one with live native effects, and settles their public promises.
        const live = F.create(first), livePending = live.animate({x: 400, opacity: 0.4});
        const liveNative = first.getAnimations();
        check(liveNative.length > 0, 'live effects before fixture cleanup');
        await Promise.all(liveNative.map(animation => animation.ready));
        F.cleanup(); await livePending;
        check(!window.__animatorFactory && document.getAnimations().length === 0 && liveNative.every(animation => animation.playState === 'idle'), 'actual fixture teardown cancels all native animations');
        return {replacement: true, detach: true, freshRemount: true, reusedNodeInlineQuirkPreserved: true, permanentDestroy: true, cleanup: true};
      } finally { a.destroy(); fresh.remove(); if (window.__animatorFactory) F.cleanup(); }
    });
    assert.equal(await evaluate('document.getAnimations().length'), 0);
    assert.deepEqual(exceptions, []);
    console.log('Factory native reduction/lifecycle passed: ' + JSON.stringify({results, coasts, lifecycle}));
  });
} finally { clearTimeout(budget); }
