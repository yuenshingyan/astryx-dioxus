import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/command-palette-empty-closure/reference.html', import.meta.url,
), 'utf8');
const stageId = 'command-palette-empty-capture';
const clip = {x: 0, y: 0, width: 320, height: 128, scale: 1};
const section = "document.getElementById('command-palette-empty-examples')";
const surfaces = `${section}?.querySelectorAll('.astryx-command-palette-list > .astryx-command-palette-empty')`;
const basic = 'No commands available. Add a command to get started.';
const search = 'No commands match your search.';

function present({stageId, clip, scheme, name, reference, portNode}) {
  document.getElementById(stageId)?.remove();
  const stage = document.createElement('div');
  stage.id = stageId;
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;display:block;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;direction:ltr;` +
    `color-scheme:${scheme};font-weight:400;`;

  if (reference !== null) {
    stage.style.background = 'light-dark(#ffffff, #262626)';
    stage.innerHTML = reference;
    stage.append(stage.querySelector(`template[data-case="${name}"]`).content.cloneNode(true));
  } else {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.background = 'var(--color-background-surface)';
    const copy = portNode.cloneNode(true);
    copy.removeAttribute('id');
    if (name === 'basic-pinned') {
      // Normalize only the clone's caller copy for the literal upstream recipe.
      // The separate basic-guidance case captures the unmodified message.
      copy.firstElementChild.textContent = 'No commands available';
    }
    stage.append(copy);
  }
  document.body.append(stage);
  // Editing can scroll the input into view despite focus({preventScroll: true}).
  // The stage is viewport-fixed, but CDP's screenshot clip starts at the page origin.
  window.scrollTo({top: 0, left: 0, behavior: 'instant'});
  const {width, height} = stage.lastElementChild.getBoundingClientRect();
  return [width, height];
}

async function comparePixels(expectedPng, actualPng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture dimensions: ${image.width}×${image.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }

  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const background = expected[0];
  // A blank reference (or a stage clipped above the text) must not pass.
  const painted = expected.some((value, i) => i % 4 === 0 && value !== background);
  if (!painted) return {missingReferencePaint: true};
  const index = expected.findIndex((value, i) => value !== actual[i]);
  if (index === -1) return null;
  const pixel = Math.floor(index / 4);
  return {
    x: pixel % width, y: Math.floor(pixel / width), channel: index % 4,
    expected: expected[index], actual: actual[index],
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8162'});
  await send('Page.bringToFront');
  await waitFor(`${surfaces}?.length === 2 && document.readyState === 'complete'`);
  assert.deepEqual(await evaluate(`[...${surfaces}].map(node => node.textContent)`), [
    basic, 'No commands available yet',
  ]);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.equal(await evaluate(`document.fonts.load('400 12px Figtree', 'No commands available')
    .then(faces => faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true);

  async function compareCase(name, index) {
    for (const scheme of ['light', 'dark']) {
      const capture = async html => {
        const settings = {stageId, clip, scheme, name, reference: html};
        const size = await evaluate(`(${present})({ ...${JSON.stringify(settings)}, portNode: ${surfaces}[${index}] })`);
        const origin = await evaluate(`new Promise(resolve => requestAnimationFrame(() =>
          requestAnimationFrame(() => resolve([visualViewport.pageLeft, visualViewport.pageTop]))))`);
        assert.deepEqual(origin, [clip.x, clip.y], `${name} / ${scheme}: screenshot clip origin`);
        const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
        return {size, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.size, expected.size, `${name} / ${scheme}: surface dimensions`);
      const mismatch = await evaluate(
        `(${comparePixels})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`,
      );
      assert.equal(mismatch, null, `${name} / ${scheme}: pinned-source raster ${JSON.stringify(mismatch)}`);
    }
    await evaluate(`document.getElementById(${JSON.stringify(stageId)}).remove()`);
  }

  await compareCase('basic-pinned', 0);
  await compareCase('basic-guidance', 0);
  await compareCase('showcase', 1);

  const field = `${section}.querySelector('[role=combobox]')`;
  await evaluate(`${field}.focus({preventScroll: true})`);
  await waitFor(`document.activeElement === ${field} && document.hasFocus()`);
  await send('Input.insertText', {text: 'missing'});
  await waitFor(`${surfaces}[0]?.textContent === ${JSON.stringify(search)}`);
  await evaluate(`${field}.blur()`);
  await compareCase('search', 0);

  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteEmpty: Bootstrap examples and no-match surface match the Neutral light/dark source-replay rasters');
});
