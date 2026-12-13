import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {neutral, referenceHeader} from './fixtures/table-header-cell-closure/reference.mjs';

const clip = {x: 0, y: 0, width: 256, height: 80, scale: 1};
const densities = ['compact', 'balanced', 'spacious'];
const dividerModes = ['rows', 'columns', 'grid', 'none'];

function mountCapture({width, height}, scheme, {surface, primary}, direction, density, dividers, reference) {
  const host = document.createElement('div');
  host.id = 'header-cell-raster';
  host.dir = direction;
  // Use the same caller surface and typeface for both captures. The caller
  // size is larger than the label size so a lost size declaration is visible.
  host.style.cssText = `position:fixed;top:0;left:0;z-index:2147483647;pointer-events:none;` +
    `box-sizing:border-box;width:${width}px;height:${height}px;padding:8px;` +
    `background:${surface};color:${primary};color-scheme:${scheme};font:400 18px/1.4286 Figtree;`;
  if (reference !== null) {
    host.innerHTML = reference;
  } else if (density === null) {
    const cell = document.getElementById('project-hours-column').cloneNode(true);
    cell.removeAttribute('id');
    host.innerHTML = '<table><thead><tr></tr></thead></table>';
    host.querySelector('tr').append(cell);
  } else {
    host.dataset.astryxTheme = 'neutral';
    const table = document.getElementById('quarterly-table').cloneNode(true);
    table.removeAttribute('id');
    table.removeAttribute('style'); // The showcase's minimum width is caller-supplied.
    [...table.tBodies].forEach(body => body.remove()); // Compare header paint only.
    [...table.tHead.rows[0].cells].slice(2).forEach(cell => cell.remove());
    table.dataset.density = density;
    table.dataset.dividers = dividers;
    host.append(table);
  }
  document.getElementById(host.id)?.remove();
  document.body.append(host);
  const {left, top, right, bottom} = host.querySelector('table').getBoundingClientRect();
  return left >= 8 && top >= 8 && right > left && bottom > top && right <= width - 8 && bottom <= height - 8;
}

async function firstPixelMismatch(reference, output, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Capture size mismatch');
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(output)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let hasPaint = false;
  for (let i = 0; i < expected.length; i += 4) {
    for (let c = 0; c < 4; c++) {
      hasPaint ||= expected[i + c] !== expected[c];
      if (expected[i + c] !== actual[i + c]) {
        return {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: rgba(expected, i), actual: rgba(actual, i)};
      }
    }
  }
  return hasPaint ? null : {error: 'blank reference'};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8172'});
  await waitFor('!!document.querySelector("#quarterly-table thead th") && !!document.getElementById("project-hours-column")');
  // The full pixel matrix needs foreground animation frames, not a throttled tab.
  await send('Page.bringToFront');
  await waitFor("document.visibilityState === 'visible' && document.hasFocus()");
  for (const weight of [600, 700]) {
    assert.equal(await evaluate(`document.fonts.load('${weight} 14px Figtree').then(faces =>
      faces.some(face => face.status === 'loaded'))`), true, `local Figtree weight ${weight} loaded`);
  }

  const cases = [[null, null], ...densities.flatMap(density => dividerModes.map(dividers => [density, dividers]))];
  for (const [scheme, colors] of Object.entries(neutral)) {
    for (const direction of ['ltr', 'rtl']) {
      for (const [density, dividers] of cases) {
        const label = `${scheme}/${direction}/${density ?? 'standalone'}/${dividers ?? 'native'}`;
        const capture = async reference => {
          const args = [clip, scheme, colors, direction, density, dividers, reference].map(value => JSON.stringify(value));
          assert.equal(await evaluate(`(${mountCapture})(${args.join(',')})`), true, `${label}: table fits the clip`);
          await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
          const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
          return data;
        };
        const expected = await capture(referenceHeader(density, dividers, colors));
        const actual = await capture(null);
        const args = [expected, actual, clip].map(value => JSON.stringify(value));
        const mismatch = await evaluate(`(${firstPixelMismatch})(${args.join(',')})`);
        assert.equal(mismatch, null, `${label}: ${JSON.stringify(mismatch)}`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('TableHeaderCell: standalone and inherited density/divider captures match the pinned Neutral source replay');
});
