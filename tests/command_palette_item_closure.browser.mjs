import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/command-palette-item-closure/basic-reference.html', import.meta.url,
), 'utf8');
const clip = {x: 0, y: 0, width: 360, height: 180, scale: 1};
const basicList = '#command-palette-item-basic > [role=listbox]';

async function stageList({scheme, clip, reference, basicList}) {
  const id = 'command-palette-item-capture';
  document.getElementById(id)?.remove();
  const stage = document.createElement('div');
  stage.id = id;
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;direction:ltr;` +
    `color-scheme:${scheme};font-weight:400;line-height:normal;`;
  if (reference === null) {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.background = 'var(--color-background-surface)';
    stage.append(document.querySelector(basicList).cloneNode(true));
  } else {
    stage.style.background = 'light-dark(#fff, #262626)';
    stage.innerHTML = reference;
  }
  document.body.append(stage);
  window.scrollTo({left: 0, top: 0, behavior: 'instant'});
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const {width, height} = stage.lastElementChild.getBoundingClientRect();
  return {width, height, origin: [visualViewport.pageLeft, visualViewport.pageTop]};
}

async function firstPixelDifference(reference, actual, {width, height}) {
  async function decode(data) {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture size: ${image.width}×${image.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, observed] = await Promise.all([decode(reference), decode(actual)]);
  if (!expected.some((value, i) => i % 4 === 0 && value !== expected[0])) {
    throw new Error('Reference capture did not contain visible option paint');
  }
  const i = expected.findIndex((value, i) => value !== observed[i]);
  if (i === -1) return null;
  const pixel = Math.floor(i / 4);
  return {x: pixel % width, y: Math.floor(pixel / width), channel: i % 4,
    expected: expected[i], actual: observed[i]};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8166'});
  await send('Page.bringToFront');
  await waitFor(`document.readyState === 'complete' &&
    document.querySelectorAll(${JSON.stringify(`${basicList} > [role=option]`)}).length === 4`);
  // Keep pointer overlays out of these resting-state captures.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: clip.width + 32, y: 0});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.equal(await evaluate(`document.fonts.load('400 14px Figtree', 'New File Open Recent Save All Publish (disabled)')
    .then(faces => faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true);

  for (const scheme of ['light', 'dark']) {
    const capture = async html => {
      const settings = {scheme, clip, reference: html, basicList};
      const bounds = await evaluate(`(${stageList})(${JSON.stringify(settings)})`);
      assert.equal(bounds.width, clip.width, `${scheme}: list width`);
      assert.ok(bounds.height > 0 && bounds.height < clip.height, `${scheme}: list must fit without clipping`);
      assert.deepEqual(bounds.origin, [clip.x, clip.y], `${scheme}: capture origin`);
      const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
      return {bounds, data};
    };
    const expected = await capture(reference);
    const actual = await capture(null);
    assert.deepEqual(actual.bounds, expected.bounds, `${scheme}: list bounds`);
    const difference = await evaluate(
      `(${firstPixelDifference})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`,
    );
    assert.equal(difference, null, `${scheme}: Basic source-replay raster ${JSON.stringify(difference)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteItem — Basic: Neutral light/dark resting rasters match the pinned source replay');
});
