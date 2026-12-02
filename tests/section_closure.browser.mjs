import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const clip = {x: 0, y: 0, width: 320, height: 320, scale: 1};

// Neutral surface, muted, and primary/secondary text colors from
// packages/themes/neutral/src/{neutralTheme,neutralPalettes.generated}.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. The reference uses no port tokens.
const palette = {
  light: {surface: '#ffffff', muted: '#f1f1f1', primary: '#000000', secondary: '#474747'},
  dark: {surface: '#262626', muted: '#1b1b1b', primary: '#ffffff', secondary: '#9e9e9e'},
};

function reference({surface, muted, primary, secondary}) {
  // Replay the pinned CLI SectionVariants.tsx template in plain HTML/CSS.
  // tokens.stylex.ts: 6/5/1 steps resolve to 24/20/4px at a 16px root.
  // Neutral's expandTypeScale({base: 14, ratio: 1.2}) yields 14/12px type
  // and 1.4286/1.6667 leading; the template sets body weight to bold.
  const stack = (gap, content) =>
    `<div style="display:flex;flex-direction:column;gap:${gap}px">${content}</div>`;
  const section = (fill, title, description) => {
    const copy = `<span style="font:700 14px/1.4286 Figtree;color:${primary}">${title}</span>` +
      `<span style="font:400 12px/1.6667 Figtree;color:${secondary}">${description}</span>`;
    return `<div><div style="padding:20px;background:${fill}">${stack(4, copy)}</div></div>`;
  };
  return stack(24,
    section(surface, 'Section', 'White background.') +
    section(muted, 'Wash', 'Gray background.') +
    stack(0, section('transparent', 'Transparent', 'No background, shows the color behind it.')));
}

function prepareCapture(scheme, referenceHtml, {width, height}) {
  const host = document.createElement('div');
  host.id = 'section-capture-host';
  host.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `box-sizing:border-box;width:${width}px;height:${height}px;padding:8px;overflow:hidden;` +
    `background:linear-gradient(to right,#627583 50%,#4f6774 50%);color-scheme:${scheme};direction:ltr;`;
  if (referenceHtml) {
    host.innerHTML = referenceHtml;
  } else {
    host.dataset.astryxTheme = 'neutral';
    const variants = document.getElementById('section-variants').cloneNode(true);
    variants.removeAttribute('id');
    host.append(variants);
  }
  document.getElementById(host.id)?.remove();
  document.body.append(host);
}

async function compareCaptures(expectedPng, actualPng, width, height, colors) {
  async function pixels(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture dimensions ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([pixels(expectedPng), pixels(actualPng)]);
  const pixel = (data, x, y) => Array.from(data.slice((y * width + x) * 4, (y * width + x) * 4 + 4));
  // A blank, clipped or stale surface must not count as a matching reference.
  for (const [x, y, hex] of [
    [9, 9, colors.surface], [9, 94, '#627583'], [9, 117, colors.muted],
    [9, 225, '#627583'], [161, 225, '#4f6774'],
  ]) {
    const rgba = [...hex.slice(1).match(/../g).map(channel => parseInt(channel, 16)), 255];
    const sample = pixel(expected, x, y);
    if (sample.some((value, channel) => value !== rgba[channel])) {
      return {referenceSample: {x, y, expected: rgba, actual: sample}};
    }
  }
  for (let i = 0; i < expected.length; i += 4) {
    if (expected.subarray(i, i + 4).some((value, channel) => value !== actual[i + channel])) {
      const x = (i / 4) % width;
      const y = Math.floor(i / 4 / width);
      return {x, y, expected: pixel(expected, x, y), actual: pixel(actual, x, y)};
    }
  }
  return null;
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8118'});
  await waitFor('!!document.querySelector("#section-variants .astryx-section[data-variant=transparent]")');

  const measure = await evaluate(`(() => {
    const host = document.getElementById('section-fluid-size-host');
    const wrapper = document.getElementById('section-fluid-size');
    const child = wrapper.querySelector(':scope > .astryx-section > output');
    const sizes = [[480, 256], [340, 256], [240, 128], [240, 256]].map(([width, height]) => {
      host.style.width = width + 'px';
      host.style.height = height + 'px';
      const box = wrapper.getBoundingClientRect();
      return [box.width, box.height];
    });
    return {sizes, child: child?.textContent};
  })()`);
  assert.deepEqual(measure, {
    sizes: [[320, 112], [306, 112], [208, 80], [208, 112]],
    child: 'Section dimensions are set by the caller.',
  }, 'CSS width/height recalculate, maxWidth/minHeight clamp independently, and caller output stays nested');

  // Both rasters use the showcase's local Figtree asset, never a network font
  // or a fallback captured while the face is still loading.
  const figtreeLoaded = await evaluate(`Promise.all([
    document.fonts.load('700 14px Figtree'),
    document.fonts.load('400 12px Figtree'),
  ]).then(faces => faces.every(matches => matches.some(face => face.status === 'loaded')))`);
  assert.equal(figtreeLoaded, true, 'both Figtree weights must load for the variant comparison');

  for (const scheme of ['light', 'dark']) {
    const capture = async html => {
      await evaluate(`(${prepareCapture})(${JSON.stringify(scheme)},${JSON.stringify(html)},${JSON.stringify(clip)})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return data;
    };
    const expected = await capture(reference(palette[scheme]));
    const actual = await capture(null);
    const mismatch = await evaluate(`(${compareCaptures})(${JSON.stringify(expected)},${JSON.stringify(actual)},${clip.width},${clip.height},${JSON.stringify(palette[scheme])})`);
    assert.equal(mismatch, null, `${scheme} SectionVariants raster: ${JSON.stringify(mismatch)}`);
  }
  assert.equal(exceptions.length, 0);
  console.log('Section closure: fluid sizing, arbitrary child, and light/dark SectionVariants rasters match');
});
