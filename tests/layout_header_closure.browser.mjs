import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL('./fixtures/layout-header-closure/showcase-reference.html', import.meta.url), 'utf8');

function mountFrame(clip, scheme, direction, referenceHtml) {
  document.getElementById('layout-header-capture')?.remove();
  const section = document.getElementById('layout-header-examples');
  const stage = document.createElement('div');
  stage.id = 'layout-header-capture';
  stage.dir = direction;
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;
    width:${clip.width}px;height:${clip.height}px;overflow:hidden;writing-mode:horizontal-tb;
    color-scheme:${scheme};font:400 14px/20px Figtree,sans-serif;`;
  if (referenceHtml !== null) {
    stage.attachShadow({mode: 'open'}).innerHTML = referenceHtml;
  } else {
    stage.style.backgroundColor = 'var(--color-background-surface)';
    // Retain the whole mounted recipe, including its real Center and fill Layout.
    stage.append(section.querySelector('#layout-header-showcase').closest('.astryx-center').cloneNode(true));
  }
  section.append(stage);
}

async function compareRasters(referencePng, portPng, {width, height}) {
  const decode = async png => {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Expected ${width}×${height} PNG, got ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  };
  const [reference, actual] = await Promise.all([decode(referencePng), decode(portPng)]);
  const differs = (left, i, right, j) => [0, 1, 2, 3].some(channel => left[i + channel] !== right[j + channel]);
  let paintedPixels = 0;
  let differentPixels = 0;
  let firstDifference = null;
  for (let i = 0; i < reference.length; i += 4) {
    if (differs(reference, i, reference, 0)) paintedPixels++;
    if (!differs(reference, i, actual, i)) continue;
    differentPixels++;
    firstDifference ??= {x: (i / 4) % width, y: Math.floor(i / 4 / width),
      expected: Array.from(reference.subarray(i, i + 4)), actual: Array.from(actual.subarray(i, i + 4))};
  }
  return {paintedPixels, differentPixels, firstDifference};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1024, height: 768, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8124'});
  await waitFor(`document.querySelector('#layout-header-showcase h4')?.textContent === 'Dashboard' &&
    getComputedStyle(document.querySelector('#layout-header-showcase')).flexShrink === '0'`);
  await send('Page.bringToFront');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1000, y: 700});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.deepEqual(await evaluate(`Promise.all([500, 700].map(async weight => {
    const faces = await document.fonts.load(weight + ' 14px Figtree', 'Dashboard Export New Item');
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  }))`), [true, true], 'bundled Figtree must load for both captures');

  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    for (const direction of ['ltr', 'rtl']) {
      for (const width of [400, 320]) {
        const clip = {x: 32, y: 32, width, height: width * 9 / 16, scale: 1};
        const name = `${scheme} ${direction} ${clip.width}×${clip.height}`;
        async function capture(html) {
          const args = [clip, scheme, direction, html].map(value => JSON.stringify(value)).join(',');
          await evaluate(`(${mountFrame})(${args})`);
          await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
          const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
          return data;
        }
        const expected = await capture(reference);
        const actual = await capture(null);
        const args = [expected, actual, clip].map(value => JSON.stringify(value)).join(',');
        const diff = await evaluate(`(${compareRasters})(${args})`);
        assert.ok(diff.paintedPixels > 0, `${name}: reference must not be flat`);
        assert.equal(diff.differentPixels, 0, `${name}: first changed pixel ${JSON.stringify(diff.firstDifference)}`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('LayoutHeaderShowcase: decoded PNGs match the pinned-source replay in eight light/dark, LTR/RTL and width cases');
});
