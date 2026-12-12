import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/nav-icon-closure/neutral-reference.html', import.meta.url,
), 'utf8');
const rows = ['nav-icon-basic', 'nav-icon-showcase'];
const clip = {x: 0, y: 0, width: 144, height: 96, scale: 1};

function present({width, height}, scheme, ids, referenceHtml) {
  const stage = document.createElement('div');
  stage.id = 'nav-icon-capture';
  // This framing is not part of either named recipe. Leave the rows' own
  // layout untouched, and give both captures the same integer pixel origin.
  stage.style.cssText = `position:fixed;top:0;left:0;z-index:2147483647;` +
    `display:flex;flex-direction:column;gap:16px;padding:8px;box-sizing:border-box;` +
    `width:${width}px;height:${height}px;overflow:hidden;direction:ltr;color-scheme:${scheme};`;
  if (referenceHtml !== null) {
    // Keep the pinned-source replay independent of the Dioxus styles/tokens.
    const shadow = stage.attachShadow({mode: 'open'});
    shadow.innerHTML = referenceHtml;
    for (const glyph of shadow.querySelectorAll('[data-icon]')) {
      glyph.append(shadow.getElementById(glyph.dataset.icon).content.cloneNode(true));
    }
  } else {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.backgroundColor = 'var(--color-background-surface)';
    for (const id of ids) {
      const row = document.getElementById(id).cloneNode(true);
      row.removeAttribute('id');
      stage.append(row);
    }
  }
  document.getElementById(stage.id)?.remove();
  document.body.append(stage);
}

async function compareCaptures(referencePng, showcasePng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture dimensions: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }

  const [expected, actual] = await Promise.all([decode(referencePng), decode(showcasePng)]);
  const offset = (x, y) => (y * width + x) * 4;
  const pixel = (data, x, y) => Array.from(data.subarray(offset(x, y), offset(x, y) + 4));
  const surface = expected[0];
  // Require a circle and contrasting SVG paint in every reference slot; an
  // empty, clipped or solid-color reference must not pass a comparison.
  for (const [x, y] of [[8, 8], [56, 8], [8, 56], [56, 56], [104, 56]]) {
    const accent = expected[offset(x + 16, y + 2)];
    if (accent === surface || expected[offset(x, y)] !== surface) {
      throw new Error(`Missing reference circle at (${x}, ${y})`);
    }
    let painted = false;
    for (let dy = 7; dy < 25 && !painted; dy++) {
      for (let dx = 7; dx < 25 && !painted; dx++) {
        const red = expected[offset(x + dx, y + dy)];
        painted = red !== accent && red !== surface;
      }
    }
    if (!painted) throw new Error(`Missing reference glyph at (${x}, ${y})`);
  }

  const index = expected.findIndex((value, i) => value !== actual[i]);
  if (index === -1) return null;
  const x = Math.floor(index / 4) % width;
  const y = Math.floor(index / 4 / width);
  return {x, y, expected: pixel(expected, x, y), actual: pixel(actual, x, y)};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8150'});
  await waitFor(`document.querySelector('#nav-icon-showcase')?.children.length === 3 &&
    getComputedStyle(document.querySelector('#nav-icon-showcase')).display === 'flex'`);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value: scheme}]});
    const capture = async html => {
      await evaluate(`(${present})(${JSON.stringify(clip)}, ${JSON.stringify(scheme)},
        ${JSON.stringify(rows)}, ${JSON.stringify(html)})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return data;
    };
    const expected = await capture(reference);
    const actual = await capture(null);
    const mismatch = await evaluate(`(${compareCaptures})(${JSON.stringify(expected)},
      ${JSON.stringify(actual)}, ${JSON.stringify(clip)})`);
    assert.equal(mismatch, null, `Neutral ${scheme} raster differs from the pin: ${JSON.stringify(mismatch)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('NavIcon Basic and Showcase match the pinned-source replay in Neutral light and dark');
});
