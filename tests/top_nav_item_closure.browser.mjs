import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const demos = [
  {name: 'Basic', id: 'top-nav-item-basic', fixture: 'basic-reference.html', theme: 'astryx', width: 480},
  {name: 'Showcase', id: 'top-nav-item-showcase', fixture: 'showcase-reference.html', theme: 'core', width: 600},
];

function mountCapture(referenceHtml, scheme, {width, height}, {id, theme}) {
  document.getElementById('top-nav-item-capture')?.remove();
  const stage = document.createElement('div');
  stage.id = 'top-nav-item-capture';
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `width:${width}px;height:${height}px;overflow:hidden;direction:ltr;color-scheme:${scheme};` +
    'font:400 16px/1.5 Figtree, sans-serif;';
  if (referenceHtml !== null) {
    stage.style.backgroundColor = 'light-dark(#fff, #1f1f22)';
    if (theme === 'core') {
      stage.style.color = 'light-dark(#0a1317, #dfe2e5)';
      stage.style.fontFamily = '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif';
    }
    stage.attachShadow({mode: 'open'}).innerHTML = referenceHtml;
  } else {
    stage.dataset.astryxTheme = theme;
    stage.style.backgroundColor = 'var(--color-background-surface)';
    stage.style.color = 'var(--color-text-primary)';
    if (theme === 'core') stage.style.fontFamily = 'var(--font-family-body)';
    // Keep the actual showcase DOM and document styles, unlike the isolated
    // reference. Only the surrounding page/section chrome is excluded.
    stage.append(document.querySelector(`#${id} nav`).cloneNode(true));
  }
  document.body.append(stage);
}

async function compareFrames(referencePng, portPng, {width, height}, fills) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture size: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(referencePng), decode(portPng)]);
  const pixel = (x, y) => Array.from(expected.subarray((y * width + x) * 4, (y * width + x) * 4 + 4));
  // Allow one 8-bit RGB step for the port's hex alpha vs. the pin's decimal
  // alpha. No positional, alpha-channel, or percentage-of-image tolerance.
  const mismatch = expected.findIndex((value, i) => Math.abs(value - actual[i]) > (i % 4 === 3 ? 0 : 1));
  return {
    surface: pixel(width - 1, height - 1),
    fills: fills.map(({x, y}) => pixel(Math.floor(x), Math.floor(y))),
    mismatch: mismatch < 0 ? null : {
      x: Math.floor(mismatch / 4) % width, y: Math.floor(mismatch / 4 / width),
      channel: mismatch % 4, expected: expected[mismatch], actual: actual[mismatch],
    },
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8219'});
  await waitFor(`document.querySelectorAll('#top-nav-item-showcase .astryx-top-nav__start > a').length === 4 &&
    getComputedStyle(document.querySelector('#top-nav-item-showcase nav')).display === 'flex'`);
  await send('Page.bringToFront');
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.deepEqual(await evaluate(`Promise.all([500, 600].map(async weight => {
    const faces = await document.fonts.load(weight + ' 14px Figtree', 'App Dashboard Projects Reports');
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  }))`), [true, true], 'bundled Figtree must load');

  for (const demo of demos) await compareDemo(demo, {send, evaluate, waitFor});
  assert.deepEqual(exceptions, []);
});

async function compareDemo(demo, {send, evaluate, waitFor}) {
  const reference = readFileSync(new URL(`./fixtures/top-nav-item-closure/${demo.fixture}`, import.meta.url), 'utf8');
  const clip = {x: 0, y: 0, width: demo.width, height: 64, scale: 1};
  const stage = 'document.getElementById("top-nav-item-capture")';
  const links = `(${stage}.shadowRoot ?? ${stage}).querySelectorAll('nav a')`;
  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    async function capture(html, hoverIndex) {
      await evaluate(`(${mountCapture})(${JSON.stringify(html)}, ${JSON.stringify(scheme)},
        ${JSON.stringify(clip)}, ${JSON.stringify(demo)})`);
      const {points, fills} = await evaluate(`(() => {
        const boxes = Array.from(${links}, link => link.getBoundingClientRect());
        return {
          points: boxes.map(box => ({x: box.left + box.width / 2, y: box.top + box.height / 2})),
          fills: boxes.map(box => ({x: box.left + box.width / 2, y: box.top + 2})),
        };
      })()`);
      const point = hoverIndex === null ? {x: clip.width - 1, y: clip.height - 1} : points[hoverIndex];
      await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
      await waitFor(`Array.from(${links}).findIndex(link => link.matches(':hover')) === ${hoverIndex ?? -1}`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      return {png: data, fills};
    }

    let baseline;
    for (const [state, hoverIndex] of [['rest', null], ['Projects hover', 1], ['Dashboard hover', 0]]) {
      const expected = await capture(reference, hoverIndex);
      const actual = await capture(null, hoverIndex);
      const result = await evaluate(`(${compareFrames})(${JSON.stringify(expected.png)}, ${JSON.stringify(actual.png)},
        ${JSON.stringify(clip)}, ${JSON.stringify(expected.fills)})`);
      assert.equal(result.mismatch, null, `${scheme} ${demo.name} (${state}) differs at ${JSON.stringify(result.mismatch)}`);
      const [dashboard, projects, reports, archived] = result.fills;
      assert.notDeepEqual(dashboard, result.surface, 'reference selected fill must be visible');
      assert.deepEqual(reports, result.surface, 'ordinary Reports must not paint a fill');
      if (archived) assert.deepEqual(archived, result.surface, 'disabled Archived must not paint a fill');
      if (hoverIndex === null) baseline = dashboard;
      assert.deepEqual(dashboard, baseline, 'reference selected paint is retained on hover');
      if (hoverIndex === 1) {
        assert.notDeepEqual(projects, result.surface, 'reference hover fill must be visible');
      } else {
        assert.deepEqual(projects, result.surface, 'reference Projects is unfilled at rest');
      }
    }
  }
  console.log(`TopNavItem ${demo.name}: source replay and Rust rasters agree at rest and on ordinary/selected hover in light and dark`);
}
