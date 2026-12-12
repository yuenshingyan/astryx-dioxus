import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/side-nav-heading-closure/showcase-reference.html', import.meta.url,
), 'utf8');
const clip = {x: 0, y: 0, width: 560, height: 96, scale: 1};
const schemes = [
  {scheme: 'light', background: '#ffffff', foreground: '#000000'},
  {scheme: 'dark', background: '#262626', foreground: '#ffffff'},
];

function present({scheme, background, foreground}, referenceHtml, {width, height}) {
  // Use the same origin, surface, and bundled Figtree face for both captures.
  // Only the port subtree gets its component styles and Theme foreground token.
  const host = document.createElement('div');
  host.id = 'side-nav-heading-capture';
  host.style.cssText = `position:fixed;top:0;left:0;display:block;z-index:2147483647;` +
    `width:${width}px;height:${height}px;overflow:hidden;direction:ltr;color-scheme:${scheme};` +
    `background-color:${background};font:400 16px/1.5 Figtree;-webkit-font-smoothing:antialiased;`;
  if (referenceHtml !== null) {
    host.style.color = foreground;
    host.innerHTML = referenceHtml;
    const artwork = host.querySelector('template').content;
    for (const logo of host.querySelectorAll('.reference-heading-logo')) {
      logo.append(artwork.cloneNode(true));
    }
  } else {
    host.className = 'astryx-theme';
    host.dataset.astryxTheme = 'neutral';
    const stack = document.getElementById('side-nav-heading-showcase').cloneNode(true);
    stack.removeAttribute('id');
    host.append(stack);
  }
  document.getElementById(host.id)?.remove();
  document.body.append(host);
}

async function compareCaptures(referencePng, portPng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture dimensions: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(referencePng), decode(portPng)]);
  const pixel = (data, x, y) => Array.from(data.subarray((y * width + x) * 4, (y * width + x) * 4 + 4));
  const background = pixel(expected, width - 1, height - 1);
  // A blank or clipped stage must not count as a match.
  for (const [name, x, y, w, h] of [
    ['first logo', 16, 14, 20, 20], ['first title', 44, 12, 150, 24],
    ['second logo', 300, 30, 20, 20], ['superheading', 328, 8, 150, 20],
    ['second title', 328, 28, 150, 24], ['subheading', 328, 52, 150, 20],
  ]) {
    let painted = false;
    for (let dy = 0; dy < h && !painted; dy++) {
      for (let dx = 0; dx < w && !painted; dx++) {
        painted = pixel(expected, x + dx, y + dy).some((value, channel) => value !== background[channel]);
      }
    }
    if (!painted) return {missingReferencePaint: name};
  }
  const index = expected.findIndex((value, i) => value !== actual[i]);
  if (index === -1) return null;
  const x = Math.floor(index / 4) % width;
  const y = Math.floor(index / 4 / width);
  return {x, y, expected: pixel(expected, x, y), actual: pixel(actual, x, y)};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8148'});
  await waitFor(`document.querySelectorAll('#side-nav-heading-showcase nav').length === 2 &&
    getComputedStyle(document.getElementById('side-nav-heading-showcase')).display === 'flex'`);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.deepEqual(await evaluate(`Promise.all([400, 600].map(async weight => {
    const faces = await document.fonts.load(weight + ' 17px Figtree', 'Analytics Acme Corp Production');
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  }))`), [true, true], 'bundled Figtree must load at both weights');

  for (const theme of schemes) {
    const capture = async html => {
      await evaluate(`(${present})(${JSON.stringify(theme)},${JSON.stringify(html)},${JSON.stringify(clip)})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return data;
    };
    const expected = await capture(reference);
    const actual = await capture(null);
    const mismatch = await evaluate(`(${compareCaptures})(${JSON.stringify(expected)},${JSON.stringify(actual)},${JSON.stringify(clip)})`);
    assert.equal(mismatch, null, `${theme.scheme} pinned-source showcase raster: ${JSON.stringify(mismatch)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('SideNavHeading showcase: both expanded Neutral light and dark header captures match the pinned-source replay');
});
