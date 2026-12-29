import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Pinned BottomSheetPanel.dragExitFade / springs.sheetDismissSwipe, not a
// comparison against the port's own timing output. Units are px and seconds.
function releaseCurve(distance, velocity, tempo) {
  const omega = 2 * Math.PI / (0.3441442326 * tempo);
  const decay = 0.8 * omega;
  const rate = omega * Math.sqrt(1 - 0.8 ** 2);
  const a = -distance;
  const b = (velocity + decay * a) / rate;
  return {
    duration: Math.log((Math.abs(a) + Math.abs(b)) / 0.05) / decay * 1000,
    value: ms => distance + Math.exp(-decay * ms / 1000)
      * (a * Math.cos(rate * ms / 1000) + b * Math.sin(rate * ms / 1000)),
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  await send('Emulation.setDeviceMetricsOverride', {width: 720, height: 800, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8253'});
  await send('Page.bringToFront');
  const trigger = "document.getElementById('bottom-sheet-trigger')";
  const sheet = "document.querySelector('#bottom-sheet-examples dialog[aria-label=Filters]')";
  await waitFor(`${trigger} && ${sheet} && document.hasFocus()`);
  const open = async () => {
    await evaluate(`${trigger}.focus(); ${trigger}.click()`);
    await waitFor(`${sheet}.matches(':modal') && ${sheet}.firstElementChild.getAnimations().length === 0`);
  };
  const closed = async () => {
    await waitFor(`!${sheet}.open && document.activeElement === ${trigger}`);
    assert.equal(await evaluate("document.documentElement.hasAttribute('data-astryx-sheet-lock')"), false);
  };
  await evaluate(`window.__sheetRelease = async (options = {}) => {
    const dialog = ${sheet};
    const panel = dialog.firstElementChild;
    const body = panel.querySelector('[role=region]');
    dialog.style.setProperty('--_astryx-motion-tempo', String(options.tempo ?? 1));
    // Exercise doneAt < distance: a surface extending below the viewport
    // leaves view before its remaining spring move is over.
    panel.style.marginBlockEnd = options.reserve ? '-' + options.reserve + 'px' : '';
    const y = body.getBoundingClientRect().top + 30;
    const at = performance.now();
    const emit = (kind, delta, time) => {
      const touch = new Touch({identifier: 42, target: body, clientX: 300, clientY: y + delta});
      const event = new TouchEvent(kind, {
        bubbles: true, cancelable: true,
        touches: kind === 'touchend' ? [] : [touch], changedTouches: [touch],
      });
      Object.defineProperty(event, 'timeStamp', {value: at + time});
      body.dispatchEvent(event);
    };
    let refusals;
    if (options.refuse) {
      // The controlled DOM boundary refuses this one request before the
      // host's next frame. No replacement runtime or fake motion is used.
      refusals = new MutationObserver(() => {
        if (dialog.dataset.open === 'false') {
          dialog.dataset.open = 'true';
          refusals.disconnect();
        }
      });
      refusals.observe(dialog, {attributes: true, attributeFilter: ['data-open']});
    }
    emit('touchstart', 0, 0);
    emit('touchmove', 100, 10);
    const delta = options.delta ?? 160;
    emit('touchmove', delta, 30);
    const top = panel.getBoundingClientRect().top;
    const distance = panel.offsetHeight - delta;
    const shown = Math.max(0, innerHeight - top);
    const opacity = Number(getComputedStyle(dialog, '::backdrop').opacity);
    emit('touchend', delta, options.hold ? 150 : 40);
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
    if (options.refuse || options.reduced || options.zero) {
      await frame();
      await frame();
      refusals?.disconnect();
      await Promise.all(panel.getAnimations().map(animation => animation.finished));
      return {
        open: dialog.open, requested: dialog.dataset.open,
        exiting: dialog.hasAttribute('data-sheet-exiting'),
        timing: dialog.style.getPropertyValue('--_sheet-scrim-duration'),
        opacity: Number(getComputedStyle(dialog, '::backdrop').opacity),
        translation: panel.style.translate,
      };
    }
    let move;
    let fade;
    for (let frames = 0; frames < 15; frames++) {
      await frame();
      move = panel.getAnimations().find(animation => animation.effect.getKeyframes().some(key => key.translate != null));
      fade = document.getAnimations().find(animation => animation.effect?.target === dialog
        && animation.transitionProperty === 'opacity'
        && animation.effect.getKeyframes().at(-1).opacity === '0');
      if (move?.startTime != null && fade?.startTime != null && Math.abs(move.startTime - fade.startTime) < 0.001) break;
    }
    if (!move || !fade) throw new Error('Release did not create both the canonical panel move and CSS scrim fade');
    const state = {
      open: dialog.open, requested: dialog.dataset.open,
      exiting: dialog.hasAttribute('data-sheet-exiting'), inert: panel.inert,
      hidden: dialog.getAttribute('aria-hidden'),
      locked: document.documentElement.hasAttribute('data-astryx-sheet-lock'),
      focusedOpener: document.activeElement === ${trigger},
    };
    const duration = Number.parseFloat(dialog.style.getPropertyValue('--_sheet-scrim-duration'));
    const easing = dialog.style.getPropertyValue('--_sheet-scrim-easing');
    const computed = getComputedStyle(dialog, '::backdrop');
    // CSSOM text rounds long durations; the native CSS transition retains the full clock.
    const cssDuration = fade.effect.getTiming().duration;
    const cssEasing = computed.transitionTimingFunction;
    const starts = [move.startTime, fade.startTime];
    const moveFrames = move.effect.getKeyframes();
    const effectDuration = move.effect.getTiming().duration;
    // The canonical compositor adds a 60s endpoint hold after the sampled move.
    // Compare the scrim with the actual move endpoint, not that held effect span.
    const moveDuration = effectDuration * moveFrames.at(-2).computedOffset;
    const heldDuration = effectDuration - moveDuration;
    const holdsEndpoint = moveFrames.at(-2).translate === moveFrames.at(-1).translate;
    move.pause();
    fade.pause();
    const samples = [0, 25, 80, 180, 350].map(ms => {
      move.currentTime = ms;
      fade.currentTime = ms;
      return {ms, travel: panel.getBoundingClientRect().top - top,
        opacity: Number(getComputedStyle(dialog, '::backdrop').opacity)};
    });
    move.play();
    fade.play();
    move.startTime = starts[0];
    fade.startTime = starts[1];
    if (options.pin) dialog.style.setProperty('--_sheet-scrim-duration', '0s');
    if (options.reopen) dialog.dataset.open = 'true';
    if (options.remove) dialog.remove();
    window.__sheetReleaseAnimations = [move, fade];
    window.__sheetReleaseDialog = dialog;
    return {distance, shown, opacity, duration, easing, cssDuration, cssEasing, moveDuration, heldDuration, holdsEndpoint, starts, samples, state};
  }`);

  for (const options of [{tempo: 1}, {tempo: 1.75, reserve: 48}, {tempo: 1, delta: 300, hold: true}]) {
    await open();
    const result = await evaluate(`window.__sheetRelease(${JSON.stringify(options)})`);
    const velocity = options.hold ? 0 : 3000;
    const curve = releaseCurve(result.distance, velocity, options.tempo);
    assert.deepEqual(result.state, {
      open: true, requested: 'false', exiting: true, inert: true,
      hidden: 'true', locked: true, focusedOpener: false,
    }, 'the caller accepted close, but presentation/input hold survives until spring completion');
    assert.ok(Math.abs(result.duration - curve.duration) < 0.000001, 'release-specific settle duration at the panel theme tempo');
    assert.ok(Math.abs(result.moveDuration - result.duration) < 2, `panel and scrim use the same move duration: ${JSON.stringify({moveDuration: result.moveDuration, duration: result.duration})}`);
    assert.ok(Math.abs(result.heldDuration - 60000) < 0.001, 'the compositor holds the endpoint after the move');
    assert.equal(result.holdsEndpoint, true, 'the hold does not add panel travel');
    assert.ok(Math.abs(result.cssDuration - result.duration) < 0.001, `backdrop CSS consumes the release duration: ${JSON.stringify({duration: result.duration, cssDuration: result.cssDuration})}`);
    assert.ok(result.easing.startsWith('linear('));
    assert.ok(result.cssEasing.startsWith('linear('), 'backdrop CSS consumes spring progress, not ease-out');
    assert.ok(Math.abs(result.starts[0] - result.starts[1]) < 0.001, 'scrim adopts the compositor start clock');
    let reachedAt = Infinity;
    for (let ms = 0; ms <= curve.duration; ms++) {
      if (curve.value(ms) >= Math.min(result.distance, result.shown)) {
        reachedAt = ms;
        break;
      }
    }
    for (const sample of result.samples) {
      assert.ok(Math.abs(sample.travel - curve.value(sample.ms)) < 0.5, `panel follows release spring at ${sample.ms}ms`);
      const progress = sample.ms >= reachedAt ? 1 : curve.value(sample.ms) / Math.min(result.distance, result.shown);
      assert.ok(Math.abs(sample.opacity - result.opacity * (1 - progress)) < 0.005, `scrim follows shown-distance progress at ${sample.ms}ms`);
    }
    await closed();
    assert.deepEqual(await evaluate(`['--_sheet-scrim-duration', '--_sheet-scrim-easing'].map(name => ${sheet}.style.getPropertyValue(name))`), ['', '']);
    assert.equal(await evaluate(`${sheet}.firstElementChild.style.translate`), '');
    await evaluate(`${sheet}.firstElementChild.style.marginBlockEnd = ''`);
  }

  // A held release already beyond the viewport has no remaining move. Its
  // synchronous completion still releases presentation and all timing work.
  await open();
  const zero = await evaluate('window.__sheetRelease({zero: true, delta: 700, hold: true})');
  assert.equal(zero.open, false);
  assert.equal(zero.timing, '');
  assert.equal(zero.translation, '');
  await closed();

  // Refusal spends the release; a later ordinary close must not reuse it.
  await open();
  const refused = await evaluate('window.__sheetRelease({refuse: true})');
  assert.deepEqual(refused, {open: true, requested: 'true', exiting: false, timing: '', opacity: 1, translation: ''});
  await evaluate(`${sheet}.dataset.open = 'false'`);
  await closed();

  // A reopen cancels the old engine, CSS timing and pending clock adoption.
  await open();
  await evaluate('window.__sheetRelease({reopen: true})');
  await waitFor(`${sheet}.open && !${sheet}.hasAttribute('data-sheet-exiting') && ${sheet}.firstElementChild.getAnimations().length === 0`);
  assert.deepEqual(await evaluate("window.__sheetReleaseAnimations.map(animation => animation.playState)"), ['idle', 'idle']);
  assert.equal(await evaluate(`${sheet}.style.getPropertyValue('--_sheet-scrim-duration')`), '');
  assert.equal(await evaluate(`${sheet}.style.getPropertyValue('--_sheet-scrim-easing')`), '');
  await evaluate(`${sheet}.dataset.open = 'false'`);
  await closed();

  // Cleanup must not erase a newer stack handoff's zero-duration pin.
  await open();
  await evaluate('window.__sheetRelease({pin: true})');
  await closed();
  assert.equal(await evaluate(`${sheet}.style.getPropertyValue('--_sheet-scrim-duration')`), '0s');
  await evaluate(`${sheet}.style.removeProperty('--_sheet-scrim-duration'); ${sheet}.style.removeProperty('--_sheet-scrim-easing')`);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await open();
  const reduced = await evaluate('window.__sheetRelease({reduced: true})');
  assert.equal(reduced.open, false);
  assert.equal(reduced.timing, '');
  assert.equal(reduced.translation, '');
  await closed();
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});

  await open();
  await evaluate('window.__sheetRelease({remove: true})');
  await waitFor("!window.__sheetReleaseDialog.open && !document.documentElement.hasAttribute('data-astryx-sheet-lock')");
  assert.deepEqual(await evaluate("window.__sheetReleaseAnimations.map(animation => animation.playState)"), ['idle', 'idle']);
  assert.deepEqual(await evaluate("['--_sheet-scrim-duration', '--_sheet-scrim-easing'].map(name => window.__sheetReleaseDialog.style.getPropertyValue(name))"), ['', '']);
  assert.deepEqual(exceptions, []);
  console.log('BottomSheet release trajectory, scrim clock, refusal, reopen, reduced motion and disconnected-host cleanup passed');
});
