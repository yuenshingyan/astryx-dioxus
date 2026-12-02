import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL('./fixtures/chat-composer-token-element-closure/reference.html', import.meta.url), 'utf8');
const width = 240;
const height = 72;

function mountStage(reference, width, height) {
  const source = document.getElementById('chat-composer-standalone-tokens');
  const [badge, custom] = source.querySelectorAll(':scope > [data-astryx-token]');
  const stage = document.createElement('div');
  stage.id = 'chat-token-raster-stage';
  stage.style.cssText = `position:fixed;top:0;left:0;z-index:2147483647;width:${width}px;height:${height}px;
    direction:ltr;font:16px/28px Arial,sans-serif;text-align:left;pointer-events:none;`;

  const actual = document.createElement('div');
  for (const [lead, token] of [['Ask ', badge], ['Open ', custom]]) {
    const row = document.createElement('div');
    row.append(lead, token.cloneNode(true), ' now.');
    actual.append(row);
  }
  const expected = document.createElement('div');
  expected.attachShadow({mode: 'open'}).innerHTML = reference;
  for (const frame of [actual, expected]) {
    frame.style.cssText = 'position:absolute;inset:8px;';
    stage.append(frame);
  }
  source.parentElement.append(stage);
  window.scrollTo({top: 0, left: 0, behavior: 'instant'});
}

async function decodeScreenshot(data) {
  const image = new Image();
  image.src = `data:image/png;base64,${data}`;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = image.naturalWidth;
  canvas.height = image.naturalHeight;
  const context = canvas.getContext('2d');
  context.drawImage(image, 0, 0);
  return {width: canvas.width, height: canvas.height,
    pixels: Array.from(context.getImageData(0, 0, canvas.width, canvas.height).data)};
}

function assertReferencePaint(pixels, background, scheme) {
  assert.deepEqual(pixels.slice(0, 4), [...background, 255], `${scheme}: stage backdrop`);
  let blue = 0;
  let customRowInk = 0;
  for (let y = 8; y < 64; y++) {
    for (let x = 8; x < width - 8; x++) {
      const offset = (y * width + x) * 4;
      const [r, g, b] = pixels.slice(offset, offset + 3);
      if (y < 36 && b > r + 10 && g > r + 5) blue++;
      if (y >= 36 && r !== background[0]) customRowInk++;
    }
  }
  assert.ok(blue > 50, `${scheme}: reference renders the blue badge`);
  assert.ok(customRowInk > 50, `${scheme}: reference renders the custom row`);
}

function assertSamePixels(actual, expected, scheme) {
  const mismatch = actual.findIndex((channel, index) => channel !== expected[index]);
  if (mismatch < 0) return;
  const pixel = Math.floor(mismatch / 4);
  const x = pixel % width;
  const y = Math.floor(pixel / width);
  const row = y < 36 ? 'BadgeToken' : 'CustomToken';
  const rgba = pixels => pixels.slice(pixel * 4, pixel * 4 + 4).join(',');
  assert.fail(`${scheme} ${row} at (${x}, ${y}): expected RGBA ${rgba(expected)}, got ${rgba(actual)}`);
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8231'});
  await waitFor(`document.querySelectorAll('#chat-composer-standalone-tokens > [data-astryx-token]').length === 2`);
  await evaluate(`(${mountStage})(${JSON.stringify(reference)},${width},${height})`);

  async function capture() {
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true,
      clip: {x: 0, y: 0, width, height, scale: 1}});
    const decoded = await evaluate(`(${decodeScreenshot})(${JSON.stringify(data)})`);
    assert.deepEqual([decoded.width, decoded.height], [width, height]);
    return decoded.pixels;
  }

  for (const [scheme, background, foreground] of [
    ['light', [255, 255, 255], '#111'], ['dark', [32, 32, 32], '#fff'],
  ]) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'forced-colors', value: 'none'},
    ]});
    await evaluate(`(() => {
      const stage = document.getElementById('chat-token-raster-stage');
      stage.style.colorScheme = '${scheme}';
      stage.style.backgroundColor = 'rgb(${background.join(',')})';
      stage.style.color = '${foreground}';
      stage.firstElementChild.style.visibility = 'hidden';
      stage.lastElementChild.style.visibility = 'visible';
    })()`);
    const expected = await capture();
    assertReferencePaint(expected, background, scheme);
    await evaluate(`(() => {
      const stage = document.getElementById('chat-token-raster-stage');
      stage.firstElementChild.style.visibility = 'visible';
      stage.lastElementChild.style.visibility = 'hidden';
    })()`);
    assertSamePixels(await capture(), expected, scheme);
  }
  assert.deepEqual(exceptions, []);
  console.log('ChatComposerTokenElement: BadgeToken and CustomToken standalone rasters match the pinned light/dark reference');
});
