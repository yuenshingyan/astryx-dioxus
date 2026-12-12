// Opt-in: a self-contained upstream render is required. See README.md.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';

import {withTarget} from '../../card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const viewport = {width: 1024, height: 768, deviceScaleFactor: 1, mobile: false};
const clip = {x: 32, y: 32, width: 640, height: 304, scale: 1};
const cases = [
  ['CenterHorizontal', '#center-formatting', true],
  ['CenterInsideACard', '#center-empty-state', true],
  ['CenterShowcase', '#center-showcase', false],
];
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

function prepare(root, clip) {
  if (!root) throw new Error('Missing recipe root');
  const stage = document.createElement('div');
  stage.id = 'center-raster-stage';
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;
    width:${clip.width}px;height:${clip.height}px;box-sizing:border-box;padding:24px;
    display:block;overflow:hidden;background:#fff;color:var(--color-text-primary);
    color-scheme:light;direction:ltr;writing-mode:horizontal-tb;font:400 14px/20px Figtree`;
  const anchor = document.createComment('Center raster placeholder');
  root.before(anchor, stage);
  stage.append(root);
  window.restoreCenterRaster = () => {
    anchor.replaceWith(root);
    stage.remove();
  };
}

async function captures(target, url, upstream) {
  const {send, evaluate, waitFor} = target;
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: upstream ? ['http://*', 'https://*'] : ['https://*']});
  const nav = await send('Page.navigate', {url});
  assert.ok(!nav.errorText, `${url}: ${nav.errorText}`);
  const roots = cases.map(([name, selector, hasCard]) => upstream
    ? `document.querySelector('[data-center-reference="${name}"]')?.firstElementChild`
    : `document.querySelector('${selector}')${hasCard ? "?.closest('.astryx-card')" : ''}`);
  await waitFor(roots.map(expr => `!!(${expr})`).join(' && '));
  if (upstream) {
    assert.equal(await evaluate('document.querySelector(\'meta[name="astryx-source"]\')?.content'), pin);
  }
  await evaluate(`document.documentElement.style.fontSize = '16px'`);
  await evaluate('document.activeElement?.blur()');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1000, y: 700});
  const shots = [];
  for (const [i, expr] of roots.entries()) {
    await evaluate(`(${prepare})(${expr}, ${JSON.stringify(clip)})`);
    try {
      const info = await evaluate(`(async () => {
        const fonts = await Promise.all([400, 600, 700].map(weight => document.fonts.load(weight + ' 14px Figtree')));
        await document.fonts.ready;
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const stage = document.getElementById('center-raster-stage');
        const {x, y, width, height} = stage.getBoundingClientRect();
        const root = stage.firstElementChild;
        const bounds = root.getBoundingClientRect();
        const center = root.matches('.astryx-center') ? root : root.querySelector('.astryx-center');
        return {frame: [x, y, width, height], fontLoaded: fonts.every(faces => faces.length > 0),
          root: [bounds.x - x, bounds.y - y, bounds.width, bounds.height],
          axis: center?.dataset.axis, buttonNames: [...root.querySelectorAll('button')].map(b => b.getAttribute('aria-label')),
          text: root.textContent};
      })()`);
      const name = cases[i][0];
      assert.deepEqual(info.frame, [clip.x, clip.y, clip.width, clip.height], `${name}: capture frame`);
      assert.ok(info.fontLoaded, `${name}: Figtree must be loaded (no fallback)`);
      assert.ok(info.root[2] > 0 && info.root[3] > 0, `${name}: recipe must be visible`);
      assert.equal(info.axis, i === 0 ? 'horizontal' : 'both', `${name}: recipe axis`);
      if (i === 0) assert.deepEqual(info.buttonNames, ['Bold', 'Italic', 'Underline', 'List', 'Link', 'Image']);
      if (i === 1) assert.match(info.text, /No messages yet.*Messages from your team will appear here\./s);
      if (i === 2) assert.match(info.text, /Centered content.*Horizontally and vertically aligned\./s);
      const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
      shots.push({data, root: info.root, sha256: sha256(Buffer.from(data, 'base64'))});
    } finally {
      await evaluate('window.restoreCenterRaster()');
    }
  }
  return shots;
}

async function pixelDiff(upstream, dioxus, width, height) {
  async function rgba(png) {
    const data = Uint8Array.from(atob(png), c => c.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([data], {type: 'image/png'}));
    if (bitmap.width !== width || bitmap.height !== height) {
      throw new Error(`Unexpected PNG size ${bitmap.width}×${bitmap.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d', {willReadFrequently: true});
    ctx.drawImage(bitmap, 0, 0);
    bitmap.close();
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [a, b] = await Promise.all([rgba(upstream), rgba(dioxus)]);
  let differentPixels = 0, maxChannelDelta = 0, referenceInk = 0, showcaseInk = 0;
  for (let i = 0; i < a.length; i += 4) {
    let pixelDelta = 0;
    for (let channel = 0; channel < 4; channel++) {
      pixelDelta = Math.max(pixelDelta, Math.abs(a[i + channel] - b[i + channel]));
    }
    differentPixels += Number(pixelDelta > 0);
    maxChannelDelta = Math.max(maxChannelDelta, pixelDelta);
    referenceInk += Number(a[i] < 255 || a[i + 1] < 255 || a[i + 2] < 255);
    showcaseInk += Number(b[i] < 255 || b[i + 1] < 255 || b[i + 2] < 255);
  }
  return {differentPixels, totalPixels: width * height, maxChannelDelta, referenceInk, showcaseInk};
}

const referencePath = process.argv[2];
if (!referencePath || referencePath === '--help') {
  console.log('Usage: node tests/fixtures/center-closure/compare.mjs /absolute/path/to/reference.html');
  process.exit(referencePath ? 0 : 1);
}
const referenceDigest = sha256(await readFile(referencePath));
const outputDir = process.env.CENTER_RASTER_DIR;
if (outputDir) await mkdir(outputDir, {recursive: true});
const reference = await withTarget(target => captures(target, pathToFileURL(referencePath).href, true));
const showcase = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8114';
await withTarget(async target => {
  const actual = await captures(target, showcase, false);
  const report = {pin, referenceDigest, browser: target.browser.Browser, viewport, clip,
    mode: 'Neutral light, LTR, horizontal-tb, Figtree', cases: {}};
  for (const [i, [name]] of cases.entries()) {
    const a = reference[i], b = actual[i];
    if (outputDir) {
      await writeFile(join(outputDir, `${name}-upstream.png`), Buffer.from(a.data, 'base64'));
      await writeFile(join(outputDir, `${name}-showcase.png`), Buffer.from(b.data, 'base64'));
    }
    const argumentsJson = [a.data, b.data, clip.width, clip.height].map(value => JSON.stringify(value)).join(',');
    report.cases[name] = {
      ...await target.evaluate(`(${pixelDiff})(${argumentsJson})`),
      referenceRoot: a.root, showcaseRoot: b.root, referencePngSha256: a.sha256, showcasePngSha256: b.sha256,
    };
  }
  console.log(JSON.stringify(report, null, 2));
  for (const [name, result] of Object.entries(report.cases)) {
    assert.ok(result.referenceInk > 0 && result.showcaseInk > 0, `${name}: captures must not be blank`);
  }
  assert.deepEqual(Object.values(report.cases).map(result => result.differentPixels), [0, 0, 0],
    'Expected exact decoded pixel equality for Horizontal Center, Inside a Card, and Center');
});
