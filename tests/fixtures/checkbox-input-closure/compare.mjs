import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {withTarget} from '../../card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const referencePath = process.env.CHECKBOX_INPUT_REFERENCE_HTML;
assert.ok(referencePath, 'BLOCKED: generate CHECKBOX_INPUT_REFERENCE_HTML using tests/fixtures/checkbox-input-closure/reference.mjs');
const reference = await readFile(referencePath, 'utf8');
assert.ok(reference.includes(`<meta name="astryx-source" content="${pin}">`));
const font = (await readFile(new URL('../../../assets/fonts/Figtree-latin.woff2', import.meta.url))).toString('base64');
const output = process.env.CHECKBOX_INPUT_RASTER_DIR ?? '/tmp/checkbox-input-closure-01';
await mkdir(output, {recursive: true});
const cases = [
  ['sm-control', '#checkbox-action'],
  ['on', '#checkbox-showcase-on'], ['off', '#checkbox-showcase-off'],
  ['mixed', '#checkbox-showcase-mixed'], ['readonly', '#checkbox-read-only'],
  ['disabled', '#checkbox-disabled'],
  ['select-all-partial', '#checkbox-select-all'],
  ['status-error', '#checkbox-error'], ['status-warning', '#checkbox-warning'],
  ['status-success', '#checkbox-success'],
];
const clip = {x: 16, y: 16, width: 480, height: 100, scale: 1};

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1024, height: 768, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  const installFont = () => evaluate(`(async () => {
    const face = new FontFace('Figtree', 'url(data:font/woff2;base64,${font})', {weight: '100 900'});
    document.fonts.add(await face.load());
    await document.fonts.ready;
  })()`);
  const capture = async selector => {
    await evaluate(`(() => {
      document.activeElement?.blur();
      const original = document.querySelector(${JSON.stringify(selector)});
      if (!original) throw new Error('Missing raster case: ' + ${JSON.stringify(selector)});
      const stage = document.createElement('div');
      stage.id = 'checkbox-raster-frame';
      stage.style.cssText = 'position:fixed;z-index:2147483647;left:16px;top:16px;width:480px;height:100px;' +
        'padding:10px;box-sizing:border-box;background:white;color-scheme:light;overflow:hidden';
      stage.append(original.cloneNode(true));
      original.parentElement.append(stage);
    })()`);
    try {
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      return (await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip})).data;
    } finally {
      await evaluate('document.getElementById("checkbox-raster-frame").remove()');
    }
  };

  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8320'});
  await waitFor('document.getElementById("checkbox-showcase-mixed")?.indeterminate');
  await installFont();
  const rust = {};
  // Capture complete fields, not only their transparent native inputs.
  for (const [name, selector] of cases) {
    await evaluate(`document.querySelector(${JSON.stringify(selector)}).closest('.astryx-checkbox-input').setAttribute('data-checkbox-capture', ${JSON.stringify(name)})`);
    const control = name === 'sm-control' ? ' .astryx-checkbox-indicator' : '';
    rust[name] = await capture(`[data-checkbox-capture="${name}"]${control}`);
  }
  await send('Page.navigate', {url: 'about:blank'});
  await waitFor('location.href === "about:blank"');
  await send('Page.setDocumentContent', {frameId: (await send('Page.getFrameTree')).frameTree.frame.id, html: reference});
  await installFont();
  const results = [];
  for (const [name] of cases) {
    const control = name === 'sm-control' ? ' .astryx-checkbox-indicator' : '';
    const upstream = await capture(`[data-checkbox-reference="${name}"] > .astryx-checkbox-input${control}`);
    await writeFile(join(output, `${name}-upstream.png`), Buffer.from(upstream, 'base64'));
    await writeFile(join(output, `${name}-rust.png`), Buffer.from(rust[name], 'base64'));
    const diff = await evaluate(`(${async function (a, b) {
      const decode = async png => {
        const bytes = Uint8Array.from(atob(png), c => c.charCodeAt(0));
        const image = await createImageBitmap(new Blob([bytes], {type: 'image/png'}));
        const canvas = document.createElement('canvas');
        canvas.width = image.width; canvas.height = image.height;
        const ctx = canvas.getContext('2d'); ctx.drawImage(image, 0, 0); image.close();
        return ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      };
      const left = await decode(a), right = await decode(b);
      let changed = 0, ink = 0;
      for (let i = 0; i < left.length; i += 4) {
        if (left[i] < 250 || left[i + 1] < 250 || left[i + 2] < 250) ink++;
        if (left.slice(i, i + 4).some((v, j) => v !== right[i + j])) changed++;
      }
      return {changed, ink};
    }})(${JSON.stringify(upstream)}, ${JSON.stringify(rust[name])})`);
    results.push({name, ...diff});
  }
  await writeFile(join(output, 'report.json'), JSON.stringify({
    pin, referenceSha256: createHash('sha256').update(reference).digest('hex'),
    chromium: await send('Browser.getVersion'), clip, results,
  }, null, 2));
  for (const result of results) {
    assert.ok(result.ink > 30, `${result.name}: nonblank upstream reference`);
    assert.equal(result.changed, 0, `${result.name}: decoded RGBA pixel comparison; captures: ${output}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('CheckboxInput closure: pinned full-field raster comparison passed');
});
