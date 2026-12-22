// Only trusted clicks invoke public Rust operations. JS observes DOM/native WAAPI;
// it never imports or calls a factory, bridge, or motion implementation.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.RUST_ANIMATOR_URL, 'RUST_ANIMATOR_URL must name the compiled rust_animator example');
const budget = setTimeout(() => { throw new Error('Rust animator browser suite exceeded 75s'); }, 75_000);
try {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Page.bringToFront');
    await send('Emulation.setDeviceMetricsOverride', {width: 800, height: 1000, deviceScaleFactor: 1, mobile: false});
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
    const text = id => evaluate(`document.getElementById(${JSON.stringify('rust-' + id)})?.textContent`);
    const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
    const click = async name => {
      const point = await evaluate(`(() => {
        const e = document.getElementById(${JSON.stringify('rust-' + name)});
        if (!e) throw new Error('Missing Rust control');
        const r = e.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2};
      })()`);
      await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...point});
      await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point});
      await frames();
      if (name !== 'toggle-panel') assert.ok(!(await text('status')).startsWith('error:'), await text('status'));
    };
    const fresh = async () => {
      await send('Page.navigate', {url: process.env.RUST_ANIMATOR_URL});
      await waitFor('document.getElementById("rust-ready")?.textContent === "true"');
      assert.equal(await evaluate('typeof window.__animatorFactory'), 'undefined');
    };
    const snapshot = async () => {
      await click('snapshot');
      return {
        values: (await text('values')).split(',').map(Number),
        velocities: (await text('velocities')).split(',').map(Number),
      };
    };
    const styles = (id = 'a') => evaluate(`(() => {
      const s = getComputedStyle(document.getElementById('rust-${id}'));
      return [s.translate,s.scale,s.rotate,s.opacity];
    })()`);
    const started = () => waitFor('document.getElementById("rust-a").getAnimations().some(a => a.startTime !== null && Number(a.currentTime) > 0)');
    const done = name => waitFor(`document.getElementById('rust-settlement').textContent === ${JSON.stringify('ok:' + name)}`);
    const rest = [0, 0, 1, 0, 1], zero = [0, 0, 0, 0, 0];
    const equalRest = async () => assert.deepEqual(await snapshot(), {values: rest, velocities: zero});
    // Independent closed form of the pinned response=.55, dampingRatio=1
    // stateChange spring. This is an assertion oracle, never runtime physics.
    const springAt = (target, velocity, t) => {
      const omega = 2 * Math.PI / .55;
      return target + (-target + (velocity - omega * target) * t) * Math.exp(-omega * t);
    };
    const seek = async (target, velocity) => {
      await started();
      assert.equal(await text('settlement'), `pending:${velocity ? 'animate-velocity' : 'animate'}`);
      const shown = await evaluate(`(async () => {
        const node = document.getElementById('rust-a');
        const animations = node.getAnimations();
        if (animations.length !== 1) throw new Error('Expected one native translate effect');
        for (const animation of animations) animation.pause();
        await Promise.all(animations.map(animation => animation.ready));
        for (const animation of animations) animation.currentTime = 120;
        return Number.parseFloat(getComputedStyle(node).translate);
      })()`);
      assert.ok(Math.abs(shown - springAt(target, velocity, .12)) < .5,
        `Original native seek bound: ${shown} vs ${springAt(target, velocity, .12)}`);
      // Model snapshots intentionally do not pretend WAAPI seeking changes its clock.
      await click('stop');
      await done(velocity ? 'animate-velocity' : 'animate');
    };

    await fresh();
    await equalRest();
    await click('set');
    await equalRest(); // Initially detached calls are inert.
    await click('attach-a');
    await click('set');
    assert.deepEqual((await snapshot()).values, [40, 8, .5, 90, .3]);
    const canonicalScale = await evaluate(`(() => { const s = document.createElement('div').style; s.scale = '0.5 0.5'; return s.scale; })()`);
    assert.deepEqual(await styles(), ['40px 8px', canonicalScale, '90deg', '0.3']);
    await click('clone-set');
    assert.deepEqual((await snapshot()).values, [60, 8, .5, 90, .3]);
    await click('set-x');
    await click('set-invalid');
    assert.deepEqual((await snapshot()).values, [80, 8, .5, 90, .3]);
    await click('peer');
    assert.deepEqual((await snapshot()).values, [80, 8, .5, 90, .3]);
    // Computed CSS serializes the zero second axis differently from inline CSS.
    // Compare against the native computed property, not a custom normalizer.
    const peerTranslate = await evaluate(`(() => {
      const reference = document.createElement('div');
      reference.style.translate = '30px 0px'; document.body.append(reference);
      try { return getComputedStyle(reference).translate; } finally { reference.remove(); }
    })()`);
    assert.equal((await styles('b'))[0], peerTranslate);
    assert.equal((await styles('b'))[3], '0.8');
    await click('reset');
    await click('animate');
    await seek(300, 0);
    await click('reset');
    await click('animate-velocity');
    await seek(120, 900);

    await click('reset');
    await click('animate-multi');
    await started();
    await click('set-x');
    await done('animate-multi');
    const takeover = await snapshot();
    assert.equal(takeover.values[0], 80);
    assert.ok(takeover.velocities[3] > 0, 'unaddressed rotate continues after whole future settles');
    await click('stop');
    const frozen = await snapshot(), frozenStyle = await styles();
    assert.deepEqual(frozen.velocities, zero);
    await frames();
    assert.deepEqual(await snapshot(), frozen);
    assert.deepEqual(await styles(), frozenStyle);
    assert.equal(await evaluate('document.getElementById("rust-a").getAnimations().length'), 0);

    await click('reset');
    const arrivalsBeforeDrop = await text('arrivals');
    await click('drop-future');
    await started();
    await waitFor('Number.parseFloat(getComputedStyle(document.getElementById("rust-a")).translate) > 20');
    await waitFor('document.getElementById("rust-a").getAnimations().length === 0');
    assert.equal((await snapshot()).values[0], 300, 'dropping unpolled future does not cancel motion');
    assert.equal(await text('arrivals'), arrivalsBeforeDrop, 'dropped future has no awaiting fixture task');
    await click('reset');
    await click('decay');
    await started();
    const coasting = await snapshot();
    assert.ok(coasting.values[0] > 0 && coasting.velocities[0] > 0, 'positive release coasts forward');
    await done('decay');
    assert.ok((await snapshot()).values[0] > 100, 'natural decay arrival is forward');
    assert.deepEqual((await snapshot()).velocities, zero);

    await click('set');
    const oldPaint = await styles();
    await click('detach');
    await equalRest();
    assert.deepEqual(await styles(), oldPaint, 'detachment leaves old paint');
    await click('set-x');
    await equalRest();
    // Reusing a painted node resets the model, NOT its old inline paint.
    await click('attach-a');
    await equalRest();
    assert.deepEqual(await styles(), oldPaint, 'same painted node retains the source attachment quirk');
    await click('detach');
    // Fresh page supplies genuinely fresh nodes (the peer previously painted b).
    await fresh();
    await click('attach-b');
    await equalRest();
    assert.deepEqual(await styles('b'), ['none', 'none', 'none', '1']);
    await click('attach-a');
    await click('animate');
    await started();
    await click('destroy');
    await done('animate');
    const destroyed = await snapshot(), destroyedPaint = await styles();
    assert.deepEqual(destroyed.velocities, zero);
    await click('attach-b');
    await click('set');
    await click('animate');
    await done('animate');
    await click('decay');
    await done('decay');
    await click('destroy');
    assert.deepEqual(await snapshot(), destroyed, 'destroyed clone remains inert');
    assert.deepEqual(await styles(), destroyedPaint);
    assert.equal(await evaluate('document.getAnimations().length'), 0);

    await fresh();
    await click('attach-a');
    await click('animate');
    await started();
    await evaluate('window.__rustRetiredNode = document.getElementById("rust-a"); true');
    await click('toggle-panel');
    await waitFor('!document.getElementById("rust-ready")');
    assert.equal(await evaluate('window.__rustRetiredNode.getAnimations().length'), 0, 'caller use_drop destroys pending motion');
    await click('toggle-panel');
    await waitFor('document.getElementById("rust-ready")?.textContent === "true"');
    await equalRest();
    await click('attach-a');
    assert.deepEqual(await styles(), ['none', 'none', 'none', '1']);
    await click('animate');
    await done('animate');
    assert.equal((await snapshot()).values[0], 300, 'remounted public handle works and arrives');
    await click('toggle-panel');
    await evaluate('delete window.__rustRetiredNode; true');
    assert.equal(await evaluate('document.getAnimations().length'), 0);
    // Mandatory reduction also crosses the actual Rust API; no opt-out exists.
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
    await fresh();
    assert.equal(await evaluate('matchMedia("(pointer: fine)").matches'), true);
    await click('attach-a');
    await click('animate');
    await done('animate');
    assert.equal((await snapshot()).values[0], 300);
    assert.equal(await evaluate('document.getAnimations().length'), 0, 'fine reduction lands without native effects');
    await click('toggle-panel');

    await send('Emulation.setDeviceMetricsOverride', {width: 800, height: 1000, deviceScaleFactor: 1, mobile: true});
    await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
    await fresh();
    assert.equal(await evaluate('matchMedia("(pointer: coarse)").matches'), true);
    await click('attach-a');
    await click('animate');
    const reduced = await evaluate(`(async () => {
      const node = document.getElementById('rust-a'), frames = [], effects = new Set();
      const properties = new Set();
      do {
        for (const animation of node.getAnimations()) {
          effects.add(animation);
          for (const keyframe of animation.effect.getKeyframes()) {
            for (const key of Object.keys(keyframe)) {
              if (!['offset','computedOffset','easing','composite'].includes(key)) properties.add(key);
            }
          }
        }
        const style = getComputedStyle(node);
        frames.push(style.translate === 'none' ? 0 : parseFloat(style.translate));
        await new Promise(requestAnimationFrame);
      } while (document.getElementById('rust-settlement').textContent !== 'ok:animate');
      return {frames, properties:[...properties], effects:effects.size};
    })()`);
    assert.ok(reduced.frames.length > 1 && reduced.frames.every(x => x === 0 || x === 300), 'coarse reduction has no intermediate travel');
    assert.deepEqual(reduced.properties, ['opacity'], 'only native opacity effects under coarse reduction');
    assert.equal(reduced.effects, 2, 'source fade-out and fade-in both observed');
    assert.equal((await snapshot()).values[0], 300);
    await click('toggle-panel');
    assert.equal(await evaluate('document.getAnimations().length'), 0);
    assert.deepEqual(exceptions, []);
    console.log('Public Rust animator: detached/attached values, shared clones, finite filtering, independent peer, native spring/velocity seek (<0.5px), takeover, stop, dropped eager future, decay arrival, attachment quirks, explicit destroy, caller-owned unmount/remount and mandatory native fine/coarse reduction passed.');
  });
} finally {
  clearTimeout(budget);
}
