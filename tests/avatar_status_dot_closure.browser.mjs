import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const tiers = [[10, 1, 1], [20, 2, 1.5], [32, 4, 2]];
const variants = ['success', 'neutral', 'error'];
const cell = 44;
const count = tiers.length * variants.length;
const width = cell * count;
const palettes = {
  light: {surface: '#ffffff', secondary: '#474747', success: '#198100', error: '#c9303a', onStatus: '#ffffff'},
  dark: {surface: '#262626', secondary: '#9e9e9e', success: '#64af4c', error: '#ff705d', onStatus: '#111111'},
};

// Isolated visual lowering of Avatar/AvatarStatusDot.tsx at 476a3153. See the port
// notes for source/token blobs. Don't read paint, sizes, or glyphs from the port.
function referenceDots(scheme) {
  const {surface, secondary, success, error, onStatus} = palettes[scheme];
  return tiers.flatMap(([size, border, stroke]) => {
    const field = size - 2 * border;
    const center = field / 2;
    const ring = `<circle cx="${center}" cy="${center}" r="${(field - stroke) / 2}" fill="none"/>`;
    const minus = `<line x1="${field * (1 - 0.75) / 2 + stroke / 2}" y1="${center}"
      x2="${field * (1 + 0.75) / 2 - stroke / 2}" y2="${center}" stroke-linecap="round"/>`;
    return [[success, onStatus, ''], [surface, secondary, ring], [error, onStatus, minus]]
      .map(([plate, ink, mark]) => `<div style="box-sizing:border-box;display:flex;align-items:center;
        justify-content:center;width:${size}px;height:${size}px;border:${border}px solid ${surface};
        border-radius:9999px;background-color:${plate};color:${ink}">${mark ? `<svg
        viewBox="0 0 ${field} ${field}" width="${field}" height="${field}" fill="none"
        stroke="currentColor" stroke-width="${stroke}">${mark}</svg>` : ''}</div>`);
  }).join('');
}

