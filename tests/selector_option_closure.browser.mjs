import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';

import {withTarget} from './card_metrics.mjs';

const reference = gunzipSync(readFileSync(new URL(
  './fixtures/selector-option-closure/reference.html.gz', import.meta.url,
)));
assert.equal(createHash('sha256').update(reference).digest('hex'),
  'e686d705200209fc9b3b137d1feb63852e5e4b79aa79f282c299aba1f6f0e104');

const viewport = {width: 1200, height: 800, deviceScaleFactor: 1, mobile: false};
const frame = {width: 332, height: 224, inset: 16, rowHeight: 48, rowCount: 4};

function stageRows(rows, isReference, {width, height, inset, rowHeight}) {
  const host = isReference ? rows[0].closest('[data-astryx-theme="neutral"]') : document.body;
  const stage = document.createElement('div');
  if (!isReference) {
    stage.className = 'astryx-theme';
    stage.dataset.astryxTheme = 'neutral';
  }
  // Fix only the crop and host slots. Each row keeps its own CSS, layout, and artwork.
  stage.style.cssText = `position:fixed;top:0;left:0;z-index:2147483647;box-sizing:border-box;
    width:${width}px;height:${height}px;padding:${inset}px;overflow:hidden;pointer-events:none;
    display:grid;grid-auto-rows:${rowHeight}px;align-items:start;background:#fff;direction:ltr;
    color-scheme:light;font:400 14px/20px Figtree;-webkit-font-smoothing:antialiased;`;
  for (const row of rows) {
    const clone = row.cloneNode(true);
    clone.removeAttribute('id');
    for (const node of clone.querySelectorAll('[id]')) node.removeAttribute('id');
    stage.append(clone);
  }
  host.append(stage);
  return Array.from(stage.children, (row, index) => {
    const rect = row.getBoundingClientRect();
    return rect.left === inset && rect.width === width - 2 * inset &&
      rect.top === inset + index * rowHeight && rect.height > 0 && rect.height <= rowHeight;
  });
}

async function compare(referencePng, showcasePng, viewport, {width, height, inset, rowHeight, rowCount}) {
  async function decode(png) {
    const img = new Image();
    img.src = `data:image/png;base64,${png}`;
    await img.decode();
    if (img.width !== viewport.width || img.height !== viewport.height) {
      throw new Error(`Unexpected viewport capture: ${img.width} × ${img.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(img, 0, 0, width, height, 0, 0, width, height);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(referencePng), decode(showcasePng)]);
  const pixel = (data, x, y) => data.subarray((y * width + x) * 4, (y * width + x) * 4 + 4);
  const white = (data, x, y) => pixel(data, x, y).every(channel => channel === 255);
  const ink = (data, left, top, right, bottom) => {
    for (let y = top; y < bottom; y++) {
      for (let x = left; x < right; x++) if (!white(data, x, y)) return true;
    }
    return false;
  };
  const coverage = [expected, actual].map(data => Array.from({length: rowCount}, (_, index) => {
    const y = inset + index * rowHeight;
    const textStart = inset + 24;
    return {
      icon: ink(data, inset, y, inset + 16, y + rowHeight),
      label: ink(data, textStart, y, width - inset, y + 20),
      description: ink(data, textStart, y + 20, width - inset, y + rowHeight),
    };
  }));
  const first = expected.findIndex((value, index) => value !== actual[index]);
  const x = Math.floor(first / 4) % width;
  const y = Math.floor(first / (4 * width));
  return {
    whiteCorner: [expected, actual].map(data => white(data, 0, 0)),
    coverage,
    mismatch: first === -1 ? null : {x, y, expected: [...pixel(expected, x, y)], actual: [...pixel(actual, x, y)]},
  };
}

async function capture({send, evaluate, waitFor, exceptions}, url, isReference) {
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: isReference ? ['http://*', 'https://*'] : ['https://*']});
  const navigation = await send('Page.navigate', {url});
  assert.ok(!navigation.errorText, navigation.errorText);
  const trigger = `document.querySelector('#selector-option-showcase [role="combobox"]')`;
  const list = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const rows = isReference ? `document.querySelectorAll('#selector-option-reference .astryx-selector-option')`
    : `${list}?.querySelectorAll('[role="option"] .astryx-selector-option')`;
  const press = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code});
    }
  };
  if (!isReference) {
    await waitFor(`!!${trigger}`);
    await send('Page.bringToFront');
    await waitFor('document.hasFocus()');
    await evaluate(`${trigger}.focus()`);
    await press('ArrowDown', 40);
    await waitFor(`${list}?.closest(':popover-open') != null`);
  }
  await waitFor(`${rows}?.length === ${frame.rowCount}`);
  await evaluate(`document.documentElement.style.fontSize = '16px'`);
  assert.equal(await evaluate(`(async () => {
    const faces = await document.fonts.load('400 14px Figtree', 'Admin Editor Viewer Billing');
    await document.fonts.ready;
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  })()`), true, 'bundled Figtree must load');
  assert.deepEqual(await evaluate(`(${stageRows})(${rows}, ${isReference}, ${JSON.stringify(frame)})`),
    Array(frame.rowCount).fill(true), 'every option must fit its capture slot');
  if (!isReference) {
    await press('Escape', 27);
    await waitFor(`${trigger}.getAttribute('aria-expanded') === 'false' && ${list}?.closest(':popover-open') == null`);
  }
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const {data} = await send('Page.captureScreenshot', {
    format: 'png', fromSurface: true, captureBeyondViewport: false,
  });
  assert.deepEqual(exceptions, []);
  return data;
}

const expected = await withTarget(target => capture(target, `data:text/html;base64,${reference.toString('base64')}`, true));
await withTarget(async target => {
  const actual = await capture(target, process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8202', false);
  const args = [expected, actual, viewport, frame].map(value => JSON.stringify(value)).join(', ');
  const result = await target.evaluate(`(${compare})(${args})`);
  const paintedRows = Array(frame.rowCount).fill({icon: true, label: true, description: true});
  assert.deepEqual(result.whiteCorner, [true, true], 'both crops must start on the white stage');
  assert.deepEqual(result.coverage, [paintedRows, paintedRows], 'all slot regions must paint in both crops');
  assert.equal(result.mismatch, null, `pinned Selector Option row raster: ${JSON.stringify(result.mismatch)}`);
  console.log('Selector Option: all four showcase rows match the pinned Neutral-light raster');
});
