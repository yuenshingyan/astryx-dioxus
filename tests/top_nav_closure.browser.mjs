import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const referenceCss = readFileSync(new URL('./fixtures/top-nav-closure/container-reference.css', import.meta.url), 'utf8');

// Only TopNav-owned wrappers change. Descendant components are same-node
// controls: this comparison cannot certify their artwork or composite parity.
function mountCapture(selector, width, direction, reference, css) {
  document.getElementById('top-nav-closure-capture')?.remove();
  const nav = document.querySelector(selector).cloneNode(true);
  nav.removeAttribute('id');
  nav.style.cssText = `width:${width}px;max-width:100%`;
  nav.dir = direction;
  if (reference) {
    const wrappers = [nav, ...nav.querySelectorAll('[class^="astryx-top-nav__"]')];
    for (const node of wrappers) {
      const name = node.className;
      node.className = name === 'astryx-top-nav__end'
        ? (node.hasAttribute('data-balanced') ? 'pin-right' : 'pin-end')
        : name.startsWith('astryx-top-nav__') ? name.replace('astryx-top-nav__', 'pin-') : 'pin-top-nav';
    }
  }
  const stage = document.createElement('div');
  stage.id = 'top-nav-closure-capture';
  stage.style.cssText = `position:fixed;left:0;top:0;width:${width}px;height:240px;` +
    'z-index:2147483647;overflow:hidden;background:var(--color-background-surface);' +
    'color:var(--color-text-primary);font:400 16px/1.5 Figtree,sans-serif;';
  const style = document.createElement('style');
  style.textContent = css;
  stage.append(style, nav);
  document.body.append(stage);
  return [...nav.children].map(node => {
    const rect = node.getBoundingClientRect();
    return {x: rect.x, y: rect.y, width: rect.width, height: rect.height};
  });
}

async function comparePixels(expectedPng, actualPng, width) {
  async function decode(data) {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    if (image.width !== width || image.height !== 240) throw new Error('Unexpected capture dimensions');
    const canvas = new OffscreenCanvas(width, 240);
    const context = canvas.getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, 240).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const mismatch = expected.findIndex((value, index) => value !== actual[index]);
  return mismatch < 0 ? null : {x: Math.floor(mismatch / 4) % width,
    y: Math.floor(mismatch / 4 / width), channel: mismatch % 4,
    expected: expected[mismatch], actual: actual[mismatch]};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8229'});
  await waitFor("document.querySelector('#top-nav-centered-navigation nav') && getComputedStyle(document.querySelector('#main-navigation-preview')).display === 'flex'");
  await send('Emulation.setDeviceMetricsOverride', {width: 1000, height: 800, deviceScaleFactor: 1, mobile: false});
  await send('Page.bringToFront');
  await evaluate('document.fonts.ready');
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 999, y: 799});

  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme},
      {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    for (const direction of ['ltr', 'rtl']) {
      for (const [selector, widths] of [
        ['#main-navigation-preview', [600, 300]],
        ['#top-nav-centered-navigation nav', [720, 220]],
      ]) {
        for (const width of widths) {
          async function capture(reference) {
            const geometry = await evaluate(`(${mountCapture})(${JSON.stringify(selector)}, ${width},
              ${JSON.stringify(direction)}, ${reference}, ${JSON.stringify(referenceCss)})`);
            await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
            const {data} = await send('Page.captureScreenshot', {format: 'png',
              clip: {x: 0, y: 0, width, height: 240, scale: 1}});
            return {geometry, png: data};
          }
          const expected = await capture(true);
          const actual = await capture(false);
          const state = `${scheme} ${direction} ${selector} ${width}px`;
          assert.deepEqual(actual.geometry, expected.geometry, `${state}: source region bounds`);
          const mismatch = await evaluate(`(${comparePixels})(${JSON.stringify(expected.png)}, ${JSON.stringify(actual.png)}, ${width})`);
          assert.equal(mismatch, null, `${state}: source container raster differs at ${JSON.stringify(mismatch)}`);
        }
      }
    }
  }
  await evaluate("document.getElementById('top-nav-closure-capture').remove()");
  assert.deepEqual(exceptions, []);
  console.log('TopNav default/centered container: exact source-replay RGBA and region bounds, wide/wrapped, LTR/RTL, light/dark');
});
