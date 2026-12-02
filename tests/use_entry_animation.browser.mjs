import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const [bridge, tokens] = await Promise.all([
  '../src/hooks/use_entry_animation/entry_animation.js',
  '../assets/styles/theme/tokens.css',
].map(path => readFile(new URL(path, import.meta.url), 'utf8')));
const moduleUrl = `data:text/javascript;base64,${Buffer.from(bridge).toString('base64')}`;

await withTarget(async ({send, evaluate, exceptions}) => {
  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'no-preference'}],
  });
  const {frameTree} = await send('Page.getFrameTree');
  await send('Page.setDocumentContent', {
    frameId: frameTree.frame.id,
    html: `<html><head><style>${tokens}
      html { font-size: 16px } .existing { padding: 12px; opacity: 0.8; transform: translateX(5px) }
    </style></head><body><div id="initial" class="existing">Initial content</div></body></html>`,
  });
  await evaluate(`(async () => {
    const {EntryPaintGate, playEntryAnimation} = await import(${JSON.stringify(moduleUrl)});
    window.EntryPaintGate = EntryPaintGate;
    window.playEntryAnimation = playEntryAnimation;
    window.gate = new EntryPaintGate();
    window.insert = () => {
      const node = document.createElement('div');
      node.className = 'existing';
      node.style.color = 'red';
      return document.body.appendChild(node);
    };
  })()`);
  assert.equal(await evaluate('gate.isReady()'), false, 'a painted document does not arm a new root');
  assert.equal(await evaluate('document.querySelector("#initial").getAnimations().length'), 0);
  assert.equal(await evaluate(`(async () => {
    gate.arm();
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    return gate.isReady();
  })()`), true, 'the committed root becomes eligible for later mounts');
  assert.equal(await evaluate('document.querySelector("#initial").getAnimations().length'), 0);

  assert.deepEqual(await evaluate(`(async () => {
    // Force the no-Paint-Timing path, but let the browser schedule real frames.
    const getEntries = performance.getEntriesByName;
    performance.getEntriesByName = () => [];
    try {
      const armed = new EntryPaintGate();
      const disposed = new EntryPaintGate();
      armed.arm();
      disposed.arm();
      await new Promise(resolve => requestAnimationFrame(resolve));
      const firstFrame = armed.isReady();
      disposed.cancel();
      await new Promise(resolve => requestAnimationFrame(resolve));
      return [firstFrame, armed.isReady(), disposed.isReady()];
    } finally {
      performance.getEntriesByName = getEntries;
    }
  })()`), [false, true, false], 'waits across a paint opportunity and cancels pending frames on teardown');

  for (const [preset, expected] of [
    ['slideDown', [0, -8, 1]],
    ['slideUp', [0, 8, 1]],
    ['fadeIn', [5, 0, 1]],
    ['scaleIn', [0, 0, 0.95]],
  ]) {
    const result = await evaluate(`(() => {
      const node = insert();
      const attrs = [node.className, node.getAttribute('style')];
      playEntryAnimation(node, ${JSON.stringify(preset)});
      const [animation] = node.getAnimations();
      const {duration, easing, fill} = animation.effect.getTiming();
      animation.currentTime = 0;
      const style = getComputedStyle(node);
      const matrix = new DOMMatrixReadOnly(style.transform);
      const opacity = style.opacity;
      animation.finish();
      return {duration, easing, fill, opacity,
        transform: [matrix.e, matrix.f, matrix.a],
        unchangedAttributes: attrs[0] === node.className && attrs[1] === node.getAttribute('style'),
        restingStyle: [style.paddingTop, style.color, style.opacity, new DOMMatrixReadOnly(style.transform).e]};
    })()`);
    assert.equal(result.duration, 230, preset);
    assert.equal(result.easing, 'cubic-bezier(0.24, 1, 0.4, 1)', preset);
    assert.equal(result.fill, 'backwards', preset);
    assert.equal(result.opacity, '0', preset);
    result.transform.forEach((value, index) => assert.ok(Math.abs(value - expected[index]) < 0.001, preset));
    assert.equal(result.unchangedAttributes, true, preset);
    assert.deepEqual(result.restingStyle, ['12px', 'rgb(255, 0, 0)', '0.8', 5], preset);
  }

  assert.deepEqual(await evaluate(`(() => {
    const scope = document.body.appendChild(document.createElement('section'));
    scope.style.cssText = '--duration-fast-max: 0.32s; --ease-standard: linear; --spacing-2: 3px';
    const node = scope.appendChild(document.createElement('div'));
    playEntryAnimation(node, 'slideDown');
    const [animation] = node.getAnimations();
    animation.currentTime = 0;
    const {duration, easing} = animation.effect.getTiming();
    return [duration, easing, new DOMMatrixReadOnly(getComputedStyle(node).transform).f];
  })()`), [320, 'linear', -3], 'the inserted node inherits the active theme timing and spacing');

  assert.equal(await evaluate(`(() => {
    const node = insert();
    node.setAttribute('data-node-hydration', '0');
    playEntryAnimation(node, 'slideDown');
    return node.getAnimations().length;
  })()`), 0, 'SSR-marked nodes never animate, even after the root arms');

  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'reduce'}],
  });
  assert.equal(await evaluate(`(() => {
    const node = insert();
    playEntryAnimation(node, 'slideDown');
    return node.getAnimations().length;
  })()`), 0, 'reduced motion omits entry effects');
  assert.deepEqual(exceptions, []);
});

