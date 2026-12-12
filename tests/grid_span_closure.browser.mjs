import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {gunzipSync} from 'node:zlib';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const fixture = new URL('./fixtures/grid-span-closure/reference.html.gz', import.meta.url);
const upstream = gunzipSync(await readFile(fixture));
const viewport = {width: 1200, height: 800, deviceScaleFactor: 1, mobile: false};
const patterns = [
  {id: 'columns', name: 'GridSpanColumns', height: 172,
    labels: ['Spans 2 columns', '1 col', '1 col', 'Spans 2 columns']},
  {id: 'showcase', name: 'GridSpanShowcase', height: 264,
    labels: ['Spans 3 columns', '1 col', '1 col', 'Full-width row', '1 col', 'Spans 2 columns']},
];
const stageId = 'grid-span-raster-stage';
const directions = ['ltr', 'rtl'];
const output = process.env.GRID_SPAN_RASTER_DIR;
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

function frameGrid(root, {x, y, width, height}, stageId) {
  // Keep the real grid under its own Neutral theme. Standardize only the
  // inherited environment and capture frame, not any component's styles.
  document.documentElement.style.fontSize = '16px';
  const stage = document.createElement('div');
  stage.id = stageId;
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${x}px;top:${y}px;
    width:${width}px;height:${height}px;box-sizing:border-box;padding:24px;
    display:block;overflow:hidden;background:#fff;color-scheme:light;
    direction:ltr;writing-mode:horizontal-tb;font:400 14px/20px Figtree;
    -webkit-font-smoothing:antialiased`;
  root.before(stage);
  stage.append(root);
}

async function capture({send, evaluate, waitFor, exceptions}, url, isUpstream, pattern, clip) {
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: isUpstream ? ['http://*', 'https://*'] : ['https://*']});
  const navigation = await send('Page.navigate', {url});
  assert.ok(!navigation.errorText, navigation.errorText);
  const id = `grid-span-${pattern.id}`;
  const selector = isUpstream ? `#${id}-reference > .astryx-grid` : `#${id}`;
  const sourceRoot = `document.querySelector(${JSON.stringify(selector)})`;
  await waitFor(`${sourceRoot}?.children.length === ${pattern.labels.length} && getComputedStyle(${sourceRoot}).display === 'grid'`);
  if (isUpstream) {
    assert.equal(await evaluate(`document.querySelector('meta[name="astryx-source"]').content`), pin);
  }
  await evaluate(`(${frameGrid})(${sourceRoot}, ${JSON.stringify(clip)}, ${JSON.stringify(stageId)})`);
  // The grid is now a child of the capture stage, not of its original container.
  const root = `document.querySelector('#${stageId} > .astryx-grid')`;
  assert.equal(await evaluate(`(async () => {
    const faces = await document.fonts.load('400 14px Figtree');
    await document.fonts.ready;
    return faces.some(face => face.status === 'loaded');
  })()`), true, 'Figtree must load rather than fall back');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1100, y: 700});

  const shots = [];
  for (const direction of directions) {
    await evaluate(`${root}.dir = ${JSON.stringify(direction)}`);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const info = await evaluate(`(() => {
      const root = ${root};
      const {x, y, width, height} = root.getBoundingClientRect();
      const text = [...root.querySelectorAll('.astryx-text')];
      return {
        bounds: [x, y, width, height],
        direction: getComputedStyle(root).direction,
        labels: text.map(node => node.textContent),
        font: getComputedStyle(text[0]).fontFamily,
      };
    })()`);
    const context = `${pattern.name} ${isUpstream ? 'upstream' : 'Dioxus'} ${direction}`;
    assert.deepEqual(info.bounds, [clip.x + 24, clip.y + 24, 400, pattern.height], `${context}: full grid is inside the crop`);
    assert.equal(info.direction, direction, context);
    assert.deepEqual(info.labels, pattern.labels, context);
    assert.match(info.font, /^"?Figtree(?:"|,|$)/);
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
    shots.push(data);
  }
  assert.deepEqual(exceptions, []);
  return shots;
}

async function comparePngs(reference, showcase, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Unexpected crop size');
    const canvas = new OffscreenCanvas(width, height).getContext('2d');
    canvas.drawImage(image, 0, 0);
    return canvas.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(showcase)]);
  const colors = [new Set(), new Set()];
  let differentPixels = 0;
  let firstDifference = null;
  for (let i = 0; i < expected.length; i += 4) {
    const a = expected.subarray(i, i + 4).join(',');
    const b = actual.subarray(i, i + 4).join(',');
    colors[0].add(a);
    colors[1].add(b);
    if (a !== b) {
      differentPixels++;
      firstDifference ??= {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: a, actual: b};
    }
  }
  return {differentPixels, firstDifference, colors: colors.map(set => set.size)};
}

const referenceUrl = `data:text/html;base64,${upstream.toString('base64')}`;
const showcaseUrl = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8113';
if (output) await mkdir(output, {recursive: true});
const reports = [];
for (const pattern of patterns) {
  const clip = {x: 32, y: 32, width: 448, height: pattern.height + 48, scale: 1};
  const expected = await withTarget(target => capture(target, referenceUrl, true, pattern, clip));
  await withTarget(async target => {
    const actual = await capture(target, showcaseUrl, false, pattern, clip);
    const report = {pattern: pattern.name, pin, referenceHtmlSha256: sha256(upstream),
      browser: target.browser.Browser, viewport, clip, theme: 'Neutral light', directions: {}};
    for (const [i, direction] of directions.entries()) {
      const images = [expected[i], actual[i]];
      const bytes = images.map(data => Buffer.from(data, 'base64'));
      const args = [...images, clip].map(value => JSON.stringify(value)).join(', ');
      report.directions[direction] = {
        ...await target.evaluate(`(${comparePngs})(${args})`),
        upstreamPngSha256: sha256(bytes[0]), showcasePngSha256: sha256(bytes[1]),
      };
      if (output) {
        await writeFile(join(output, `${pattern.id}-${direction}-upstream.png`), bytes[0]);
        await writeFile(join(output, `${pattern.id}-${direction}-showcase.png`), bytes[1]);
      }
    }
    console.log(JSON.stringify(report, null, 2));
    reports.push(report);
  });
}
for (const report of reports) {
  for (const [direction, result] of Object.entries(report.directions)) {
    const context = `${report.pattern} ${direction}`;
    assert.ok(result.colors.every(count => count > 2), `${context}: neither capture may be blank`);
    assert.equal(result.differentPixels, 0, `${context}: differs from the upstream raster`);
  }
}