function mountStage(grid, width, height) {
  const section = document.getElementById('avatar-status-dot-examples');
  const dots = Array.from(section.querySelectorAll('#avatar-dot-shape-tiers .astryx-avatar-status-dot'));
  const stage = document.createElement('div');
  stage.id = 'avatar-dot-raster-stage';
  stage.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:${width}px;height:${height}px;
    background-color:#627285;direction:ltr;`;
  const actual = document.createElement('div');
  actual.style.cssText = grid;
  actual.append(...dots);
  const reference = document.createElement('div');
  reference.style.cssText = 'position:absolute;inset:0;';
  reference.attachShadow({mode: 'open'});
  stage.append(actual, reference);
  section.append(stage);
  window.scrollTo({top: 0, left: 0, behavior: 'instant'});
  return dots.map(dot => dot.dataset.variant);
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

function assertReferencePaint(pixels, scheme) {
  // Fail if the capture missed the frame or yielded only the stage backdrop.
  const {success, surface} = palettes[scheme];
  for (const [index, color] of [[0, success], [1, surface]]) {
    const offset = ((cell / 2) * width + (index + 0.5) * cell) * 4;
    const rgb = color.slice(1).match(/../g).map(channel => parseInt(channel, 16));
    assert.deepEqual(pixels.slice(offset, offset + 4), [...rgb, 255],
      `Neutral ${scheme}: reference center of ${variants[index]}`);
  }
}

function assertSamePixels(actual, reference, scheme) {
  const mismatch = actual.findIndex((channel, index) => channel !== reference[index]);
  if (mismatch < 0) return;
  const pixel = Math.floor(mismatch / 4);
  const x = pixel % width;
  const y = Math.floor(pixel / width);
  const index = Math.floor(x / cell);
  const expected = reference.slice(pixel * 4, pixel * 4 + 4);
  const received = actual.slice(pixel * 4, pixel * 4 + 4);
  assert.fail(`Neutral ${scheme}, ${tiers[Math.floor(index / 3)][0]}px ${variants[index % 3]} at ` +
    `(${x}, ${y}): expected RGBA ${expected}, got ${received}`);
}

function assertForcedColorShapes(pixels, scheme) {
  const sample = (x, y) => {
    const i = (y * width + x) * 4;
    return (pixels[i] + pixels[i + 1] + pixels[i + 2]) / 3;
  };
  for (const [index, [size, border]] of tiers.entries()) {
    const x = variants.map((_, i) => (index * variants.length + i) * cell + cell / 2);
    const [filled, ring, minus] = x;
    const y = cell / 2;
    const fill = sample(filled, y);
    const hole = sample(ring, y);
    const contrast = Math.abs(fill - hole);
    const label = `forced colors/${scheme}/${size}px`;
    assert.ok(contrast >= 128, `${label}: the fill and the hollow center contrast`);
    const ink = value => (value - hole) / (fill - hole);
    const top = y - size / 2 + border;
    const left = ring - size / 2 + border;
    assert.ok(ink(sample(ring, top)) >= 0.55, `${label}: top of the ring is inked`);
    assert.ok(ink(sample(left, y)) >= 0.55, `${label}: side of the ring is inked`);
    for (const dy of [-2, 1]) {
      assert.ok(ink(sample(filled, y + dy)) >= 0.9, `${label}: success has a solid interior`);
      assert.ok(ink(sample(minus, y + dy)) >= 0.9, `${label}: error has fill above and below its bar`);
    }
    for (const dx of [-2, -1, 0, 1]) {
      const barInk = Math.min(ink(sample(minus + dx, y - 1)), ink(sample(minus + dx, y)));
      assert.ok(barInk <= 0.65, `${label}: contrasting horizontal minus at offset ${dx}`);
      assert.ok(ink(sample(filled + dx, y - 1)) >= 0.9, `${label}: success has no minus`);
      assert.ok(ink(sample(ring + dx, y - 1)) <= 0.1, `${label}: ring has a hollow center`);
    }
  }
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8123'});
  await waitFor(`document.querySelectorAll('#avatar-dot-shape-tiers .astryx-avatar-status-dot').length === 9`);
  const grid = `display:grid;grid-template-columns:repeat(${count},${cell}px);grid-template-rows:${cell}px;
    place-items:center;position:absolute;inset:0;`;
  assert.deepEqual(await evaluate(`(${mountStage})(${JSON.stringify(grid)},${width},${cell})`),
    tiers.flatMap(() => variants), 'omitted variant paints the success branch in each tier');

  async function capture() {
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true,
      clip: {x: 0, y: 0, width, height: cell, scale: 1}});
    const decoded = await evaluate(`(${decodeScreenshot})(${JSON.stringify(data)})`);
    assert.deepEqual([decoded.width, decoded.height], [width, cell]);
    return decoded.pixels;
  }

  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'forced-colors', value: 'none'},
    ]});
    const reference = `<div style="${grid}">${referenceDots(scheme)}</div>`;
    await evaluate(`(() => {
      const stage = document.getElementById('avatar-dot-raster-stage');
      stage.style.colorScheme = '${scheme}';
      stage.firstElementChild.style.visibility = 'hidden';
      stage.lastElementChild.style.visibility = 'visible';
      stage.lastElementChild.shadowRoot.innerHTML = ${JSON.stringify(reference)};
    })()`);
    const expected = await capture();
    assertReferencePaint(expected, scheme);
    await evaluate(`(() => {
      const stage = document.getElementById('avatar-dot-raster-stage');
      stage.firstElementChild.style.visibility = 'visible';
      stage.lastElementChild.style.visibility = 'hidden';
    })()`);
    assertSamePixels(await capture(), expected, scheme);

    // Upstream has no forced-colors override; assert legibility rather than
    // reproducing the upstream forced-color raster.
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'forced-colors', value: 'active'},
    ]});
    assert.equal(await evaluate(`matchMedia('(forced-colors: active)').matches`), true);
    assertForcedColorShapes(await capture(), scheme);
  }
  assert.deepEqual(exceptions, []);
  console.log('AvatarStatusDot variant rasters match the pinned Neutral reference; forced-color fill, ring and minus remain distinct');
});
