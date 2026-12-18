import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/command-palette-group-closure/reference.html', import.meta.url,
), 'utf8');
assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL must identify the compiled showcase');
const clip = {x: 0, y: 0, width: 320, height: 360, scale: 1};

function present({example, scheme, clip, reference}) {
  document.getElementById('command-palette-group-capture')?.remove();
  const stage = document.createElement('div');
  stage.id = 'command-palette-group-capture';
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;display:block;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;direction:ltr;` +
    `color-scheme:${scheme};font-weight:400;line-height:normal;`;
  if (reference !== null) {
    stage.style.background = 'light-dark(#fff, #262626)';
    stage.innerHTML = reference;
    stage.append(stage.querySelector(`template[data-example="${example === 'data' ? 'composed' : example}"]`).content.cloneNode(true));
  } else {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.background = 'var(--color-background-surface)';
    const list = document.querySelector(example === 'data'
      ? '#command-palette-group-data .astryx-command-palette-list'
      : `#command-palette-group-${example} > .astryx-command-palette-list`);
    stage.append(list.cloneNode(true));
  }
  document.body.append(stage);
  window.scrollTo({left: 0, top: 0, behavior: 'instant'});
  const {width, height} = stage.lastElementChild.getBoundingClientRect();
  return [width, height];
}

async function comparePixels(reference, actual, {width, height}) {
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
  const background = expected[0];
  if (!expected.some((value, i) => i % 4 === 0 && value !== background)) {
    return {missingReferencePaint: true};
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
  await send('Page.navigate', {url: process.env.SHOWCASE_URL});
  await send('Page.bringToFront');
  await waitFor(`document.querySelectorAll(':is(#command-palette-group-basic, #command-palette-group-composed) [role=option]').length === 10
    && document.querySelectorAll('#command-palette-group-data [role=option]').length === 6
    && document.readyState === 'complete'`);
  // Keep hover overlays out of both captures.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: clip.width + 32, y: 0});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  for (const size of [12, 14]) {
    assert.equal(await evaluate(`document.fonts.load('400 ${size}px Figtree', 'Go to Home')
      .then(faces => faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true);
  }

  for (const example of ['basic', 'composed', 'data']) {
    for (const scheme of ['light', 'dark']) {
      const name = `${example} / ${scheme}`;
      const capture = async html => {
        const settings = {example, scheme, clip, reference: html};
        const size = await evaluate(`(${present})(${JSON.stringify(settings)})`);
        assert.ok(size[0] === clip.width && size[1] > 0 && size[1] < clip.height,
          `${name}: list must fit capture clip (${size.join('×')})`);
        const origin = await evaluate(`new Promise(resolve => requestAnimationFrame(() =>
          requestAnimationFrame(() => resolve([visualViewport.pageLeft, visualViewport.pageTop]))))`);
        assert.deepEqual(origin, [clip.x, clip.y], `${name}: capture origin`);
        const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
        return {size, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.size, expected.size, `${name}: list dimensions`);
      const mismatch = await evaluate(
        `(${comparePixels})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`,
      );
      assert.equal(mismatch, null, `${name}: pinned-source raster ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteGroup: Basic, composed and actual source-backed data lists match exact light/dark source-replay rasters (not independently executed React paint)');
});
