import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.MOTION_URL ?? 'http://127.0.0.1:8296'});
  await waitFor(`typeof window.__motionFoundation?.create === 'function'`);
  const initial = await evaluate(`(() => {
    const fixture = window.__motionFoundation;
    const targets = [document.getElementById('motion-a'), document.getElementById('motion-b')];
    window.bakeReads = [];
    window.bakeFrames = [];
    window.bakeCurve = {duration: 1, at(time) { bakeReads.push(time); return 100 * time; }, velocity() { return 100; }};
    window.bakeNativeCalls = [0, 0];
    window.bakeRestores = targets.map((element, index) => {
      const original = element.animate;
      element.animate = function(...args) { bakeNativeCalls[index]++; return original.apply(this, args); };
      return () => { element.animate = original; };
    });
    const options = {now: () => 0, requestFrame: callback => bakeFrames.push(callback)};
    window.bakeEngines = targets.map(element => fixture.create(element, options));
    bakeEngines[0].play({x: bakeCurve});
    const firstInterior = bakeReads.filter(time => time > 0 && time < 1).length;
    bakeReads.length = 0;
    bakeEngines[1].play({x: bakeCurve});
    const secondInterior = bakeReads.filter(time => time > 0 && time < 1).length;
    const first = targets[0].getAnimations()[0].effect;
    const second = targets[1].getAnimations()[0].effect;
    return {firstInterior, secondInterior, nativeCalls: [...bakeNativeCalls],
      framesMatch: JSON.stringify(first.getKeyframes()) === JSON.stringify(second.getKeyframes()),
      targetCorrect: second.target === targets[1]};
  })()`);
  assert.ok(initial.firstInterior > 0, 'the first motion really samples its curve');
  assert.equal(initial.secondInterior, 0, 'one task samples a shared source curve once');
  assert.deepEqual(initial.nativeCalls, [1, 0], 'the second target receives a copy of the parsed effect');
  assert.equal(initial.framesMatch, true);
  assert.equal(initial.targetCorrect, true);

  // This evaluate runs in another browser task, after the previous microtask checkpoint.
  const later = await evaluate(`(() => {
    const element = document.createElement('div'); document.body.append(element);
    let calls = 0; const original = element.animate;
    element.animate = function(...args) { calls++; return original.apply(this, args); };
    bakeReads.length = 0;
    const engine = __motionFoundation.create(element, {now: () => 0, requestFrame: callback => bakeFrames.push(callback)});
    engine.play({x: bakeCurve});
    const result = {calls, interior: bakeReads.filter(time => time > 0 && time < 1).length};
    engine.dispose(); element.remove(); return result;
  })()`);
  assert.equal(later.calls, 1, 'a later task cannot reuse the earlier parsed effect');
  assert.ok(later.interior > 0, 'sample reuse expires at the same microtask checkpoint');

  const restValues = await evaluate(`(() => {
    const elements = [document.createElement('div'), document.createElement('div')];
    elements.forEach(element => document.body.append(element));
    const engines = elements.map((element, index) => __motionFoundation.create(element, {
      initial: {y: 10 + index * 10}, now: () => 0, requestFrame: callback => bakeFrames.push(callback),
    }));
    engines.forEach(engine => engine.play({x: bakeCurve}));
    const first = elements[0].getAnimations()[0].effect.getKeyframes();
    const second = elements[1].getAnimations()[0].effect.getKeyframes();
    const result = {first: first[0].translate, second: second[0].translate};
    engines.forEach(engine => engine.dispose()); elements.forEach(element => element.remove());
    return result;
  })()`);
  assert.equal(restValues.first, '0px 10px');
  assert.equal(restValues.second, '0px 20px', 'rest values participate in the channel cache key');
  const commit = await evaluate(`(() => {
    const element = document.createElement('div'); document.body.append(element);
    const engine = __motionFoundation.create(element, {now: () => 0, requestFrame: callback => bakeFrames.push(callback)});
    engine.set({x: 9, opacity: 0.5});
    engine.set({rotate: 12, scale: 0.8});
    const promotion = element.style.willChange;
    const original = window.getComputedStyle, reads = [];
    window.getComputedStyle = function(target, ...args) {
      if (target === element) reads.push(['translate', 'rotate', 'scale', 'opacity'].map(name => target.style.getPropertyValue(name)));
      return original.call(this, target, ...args);
    };
    try { engine.set({x: 0, rotate: 0, scale: 1, opacity: 1}); }
    finally { window.getComputedStyle = original; }
    engine.dispose(); element.remove();
    return {promotion, reads};
  })()`);
  assert.equal(commit.promotion, 'translate, opacity, rotate, scale', 'promotion keeps the order in which source channels join');
  assert.deepEqual(commit.reads, [['', '', '', '']], 'one identity-release style read after all channel writes');
  await evaluate(`bakeEngines.forEach(engine => engine.dispose()); bakeRestores.forEach(restore => restore()); bakeFrames.splice(0).forEach(callback => callback(0))`);
  assert.deepEqual(exceptions, []);
  console.log('motion presentation: task-local samples, parsed-effect copy, expiry, and rest-value separation');
});
