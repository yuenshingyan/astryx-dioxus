// Serve heading_patterns (HEADING_URL) or the coordinator's showcase (SHOWCASE_URL).
// Uses owned CDP targets only.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {openTextPage} from './internal/text_cdp.mjs';

const reference = readFileSync(new URL('./fixtures/heading-closure/reference.html', import.meta.url), 'utf8');
const types = [null, 'display-1', 'display-2', 'display-3', 'closure-hero'];
const weights = [null, 'normal', 'medium', 'semibold', 'bold'];
const clip = {x: 0, y: 0, width: 1920, height: 1600, scale: 1};
const page = await openTextPage();

function present(referenceHtml, scheme, themed, types, weights) {
  document.getElementById('heading-closure-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'heading-closure-capture';
  host.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:1920px;height:1600px;` +
    `overflow:hidden;direction:ltr;color-scheme:${scheme};background:${scheme === 'light' ? '#fff' : '#181818'};` +
    `font-family:Figtree,sans-serif;--font-family-heading:Figtree,sans-serif;`;
  document.body.append(host);
  if (referenceHtml !== null) {
    const shadow = host.attachShadow({mode: 'open'});
    shadow.innerHTML = referenceHtml;
    const grid = shadow.querySelector('main');
    grid.classList.toggle('themed', themed);
    for (const [typeIndex, type] of types.entries()) {
      for (const [weightIndex, weight] of weights.entries()) {
        for (let level = 1; level <= 6; level++) {
          const heading = document.createElement('h' + level);
          heading.textContent = 'Heading Ag 123';
          heading.dataset.closureCase = `${typeIndex}-${weightIndex}-${level}`;
          if (type) heading.dataset.type = type;
          if (weight) heading.dataset.weight = weight;
          grid.append(heading);
        }
      }
    }
  } else {
    // A div avoids the showcase's global main margin/padding/max-width rules.
    const grid = document.createElement('div');
    grid.style.cssText = 'display:grid;grid-template-columns:repeat(6,320px);grid-auto-rows:64px';
    for (const heading of document.querySelectorAll('#heading-closure-matrix > .astryx-heading')) {
      grid.append(heading.cloneNode(true));
    }
    host.append(grid);
    if (themed) {
      for (const level of [1, 3, 4, 5, 6]) {
        host.style.setProperty(`--text-heading-${level}-weight`, '650');
      }
      host.style.setProperty('--text-display-2-weight', '450');
      host.style.setProperty('--text-display-3-weight', '450');
      host.style.setProperty('--text-heading-2-size', '30px');
      host.style.setProperty('--text-heading-2-weight', '500');
      host.style.setProperty('--text-display-1-size', '46px');
      host.style.setProperty('--text-display-1-weight', '600');
      for (const [name, value] of [['normal', 450], ['medium', 550], ['semibold', 650], ['bold', 750]]) {
        host.style.setProperty('--font-weight-' + name, value);
      }
      const style = document.createElement('style');
      style.textContent = '#heading-closure-capture .astryx-heading[data-type="closure-hero"]' +
        '{font-size:31px;line-height:1.2}' +
        '#heading-closure-capture .astryx-heading[data-type="closure-hero"]:not([data-weight]){font-weight:500}';
      host.append(style);
    }
  }
  const root = host.shadowRoot ?? host;
  return [...root.querySelectorAll('[data-closure-case]')].map(e => ({
    key: e.dataset.closureCase, tag: e.tagName, type: e.dataset.type ?? null,
    weight: e.dataset.weight ?? null, text: e.textContent,
  }));
}

async function comparePixels(expectedPng, actualPng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = 'data:image/png;base64,' + png;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Capture dimensions differ');
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const background = expected.slice((width * height - 1) * 4);
  // Reject blank reference cells, not just a globally nonblank image.
  for (let row = 0; row < 25; row++) {
    for (let column = 0; column < 6; column++) {
      let painted = false;
      for (let y = row * 64; y < (row + 1) * 64 && !painted; y++) {
        for (let x = column * 320; x < (column + 1) * 320 && !painted; x++) {
          const offset = (y * width + x) * 4;
          painted = background.some((value, channel) => expected[offset + channel] !== value);
        }
      }
      if (!painted) return {blankReferenceCell: [row, column]};
    }
  }
  const index = expected.findIndex((value, i) => value !== actual[i]);
  return index < 0 ? null : {
    x: Math.floor(index / 4) % width, y: Math.floor(index / 4 / width),
    channel: index % 4, expected: expected[index], actual: actual[index],
  };
}

try {
  await page.send('Emulation.setDeviceMetricsOverride', {width: clip.width, height: clip.height, deviceScaleFactor: 1, mobile: false});
  await page.send('Page.navigate', {
    url: process.env.SHOWCASE_URL ?? process.env.HEADING_URL ?? 'http://127.0.0.1:8086',
  });
  await page.waitFor('document.querySelectorAll("#heading-closure-matrix > .astryx-heading").length === 150');
  assert.equal(await page.evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.ok(await page.evaluate(`document.fonts.load('400 42px Figtree').then(faces => faces.some(face => face.family === 'Figtree'))`));
  for (const scheme of ['light', 'dark']) {
    await page.send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value: scheme}]});
    for (const themed of [false, true]) {
      const capture = async html => {
        const metadata = await page.evaluate(`(${present})(${JSON.stringify(html)},${JSON.stringify(scheme)},${themed},${JSON.stringify(types)},${JSON.stringify(weights)})`);
        assert.equal(metadata.length, 150);
        await page.evaluate(`document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))`);
        const {data} = await page.send('Page.captureScreenshot', {format: 'png', clip, captureBeyondViewport: false});
        return {metadata, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.metadata, expected.metadata, 'every type/weight preserves each native h1–h6');
      const mismatch = await page.evaluate(`(${comparePixels})(${JSON.stringify(expected.data)},${JSON.stringify(actual.data)},${JSON.stringify(clip)})`);
      assert.equal(mismatch, null, `${scheme} themed=${themed}: pinned-source 150-cell RGBA comparison ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(page.errors, []);
  console.log('PASS Heading closure: 150 semantic cases and exact source-derived raster comparisons in light/dark, default/custom tokens');
} finally {
  await page.close();
}
