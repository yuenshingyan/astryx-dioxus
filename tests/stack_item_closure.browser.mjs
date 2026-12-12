import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {gunzipSync} from 'node:zlib';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const localFile = path => readFile(new URL(path, import.meta.url));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = gunzipSync(await localFile('./fixtures/stack-item-closure/reference.html.gz'));
const fontHash = sha256(await localFile('../assets/fonts/Figtree-latin.woff2'));
const viewport = {width: 1200, height: 800, deviceScaleFactor: 1, mobile: false};
const output = process.env.STACK_ITEM_RASTER_DIR;
const patterns = [
  {name: 'fill', width: 400, labels: ['Static', 'Fills remaining space']},
  {name: 'showcase', width: 500, labels: ['Static Width', 'Fills remaining space', 'Static Width']},
];

function stageRow(selector, {x, y, width, height}) {
  const row = document.querySelector(selector);
  const stage = document.createElement('div');
  // Set only the frame and shared inherited environment. Keep the original
  // row, descendants and Neutral theme ancestry in both arms.
  document.documentElement.style.fontSize = '16px';
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${x}px;top:${y}px;
    width:${width}px;height:${height}px;box-sizing:border-box;padding:24px;
    overflow:hidden;background:white;color-scheme:light;direction:ltr;
    writing-mode:horizontal-tb;font:400 16px/normal Figtree,system-ui,sans-serif;
    -webkit-font-smoothing:antialiased`;
  row.before(stage);
  stage.append(row);
}

function inspectRow(selector) {
  const row = document.querySelector(selector);
  const {x, y, width, height} = row.getBoundingClientRect();
  return {
    bounds: [x, y, width, height],
    items: [...row.children].map(item => {
      const card = item.querySelector('.astryx-card');
      const text = card.querySelector('.astryx-text');
      const {width, height} = card.getBoundingClientRect();
      const paint = getComputedStyle(card);
      const ink = getComputedStyle(text);
      return {
        bounds: [width, height], padding: paint.padding, radius: paint.borderRadius,
        background: paint.backgroundColor, border: paint.borderColor,
        label: text.textContent, color: ink.color, font: ink.fontFamily,
        type: [ink.fontSize, ink.fontWeight, ink.lineHeight],
      };
    }),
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
  if (isReference) {
    await waitFor(`!!document.querySelector('#stack-item-reference')`);
    assert.equal(await evaluate(`document.querySelector('meta[name="astryx-source"]').content`), pin);
    assert.equal(await evaluate(`document.querySelector('meta[name="figtree-sha256"]').content`), fontHash);
  }
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1100, y: 700});

  const shots = [];
  for (const [i, {name, width, labels}] of patterns.entries()) {
    const id = `stack-item-${name}`;
    // The reference selector remains valid after staging: the original
    // marker is still an ancestor, though the row is no longer its child.
    const selector = JSON.stringify(isReference ? `#ref-${id} .astryx-stack` : `#${id}`);
    const row = `document.querySelector(${selector})`;
    const clip = {x: 32, y: 32 + i * 112, width: 548, height: 112, scale: 1};
    await waitFor(`${row}?.children.length === ${labels.length} && getComputedStyle(${row}).display === 'flex'`);
    await evaluate(`(${stageRow})(${selector}, ${JSON.stringify(clip)})`);
    assert.equal(await evaluate(`(async () => {
      const faces = await document.fonts.load('400 16px Figtree');
      await document.fonts.ready;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return faces.some(face => face.status === 'loaded');
    })()`), true, 'Figtree must load rather than fall back');
    const metrics = await evaluate(`(${inspectRow})(${selector})`);
    assert.deepEqual(metrics.bounds.slice(0, 3), [clip.x + 24, clip.y + 24, width], `${name}: row at pinned width cap`);
    assert.ok(metrics.bounds[3] > 0 && metrics.bounds[3] <= clip.height - 48, `${name}: capture contains full row`);
    assert.deepEqual(metrics.items.map(item => item.label), labels, `${name}: ordered Card labels`);
    for (const item of metrics.items) assert.match(item.font, /^"?Figtree(?:"|,|$)/);
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
    shots.push({clip, data, metrics});
  }
  assert.deepEqual(exceptions, []);
  return shots;
}

async function comparePngs(reference, showcase, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Unexpected crop dimensions');
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return new Uint32Array(ctx.getImageData(0, 0, width, height).data.buffer);
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(showcase)]);
  let differentPixels = 0;
  let firstDifference = null;
  for (let i = 0; i < expected.length; i++) {
    if (expected[i] === actual[i]) continue;
    differentPixels++;
    firstDifference ??= {x: i % width, y: Math.floor(i / width)};
  }
  return {differentPixels, firstDifference, colors: [new Set(expected).size, new Set(actual).size]};
}

const expected = await withTarget(target => capture(target, `data:text/html;base64,${reference.toString('base64')}`, true));
await withTarget(async target => {
  const actual = await capture(target, process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8115', false);
  if (output) await mkdir(output, {recursive: true});
  const report = {pin, referenceHtmlSha256: sha256(reference), fontHash,
    browser: target.browser.Browser, userAgent: target.browser['User-Agent'],
    viewport, theme: 'Neutral light', patterns: {}};
  for (const [i, {name}] of patterns.entries()) {
    const [upstream, rust] = [expected[i], actual[i]];
    assert.deepEqual(upstream.clip, rust.clip);
    const args = [upstream.data, rust.data, upstream.clip].map(value => JSON.stringify(value)).join(', ');
    const bytes = [upstream, rust].map(shot => Buffer.from(shot.data, 'base64'));
    report.patterns[name] = {
      clip: upstream.clip,
      ...await target.evaluate(`(${comparePngs})(${args})`),
      upstream: {...upstream.metrics, pngSha256: sha256(bytes[0])},
      rust: {...rust.metrics, pngSha256: sha256(bytes[1])},
    };
    if (output) {
      await writeFile(join(output, `${name}-upstream.png`), bytes[0]);
      await writeFile(join(output, `${name}-rust.png`), bytes[1]);
    }
  }
  console.log(JSON.stringify(report, null, 2));
  for (const [name, result] of Object.entries(report.patterns)) {
    assert.ok(result.colors.every(count => count > 2), `${name}: neither capture may be blank`);
    assert.equal(result.differentPixels, 0, `${name}: decoded RGBA pixels must match the pinned template`);
  }
});
