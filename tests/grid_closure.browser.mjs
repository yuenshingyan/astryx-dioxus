import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {gunzipSync} from 'node:zlib';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const upstream = gunzipSync(await readFile(new URL('./fixtures/grid-closure/reference.html.gz', import.meta.url)));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
assert.equal(sha256(upstream), 'a7ef35f71185ecda7e8c7fc5ba100ab506b79bfabe840f6c476556245c99d789');
const viewport = {width: 1200, height: 1200, deviceScaleFactor: 1, mobile: false};
const patterns = [
  {id: 'fixed', name: 'GridShowcase', width: 400, count: 12},
  {id: 'with-span', name: 'GridWithGridSpan', width: 500, count: 9},
];
const output = process.env.GRID_RASTER_DIR;
if (output) await mkdir(output, {recursive: true});

function frameGrid(root, width) {
  // Preserve each renderer's own Neutral theme ancestor and all component styles.
  document.documentElement.style.fontSize = '16px';
  const stage = document.createElement('div');
  stage.id = 'grid-raster-stage';
  stage.style.cssText = `position:fixed;z-index:2147483647;left:32px;top:32px;
    width:${width + 48}px;height:1100px;box-sizing:border-box;padding:24px;
    display:block;overflow:hidden;background:#fff;color-scheme:light;
    direction:ltr;writing-mode:horizontal-tb;font:400 14px/20px Figtree;
    -webkit-font-smoothing:antialiased`;
  root.before(stage);
  stage.append(root);
}

async function capture({send, evaluate, waitFor, exceptions}, url, isUpstream, pattern) {
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: isUpstream ? ['http://*', 'https://*'] : ['https://*']});
  const navigation = await send('Page.navigate', {url});
  assert.ok(!navigation.errorText, navigation.errorText);
  const selector = isUpstream ? `#grid-${pattern.id}-reference > .astryx-grid` : `#grid-${pattern.id}`;
  const source = `document.querySelector(${JSON.stringify(selector)})`;
  await waitFor(`${source}?.children.length === ${pattern.count} && getComputedStyle(${source}).display === 'grid'`);
  if (isUpstream) assert.equal(await evaluate(`document.querySelector('meta[name="astryx-source"]').content`), pin);
  await evaluate(`(${frameGrid})(${source}, ${pattern.width})`);
  const root = `document.querySelector('#grid-raster-stage > .astryx-grid')`;
  assert.equal(await evaluate(`(async () => {
    const faces = await document.fonts.load('400 14px Figtree');
    await document.fonts.ready;
    return faces.some(face => face.status === 'loaded');
  })()`), true, 'Figtree must load instead of falling back');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1100, y: 1150});
  const shots = [];
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${root}.dir = '${direction}'`);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const info = await evaluate(`(() => {
      const grid = ${root};
      const {x, y, width, height} = grid.getBoundingClientRect();
      return {bounds: [x, y, width, height], direction: getComputedStyle(grid).direction,
        labels: [...grid.children].map(node => node.textContent),
        variants: [...grid.querySelectorAll('.astryx-card')].map(node => node.dataset.variant)};
    })()`);
    assert.deepEqual(info.bounds.slice(0, 3), [56, 56, pattern.width], 'full grid starts at the same integer origin');
    assert.ok(info.bounds[3] > 0 && info.bounds[3] < 1052, 'full grid must fit inside the stage');
    assert.equal(info.direction, direction);
    const clip = {x: 32, y: 32, width: pattern.width + 48, height: Math.ceil(info.bounds[3]) + 48, scale: 1};
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
    shots.push({data, clip, info, direction});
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

for (const pattern of patterns) {
  const expected = await withTarget(target => capture(target,
    `data:text/html;base64,${upstream.toString('base64')}`, true, pattern));
  await withTarget(async target => {
    const actual = await capture(target, process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8113', false, pattern);
    for (const [i, reference] of expected.entries()) {
      const context = `${pattern.name} ${reference.direction}`;
      const candidate = actual[i];
      const bytes = [reference, candidate].map(shot => Buffer.from(shot.data, 'base64'));
      if (output) {
        for (const [j, label] of ['upstream', 'showcase'].entries()) {
          await writeFile(join(output, `${pattern.id}-${reference.direction}-${label}.png`), bytes[j]);
        }
      }
      assert.deepEqual(candidate.info, reference.info, `${context}: geometry, labels and variants match`);
      assert.deepEqual(candidate.clip, reference.clip, `${context}: same full-grid crop`);
      const args = [reference.data, candidate.data, reference.clip].map(value => JSON.stringify(value)).join(',');
      const result = await target.evaluate(`(${comparePngs})(${args})`);
      console.log(JSON.stringify({pattern: pattern.name, direction: reference.direction, pin,
        referenceHtmlSha256: sha256(upstream), browser: target.browser.Browser, viewport,
        clip: reference.clip, theme: 'Neutral light', ...result,
        upstreamPngSha256: sha256(bytes[0]), showcasePngSha256: sha256(bytes[1])}, null, 2));
      assert.ok(result.colors.every(count => count > 2), `${context}: neither capture may be blank`);
      assert.equal(result.differentPixels, 0, `${context}: decoded RGBA pixels must match upstream`);
    }
  });
}
