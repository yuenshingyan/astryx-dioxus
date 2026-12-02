import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const clip = {x: 0, y: 0, width: 248, height: 256, scale: 1};

// Neutral surface (light 100/dark 15) and muted (light 95/dark 10), from
// packages/themes/neutral/src/{neutralTheme,neutralPalettes.generated}.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. No port tokens enter the oracle.
const palette = {
  light: {surface: '#ffffff', muted: '#f1f1f1'},
  dark: {surface: '#262626', muted: '#1b1b1b'},
};

function markers() {
  // Replace only the content to isolate Section paint and geometry from fonts.
  return '<div style="width:36px;height:12px;background:#fb946e"></div>' +
    '<div style="width:60px;height:8px;background:#8ad5b0"></div>';
}

function reference({surface, muted}) {
  // Plain CSS replay of the pinned SectionVariants recipe: spacing steps
  // 6/5/1 resolve to 24/20/4px at 16px; Transparent has an extra Stack.
  const stack = (gap, content) =>
    `<div style="display:flex;flex-direction:column;gap:${gap}px">${content}</div>`;
  const section = fill => `<div><div style="padding:20px;background:${fill}">` +
    `${stack(4, markers())}</div></div>`;
  return stack(24, section(surface) + section(muted) + stack(0, section('transparent')));
}

function prepareCapture(scheme, referenceHtml, markerHtml) {
  const host = document.createElement('div');
  host.id = 'section-capture-host';
  host.dataset.astryxTheme = 'neutral';
  host.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `box-sizing:border-box;width:248px;height:256px;padding:8px;overflow:hidden;` +
    `background:linear-gradient(to right,#627583 50%,#4f6774 50%);color-scheme:${scheme};direction:ltr;`;
  if (referenceHtml) {
    host.innerHTML = referenceHtml;
  } else {
    const variants = document.getElementById('section-variants').cloneNode(true);
    variants.removeAttribute('id');
    for (const surface of variants.querySelectorAll('.astryx-section')) {
      surface.firstElementChild.innerHTML = markerHtml;
    }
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
    [9, 9, colors.surface], [9, 80, '#627583'], [9, 97, colors.muted],
    [9, 185, '#627583'], [130, 185, '#4f6774'], [29, 205, '#fb946e'],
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

  for (const scheme of ['light', 'dark']) {
    const capture = async html => {
      await evaluate(`(${prepareCapture})(${JSON.stringify(scheme)},${JSON.stringify(html)},${JSON.stringify(markers())})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return data;
    };
    const expected = await capture(reference(palette[scheme]));
    const actual = await capture(null);
    const mismatch = await evaluate(`(${compareCaptures})(${JSON.stringify(expected)},${JSON.stringify(actual)},${clip.width},${clip.height},${JSON.stringify(palette[scheme])})`);
    assert.equal(mismatch, null, `${scheme} Section paint and spacing: ${JSON.stringify(mismatch)}`);
  }
  assert.equal(exceptions.length, 0);
  console.log('Section closure: fluid sizing, arbitrary child, and light/dark paint rasters match');
});
