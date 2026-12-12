import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {gunzipSync} from 'node:zlib';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const reference = gunzipSync(await readFile(new URL(
  './fixtures/typeahead-item-closure/reference.html.gz', import.meta.url,
)));
assert.equal(createHash('sha256').update(reference).digest('hex'),
  '2eb5c68405080e8ccde9ab6e35c069d6218aa00ca82a8a0ed4ff5f0426f2fd2d');

const viewport = {width: 1200, height: 800, deviceScaleFactor: 1, mobile: false};
const clip = {x: 24, y: 24, width: 352, height: 220};
const cases = [
  {name: 'basic', field: 'typeahead-item-basic', count: 3},
  {name: 'showcase', field: 'typeahead-item-people', count: 4},
  {name: 'disabled', count: 1},
];

function frame(rows, {x, y, width, height}) {
  const theme = rows[0].closest('[data-astryx-theme="neutral"]');
  if (!theme) throw new Error('The rows must remain in their Neutral theme');
  document.getElementById('typeahead-item-raster')?.remove();
  const stage = document.createElement('div');
  stage.id = 'typeahead-item-raster';
  // Normalize the capture frame only; use each implementation's own tokens
  // and CSS, including the disabled opacity, Avatar paint and text overflow.
  stage.style.cssText = `position:fixed;left:${x}px;top:${y}px;width:${width}px;height:${height}px;
    z-index:2147483647;box-sizing:border-box;overflow:hidden;pointer-events:none;padding:24px;
    background:#fff;color-scheme:light;direction:ltr;font:400 14px/20px Figtree;
    -webkit-font-smoothing:antialiased`;
  for (const row of rows) {
    const clone = row.cloneNode(true);
    clone.removeAttribute('id');
    stage.append(clone);
  }
  theme.append(stage);
  return [...stage.children].map(row => {
    const rect = row.getBoundingClientRect();
    return rect.height > 0 && rect.width > 0 && rect.left >= x && rect.top >= y &&
      rect.right <= x + width && rect.bottom <= y + height;
  });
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
  await waitFor(isReference ? `!!document.getElementById('basic-reference')` :
    `!!document.querySelector('#typeahead-item-basic input')`);
  if (isReference) {
    assert.equal(await evaluate(`document.querySelector('meta[name="astryx-source"]').content`), pin);
  } else {
    await send('Page.bringToFront');
    await waitFor('document.hasFocus()');
  }
  await evaluate(`document.documentElement.style.fontSize = '16px'`);
  assert.equal(await evaluate(`(async () => {
    const faces = (await Promise.all([400, 500].map(weight => document.fonts.load(weight + ' 14px Figtree')))).flat();
    await document.fonts.ready;
    return faces.length > 0 && faces.every(face => face.status === 'loaded');
  })()`), true, 'the bundled Figtree face must load');

  const shots = [];
  for (const {name, field, count} of cases) {
    let rows;
    if (isReference) {
      rows = `document.querySelectorAll('#${name}-reference > .astryx-typeahead-item')`;
    } else if (field) {
      const input = `document.querySelector('#${field} input[role=combobox]')`;
      await evaluate(`${input}.focus()`);
      rows = `document.getElementById(${input}.getAttribute('aria-controls'))?.querySelectorAll('[role=option] .astryx-typeahead-item')`;
    } else {
      rows = `document.querySelectorAll('#typeahead-item-narrow.astryx-typeahead-item')`;
    }
    await waitFor(`${rows}?.length === ${count}`);
    assert.deepEqual(await evaluate(`(${frame})(${rows}, ${JSON.stringify(clip)})`),
      Array(count).fill(true), `${name}: every row must fit the capture frame`);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    // Focusing a showcase field can scroll the long page. CDP clips use page
    // coordinates, but the fixed stage uses viewport coordinates. Capture
    // the viewport and crop in pixel space so both arms use the same origin.
    const {data} = await send('Page.captureScreenshot', {
      format: 'png', fromSurface: true, captureBeyondViewport: false,
    });
    shots.push(data);
  }
  assert.deepEqual(exceptions, []);
  return shots;
}

async function compare(referencePng, portPng, {x, y, width, height}, viewport) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== viewport.width || image.height !== viewport.height) {
      throw new Error(`Unexpected viewport capture: ${image.width} × ${image.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, x, y, width, height, 0, 0, width, height);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(referencePng), decode(portPng)]);
  const whiteCorner = [expected, actual].map(data => data.subarray(0, 4).every(channel => channel === 255));
  let differingPixels = 0;
  let referenceInk = 0;
  let portInk = 0;
  let firstDifference;
  const pixel = (data, i) => data.subarray(i, i + 4);
  for (let i = 0; i < expected.length; i += 4) {
    const a = pixel(expected, i);
    const b = pixel(actual, i);
    if (a.some(channel => channel !== 255)) referenceInk++;
    if (b.some(channel => channel !== 255)) portInk++;
    if (a.some((channel, j) => channel !== b[j])) {
      differingPixels++;
      firstDifference ??= {x: (i / 4) % width, y: Math.floor(i / 4 / width),
        expected: [...a], actual: [...b]};
    }
  }
  return {differingPixels, whiteCorner, referenceInk, portInk, firstDifference};
}

const expected = await withTarget(target => capture(target, `data:text/html;base64,${reference.toString('base64')}`, true));
await withTarget(async target => {
  const actual = await capture(target, process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8175', false);
  const comparisons = [];
  for (const [i, {name}] of cases.entries()) {
    const args = [expected[i], actual[i], clip, viewport].map(value => JSON.stringify(value)).join(', ');
    comparisons.push({name, ...await target.evaluate(`(${compare})(${args})`)});
  }
  console.log(JSON.stringify({pin, browser: target.browser.Browser, comparisons}, null, 2));
  for (const result of comparisons) {
    assert.deepEqual(result.whiteCorner, [true, true], `${result.name}: both crops must start on the white stage`);
    assert.ok(result.referenceInk > 0 && result.portInk > 0, `${result.name}: neither capture may be blank`);
    assert.equal(result.differingPixels, 0, `${result.name}: differs from the pinned row raster`);
  }
});
