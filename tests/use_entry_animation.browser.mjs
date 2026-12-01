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

// The standalone DOM suite above needs only CDP. Once the coordinator registers
// the example, also exercise the real Rust hook in the CSR or hydrated app.
if (process.env.ENTRY_ANIMATION_SHOWCASE_URL) {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    const root = 'document.querySelector("#use-entry-animation-examples")';
    await send('Emulation.setEmulatedMedia', {
      features: [{name: 'prefers-reduced-motion', value: 'no-preference'}],
    });
    await send('Page.addScriptToEvaluateOnNewDocument', {source: `
      window.entryAnimationStarts = [];
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (...args) {
        if (this.classList.contains('entry-example-content')) entryAnimationStarts.push(this.textContent);
        return animate.apply(this, args);
      };
    `});
    await send('Page.navigate', {url: process.env.ENTRY_ANIMATION_SHOWCASE_URL});
    await waitFor(`${root} !== null && typeof window.entryAnimationStarts !== 'undefined'`);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.deepEqual(await evaluate('entryAnimationStarts'), [], 'initial or hydrated content does not enter');

    const form = `${root}.querySelector('form')`;
    const submit = `${form}.dispatchEvent(new SubmitEvent('submit', {bubbles: true, cancelable: true}))`;
    // A synthetic submit probes for the Dioxus handler without navigating if the
    // server-rendered form has not been hydrated yet.
    await waitFor(`(() => {
      if (!${root}) return false;
      if (!document.querySelector('#entry-email-error .entry-example-content')) ${submit};
      return document.querySelector('#entry-email-error .entry-example-content') !== null;
    })()`);
    await waitFor('entryAnimationStarts.includes("Enter a valid email address.")');
    await evaluate(submit);
    await evaluate(`${root}.querySelector('button[aria-controls="entry-details"]').click()`);
    await waitFor('entryAnimationStarts.includes("Last checked just now.")');

    const toastButton = `${root}.querySelector('button[type="button"]:not([aria-controls])')`;
    await evaluate(`${toastButton}.click()`);
    await waitFor(`entryAnimationStarts.filter(text => text === 'Your changes were saved.').length === 1`);
    await evaluate(`${toastButton}.click()`);
    await waitFor(`${root}.querySelector('[role="status"] .entry-example-content') === null`);
    await evaluate(`${toastButton}.click()`);
    await waitFor(`entryAnimationStarts.filter(text => text === 'Your changes were saved.').length === 2`);
    const starts = await evaluate('entryAnimationStarts');
    assert.equal(starts.filter(text => text === 'Enter a valid email address.').length, 1);
    assert.ok(starts.includes('Your changes are synced to this device.'));
    assert.ok(!starts.some(text => text.startsWith('This content is already present')));
    assert.deepEqual(exceptions, []);
  });
}