// The standalone suite above needs only CDP. Run the same recipe assertions in
// CSR and in a separately supplied fixture that allows delaying real hydration.
for (const [mode, url] of [
  ['csr', process.env.ENTRY_ANIMATION_SHOWCASE_URL],
  ['hydration', process.env.ENTRY_ANIMATION_HYDRATION_URL],
]) {
  if (!url) continue;
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    const root = 'document.querySelector("#use-entry-animation-examples")';
    await send('Emulation.setEmulatedMedia', {
      features: [{name: 'prefers-reduced-motion', value: 'no-preference'}],
    });
    await send('Page.addScriptToEvaluateOnNewDocument', {source: `
      window.entryAnimations = [];
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (keyframes, options) {
        const animation = animate.call(this, keyframes, options);
        if (this.classList.contains('entry-example-content')) {
          entryAnimations.push({
            text: this.textContent,
            transform: keyframes.transform?.[0] ?? null,
            opacity: keyframes.opacity,
            padding: this.style.paddingBlock,
          });
        }
        return animation;
      };
    `});
    await send('Page.navigate', {url});
    const initial = `${root}?.querySelector('.entry-example-content')`;
    const form = `${root}.querySelector('form')`;
    const submit = `${form}.dispatchEvent(new SubmitEvent('submit', {bubbles: true, cancelable: true}))`;
    const error = 'document.querySelector("#entry-email-error .entry-example-content")';
    const afterPaint = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    await waitFor(`Boolean(${initial}) && performance.getEntriesByName('first-paint', 'paint').length > 0`);
    await evaluate(`window.initialEntryContent = ${initial}`);
    if (mode === 'hydration') {
      await waitFor('typeof window.startEntryAnimationHydration === "function"');
      assert.equal(await evaluate('initialEntryContent.hasAttribute("data-node-hydration")'), true);
      await evaluate(submit);
      await afterPaint();
      assert.equal(await evaluate(`Boolean(${error})`), false, 'the painted server form is not yet interactive');
      await evaluate('window.startEntryAnimationHydration()');
    }
    await afterPaint();
    assert.deepEqual(await evaluate('entryAnimations'), [], `${mode}: initial content does not enter`);

    // Probe for the Dioxus handler without navigating even if it is not yet installed.
    await waitFor(`(() => {
      if (!${root}) return false;
      if (!${error}) ${submit};
      return ${error} !== null;
    })()`);
    const countEntries = text => `entryAnimations.filter(entry => entry.text === ${JSON.stringify(text)}).length`;
    await waitFor(`${countEntries('Enter a valid email address.')} === 1`);
    await evaluate(submit);
    await evaluate(`${root}.querySelector('button[aria-controls="entry-details"]').click()`);
    await waitFor(`${countEntries('Last checked just now.')} === 1 &&
      ${countEntries('Your changes are synced to this device.')} === 1`);

    const toastButton = `${root}.querySelector('button[type="button"]:not([aria-controls])')`;
    await evaluate(`${toastButton}.click()`);
    await waitFor(`${countEntries('Your changes were saved.')} === 1`);
    await evaluate(`${toastButton}.click()`);
    await waitFor(`${root}.querySelector('[role="status"] .entry-example-content') === null`);
    await evaluate(`${toastButton}.click()`);
    await waitFor(`${countEntries('Your changes were saved.')} === 2`);
    assert.equal(await evaluate(`initialEntryContent === ${initial}`), true,
      `${mode}: the original node survives all the updates without remounting`);
    const records = await evaluate('entryAnimations');
    for (const [message, transform, count] of [
      ['Enter a valid email address.', 'translateY(calc(-1 * var(--spacing-2)))', 1],
      ['Your changes were saved.', 'translateY(var(--spacing-2))', 2],
      ['Your changes are synced to this device.', 'scale(0.95)', 1],
      ['Last checked just now.', null, 1],
    ]) {
      assert.deepEqual(records.filter(entry => entry.text === message),
        Array.from({length: count}, () => ({text: message, transform, opacity: [0, 1], padding: 'var(--spacing-2)'})),
        `${mode}: ${message}`);
    }
    assert.equal(records.length, 5, `${mode}: no initial or repeat entry on rerender`);
    assert.deepEqual(exceptions, []);
  });
}
