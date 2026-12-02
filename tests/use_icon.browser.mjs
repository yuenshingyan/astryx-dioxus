import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Offline replay of solidSvgProps and defaultIcons.success from
// meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Icon/defaultIcons.tsx.
// Expand the JSX spread and convert fillRule/clipRule to SVG attributes.
const pinnedSuccess = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor" width="1em" height="1em" aria-hidden="true">
  <path fill-rule="evenodd" clip-rule="evenodd" d="M12 3a9 9 0 100 18 9 9 0 000-18zm4.06 6.56a.75.75 0 00-1.12-1l-3.94 4.4-1.94-1.94a.75.75 0 00-1.06 1.06l2.5 2.5a.75.75 0 001.09-.03l4.47-5z" />
</svg>`;

async function comparePixels(expected, actual) {
  async function decode(data) {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const {width, height} = image;
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    image.close();
    return context.getImageData(0, 0, width, height).data;
  }
  const reference = await decode(expected);
  const port = await decode(actual);
  return {
    painted: reference.some((value, index) => value !== reference[index % 4]),
    matches: reference.length === port.length && reference.every((value, index) => value === port[index]),
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8150'});
  await waitFor(`document.querySelector('#use-icon-inherited-glyph > svg') !== null`);

  const result = await evaluate(`(() => {
    document.documentElement.style.fontSize = '16px';
    const sample = document.querySelector('#use-icon-raw-glyph');
    sample.style.setProperty('--color-icon-success', 'rgb(16, 112, 64)');
    const context = sample.querySelector('#use-icon-inherited-glyph');
    const raw = context.querySelector(':scope > svg');
    const labeled = sample.querySelector('[role="img"]');
    const dimensions = element => {
      const {width, height} = element.getBoundingClientRect();
      return [width, height];
    };
    const inherited = [[18, 'rgb(12, 34, 56)'], [30, 'rgb(90, 20, 12)']].map(([size, color]) => {
      context.style.fontSize = size + 'px';
      context.style.color = color;
      return [...dimensions(raw), getComputedStyle(raw.querySelector('path')).fill];
    });
    return {
      inherited,
      rawHidden: raw.getAttribute('aria-hidden'),
      labeledSize: dimensions(labeled.querySelector('svg')),
      labeledPaint: getComputedStyle(labeled.querySelector('path')).fill,
      label: labeled.getAttribute('aria-label'),
      labelHidden: labeled.getAttribute('aria-hidden'),
    };
  })()`);
  assert.deepEqual(result, {
    inherited: [[18, 18, 'rgb(12, 34, 56)'], [30, 30, 'rgb(90, 20, 12)']],
    rawHidden: 'true',
    labeledSize: [24, 24],
    labeledPaint: 'rgb(16, 112, 64)',
    label: 'Deployment succeeded',
    labelHidden: null,
  });

  const rawSelector = '#use-icon-inherited-glyph > svg';
  const labeledSelector = '#use-icon-raw-glyph [role="img"]';
  const {root} = await send('DOM.getDocument');
  async function accessibilityNode(selector) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    assert.ok(nodeId, selector);
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return node;
  }
  assert.equal((await accessibilityNode(rawSelector)).ignored, true);
  const labeled = await accessibilityNode(labeledSelector);
  assert.equal(labeled.ignored, false);
  assert.equal(labeled.role.value, 'image');
  assert.equal(labeled.name.value, 'Deployment succeeded');

  await evaluate(`(() => {
    document.documentElement.style.scrollBehavior = 'auto';
    window.scrollTo(0, 0);
  })()`);
  const clip = {x: 16, y: 16, width: 40, height: 40, scale: 1};
  async function capture({size, color, selector}, reference) {
    await evaluate(`(() => {
      const frame = document.createElement('div');
      frame.id = 'use-icon-raster-frame';
      Object.assign(frame.style, {
        position: 'fixed', top: '16px', left: '16px', zIndex: '2147483647',
        width: '40px', height: '40px', display: 'grid', placeItems: 'center',
        backgroundColor: 'white',
        fontSize: '${reference || selector === rawSelector ? size : 16}px',
        color: ${JSON.stringify(reference || selector === rawSelector ? color : 'black')},
      });
      frame.style.setProperty('--color-icon-success', ${JSON.stringify(color)});
      if (${reference}) {
        // Keep the independently sourced SVG free of port stylesheets.
        frame.attachShadow({mode: 'open'}).innerHTML = ${JSON.stringify(pinnedSuccess)};
      } else {
        frame.append(document.querySelector(${JSON.stringify(selector)}).cloneNode(true));
      }
      document.body.append(frame);
    })()`);
    try {
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      return (await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip})).data;
    } finally {
      await evaluate(`document.querySelector('#use-icon-raster-frame').remove()`);
    }
  }
  for (const sample of [
    {size: 18, color: 'rgb(12, 34, 56)', selector: rawSelector},
    {size: 30, color: 'rgb(90, 20, 12)', selector: rawSelector},
    {size: 24, color: 'rgb(16, 112, 64)', selector: labeledSelector},
  ]) {
    const expected = await capture(sample, true);
    const actual = await capture(sample, false);
    const result = await evaluate(`(${comparePixels})(${JSON.stringify(expected)}, ${JSON.stringify(actual)})`);
    const caseName = `${sample.selector} at ${sample.size}px`;
    assert.ok(result.painted, `${caseName}: pinned reference is blank`);
    assert.ok(result.matches, `${caseName}: success glyph differs from the pinned reference`);
  }
  assert.deepEqual(exceptions, []);
  console.log('useIcon: inherited and explicit success glyph pixels match the pin; only Icon has an accessible name');
});
