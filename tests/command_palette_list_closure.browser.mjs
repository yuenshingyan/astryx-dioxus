import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/command-palette-list-closure/reference.html', import.meta.url,
), 'utf8');
const clip = {x: 0, y: 0, width: 360, height: 184, scale: 1};

async function present({example, scheme, scroll, clip, reference}) {
  const id = 'command-palette-list-capture';
  document.getElementById(id)?.remove();
  const stage = document.createElement('div');
  stage.id = id;
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;direction:ltr;` +
    `color-scheme:${scheme};font-weight:400;line-height:normal;`;
  if (reference !== null) {
    stage.style.background = 'light-dark(#fff, #262626)';
    stage.innerHTML = reference;
    stage.append(stage.querySelector(`template[data-example="${example}"]`).content.cloneNode(true));
  } else {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.background = 'var(--color-background-surface)';
    const list = document.getElementById(`command-list-${example}`).cloneNode(true);
    list.removeAttribute('id');
    stage.append(list);
  }
  document.body.append(stage);
  const list = stage.lastElementChild;
  list.scrollTo({top: scroll === 'bottom' ? list.scrollHeight : 0, behavior: 'instant'});
  window.scrollTo({left: 0, top: 0, behavior: 'instant'});
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const {width, height} = list.getBoundingClientRect();
  return {
    size: [width, height],
    origin: [visualViewport.pageLeft, visualViewport.pageTop],
    scrollTop: list.scrollTop,
    scrollRange: list.scrollHeight - list.clientHeight,
  };
}

async function firstPixelDifference(reference, actual, {width, height}) {
  async function decode(data) {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected raster dimensions: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, observed] = await Promise.all([decode(reference), decode(actual)]);
  if (!expected.some((value, i) => i % 4 === 0 && value !== expected[0])) {
    throw new Error('Reference capture did not contain visible list paint');
  }
  const index = expected.findIndex((value, i) => value !== observed[i]);
  if (index === -1) return null;
  const pixel = Math.floor(index / 4);
  return {x: pixel % width, y: Math.floor(pixel / width), channel: index % 4,
    expected: expected[index], actual: observed[index]};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8165'});
  await send('Page.bringToFront');
  await waitFor(`document.querySelectorAll('#command-list-basic [role=option]').length === 4 &&
    document.querySelectorAll('#command-list-grouped [role=option]').length === 6 &&
    document.readyState === 'complete'`);
  // Compare resting paint, with the pointer outside the list and no toast open.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: clip.width + 32, y: 0});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  for (const size of [12, 14]) {
    assert.equal(await evaluate(`document.fonts.load('400 ${size}px Figtree', 'Search Files')
      .then(faces => faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true);
  }
  const cases = [['basic', 'top'], ['grouped', 'top'], ['grouped', 'bottom']];
  for (const scheme of ['light', 'dark']) {
    for (const [example, scroll] of cases) {
      const name = `${example} / ${scheme} / ${scroll}`;
      const capture = async html => {
        const settings = {example, scheme, scroll, clip, reference: html};
        const metrics = await evaluate(`(${present})(${JSON.stringify(settings)})`);
        const {size, scrollRange, scrollTop, origin} = metrics;
        assert.ok(size[0] === clip.width && size[1] > 0 && size[1] < clip.height,
          `${name}: list must fit the clip (${size.join('×')})`);
        assert.deepEqual(origin, [clip.x, clip.y], `${name}: capture origin`);
        assert.equal(scrollRange > 0, example === 'grouped', `${name}: scrollability`);
        assert.equal(scrollTop, scroll === 'bottom' ? scrollRange : 0, `${name}: scroll offset`);
        const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
        return {metrics, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.metrics, expected.metrics, `${name}: list dimensions and scroll geometry`);
      const mismatch = await evaluate(
        `(${firstPixelDifference})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`,
      );
      assert.equal(mismatch, null, `${name}: pinned-source pixels ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteList: flat states and grouped scroll endpoints match the light/dark source-replay rasters');
});
