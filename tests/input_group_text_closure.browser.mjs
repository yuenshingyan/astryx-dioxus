import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const fixture = await readFile(new URL('./fixtures/input-group-text-closure/reference.html', import.meta.url), 'utf8');
const viewport = {width: 1200, height: 800, deviceScaleFactor: 1, mobile: false};
const rows = [
  {id: 'input-group-text-rtl-protocol', addons: ['https://', '.com'], y: 16},
  {id: 'input-group-text-mixed', addons: ['الخطة +3 seats'], y: 64},
];

function frame(reference, pin, cases) {
  document.getElementById('input-group-text-raster')?.remove();
  const stage = document.createElement('div');
  stage.id = 'input-group-text-raster';
  stage.dir = 'rtl';
  stage.style.cssText = `position:fixed;inset:0;z-index:2147483647;background:#fff;color-scheme:light;
    display:grid;grid-template-columns:320px;grid-auto-rows:max-content;justify-content:left;
    align-content:start;gap:16px;padding:16px;font-weight:400;letter-spacing:normal`;
  if (reference !== null) {
    const host = document.createElement('div');
    host.innerHTML = reference;
    const template = host.querySelector('template');
    if (template?.dataset.astryxSource !== pin) throw new Error('Unexpected reference revision');
    stage.append(template.content);
  } else {
    for (const {id} of cases) {
      const row = document.getElementById(id).cloneNode(true);
      row.removeAttribute('id');
      const spacer = document.createElement('div');
      spacer.dataset.captureSpacer = '';
      row.querySelector('input').replaceWith(spacer);
      stage.append(row);
    }
  }
  // Reserve the same flex slot in both arms; do not repaint or resize the addons.
  for (const spacer of stage.querySelectorAll('[data-capture-spacer]')) {
    spacer.style.cssText = 'flex:1;min-inline-size:0;margin-inline-start:-1px';
  }
  document.getElementById('input-group-text-examples').append(stage);
  return Array.from(stage.querySelectorAll(':scope > div'), row => {
    const {x, y, width, height} = row.getBoundingClientRect();
    return {
      bounds: [x, y, width, height],
      direction: getComputedStyle(row).direction,
      addons: Array.from(row.querySelectorAll('[data-astryx-input-group-item]'), cell => cell.textContent),
    };
  });
}

async function compare(reference, port, cases, viewport) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== viewport.width || image.height !== viewport.height) {
      throw new Error(`Unexpected capture dimensions: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(image.width, image.height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(port)]);
  return cases.map(({y}) => {
    const [a, b] = [expected, actual].map(ctx => ctx.getImageData(16, y, 320, 32).data);
    let differingPixels = 0;
    let expectedInk = 0;
    let actualInk = 0;
    for (let i = 0; i < a.length; i += 4) {
      if (a[i] < 128) expectedInk++;
      if (b[i] < 128) actualInk++;
      if (a[i] !== b[i] || a[i + 1] !== b[i + 1] || a[i + 2] !== b[i + 2] || a[i + 3] !== b[i + 3]) {
        differingPixels++;
      }
    }
    return {differingPixels, expectedInk, actualInk};
  });
}

await withTarget(async ({browser, send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const navigation = await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8158'});
  assert.ok(!navigation.errorText, navigation.errorText);
  await waitFor(`(() => {
    const row = document.getElementById('input-group-text-mixed');
    const addon = row?.querySelector('.astryx-input-group-text');
    return !!(addon && row.querySelector('input') && getComputedStyle(addon).display === 'flex');
  })()`);
  assert.equal(await evaluate(`(async () => {
    document.documentElement.style.fontSize = '16px';
    const faces = await document.fonts.load('400 14px Figtree');
    await document.fonts.ready;
    return faces.some(face => face.status === 'loaded');
  })()`), true, 'Both arms must use the locally bundled Figtree face for Latin text');

  async function capture(reference) {
    const args = [reference, pin, rows].map(value => JSON.stringify(value)).join(', ');
    const bounds = await evaluate(`(${frame})(${args})`);
    assert.deepEqual(bounds, rows.map(({y, addons}) => ({bounds: [16, y, 320, 32], direction: 'rtl', addons})));
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    // The fixed stage uses viewport coordinates; crop after capturing the viewport.
    return (await send('Page.captureScreenshot', {
      format: 'png', fromSurface: true, captureBeyondViewport: false,
    })).data;
  }

  const reference = await capture(fixture);
  const port = await capture(null);
  const args = [reference, port, rows, viewport].map(value => JSON.stringify(value)).join(', ');
  const results = await evaluate(`(${compare})(${args})`);
  console.log(JSON.stringify({pin, browser: browser.Browser, results}));
  for (const [i, {differingPixels, expectedInk, actualInk}] of results.entries()) {
    assert.ok(expectedInk > 0 && actualInk > 0, `${rows[i].id}: both captures must contain text ink`);
    assert.equal(differingPixels, 0, `${rows[i].id}: differs from the pinned addon replay`);
  }
  assert.deepEqual(exceptions, []);
});
