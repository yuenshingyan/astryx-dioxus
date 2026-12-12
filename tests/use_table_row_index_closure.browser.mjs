import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {neutral, referenceTable} from './fixtures/use-table-row-index-closure/reference.mjs';

const clip = {x: 8, y: 8, width: 48, height: 248, scale: 1};

function mount(scheme, surface, reference) {
  const host = document.createElement('div');
  host.id = 'row-index-raster';
  host.dir = 'ltr';
  host.dataset.astryxTheme = 'neutral';
  host.style.cssText = 'position:fixed;inset:0 auto auto 0;z-index:2147483647;pointer-events:none;' +
    'box-sizing:border-box;width:616px;height:264px;padding:8px;font:400 14px/1.4286 Figtree;' +
    `background:${surface};color-scheme:${scheme};`;
  if (reference !== null) {
    host.innerHTML = reference;
  } else {
    const table = document.getElementById('table-row-index-tracks').cloneNode(true);
    table.removeAttribute('id');
    host.append(table);
  }
  document.getElementById(host.id)?.remove();
  document.body.append(host);
  return [...host.querySelector('table').rows].map(row => {
    const {x, y, width, height} = row.cells[0].getBoundingClientRect();
    return {x, y, width, height};
  });
}

async function comparePixels(reference, actual, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Capture size mismatch');
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, output] = await Promise.all([decode(reference), decode(actual)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let hasGlyphInk = false;
  for (let i = 0; i < expected.length; i += 4) {
    const x = (i / 4) % width;
    const y = Math.floor(i / (4 * width));
    for (let c = 0; c < 4; c++) {
      // The left edge contains only surface and divider lines; count ink that
      // differs from that scanline so a reference of just rules cannot pass.
      hasGlyphInk ||= expected[i + c] !== expected[i - 4 * x + c];
      if (expected[i + c] !== output[i + c]) {
        return {x, y, expected: rgba(expected, i), actual: rgba(output, i)};
      }
    }
  }
  return hasGlyphInk ? null : {error: 'reference contains no glyph ink'};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  await waitFor('document.getElementById("table-row-index-tracks")?.tBodies[0]?.rows.length === 5');
  for (const weight of [400, 600]) {
    assert.equal(await evaluate(`document.fonts.load('${weight} 14px Figtree').then(faces =>
      faces.some(face => face.status === 'loaded'))`), true, `local Figtree weight ${weight} loaded`);
  }

  for (const [scheme, colors] of Object.entries(neutral)) {
    const capture = async reference => {
      const args = [scheme, colors.surface, reference].map(value => JSON.stringify(value));
      const boxes = await evaluate(`(${mount})(${args.join(',')})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return {boxes, data};
    };
    const expected = await capture(referenceTable(colors));
    const actual = await capture(null);
    assert.equal(expected.boxes.length, 6, `${scheme}: reference header and five body rows`);
    assert.ok(expected.boxes.every(({x, y, width, height}) =>
      x === clip.x && width === clip.width && height > 0 && y >= clip.y && y + height <= clip.y + clip.height),
    `${scheme}: capture contains the complete reference index column`);
    assert.deepEqual(actual.boxes, expected.boxes, `${scheme}: index column and row boundaries`);
    const args = [expected.data, actual.data, clip].map(value => JSON.stringify(value));
    const mismatch = await evaluate(`(${comparePixels})(${args.join(',')})`);
    assert.equal(mismatch, null, `${scheme}: index column pixel mismatch: ${JSON.stringify(mismatch)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('useTableRowIndex: leading column raster matches the pinned Neutral source replay in light and dark');
});
