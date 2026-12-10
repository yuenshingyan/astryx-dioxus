import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Offline reference: svgProps + defaultIcons.search, expanded without port code,
// from meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e/
// packages/core/src/Icon/defaultIcons.tsx. IconSize.stylex.ts supplies the rem scale.
const pinnedSearch = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
  fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"
  stroke-linejoin="round" width="1em" height="1em" aria-hidden="true">
  <circle cx="11" cy="11" r="8"/><path d="M21 21l-4.35-4.35"/>
</svg>`;

async function comparePixels(expected, actual) {
  async function decode(data) {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const {width, height} = image;
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    image.close();
    return {width, height, pixels: context.getImageData(0, 0, width, height).data};
  }
  const reference = await decode(expected);
  const port = await decode(actual);
  return {
    painted: reference.pixels.some((value, index) => value !== reference.pixels[index % 4]),
    matches: reference.width === port.width && reference.height === port.height
      && reference.pixels.every((value, index) => value === port.pixels[index]),
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8150'});
  await waitFor(`document.querySelectorAll('#IconSizes .astryx-icon svg').length === 4`);
  const clip = {x: 16, y: 16, width: 48, height: 48, scale: 1};
  const originalRootStyle = await evaluate('document.documentElement.getAttribute("style")');

  async function capture(size, rem, rootSize, isReference) {
    const dimensions = await evaluate(`(() => {
      const frame = document.createElement('div');
      frame.id = 'icon-closure-raster-frame';
      Object.assign(frame.style, {
        position: 'fixed', top: '16px', left: '16px', zIndex: '2147483647',
        width: '48px', height: '48px', display: 'grid', placeItems: 'center',
        background: 'white', color: 'rgb(12, 34, 56)',
      });
      if (${isReference}) {
        // Shadow isolation prevents the port's SVG rules from styling the reference.
        frame.attachShadow({mode: 'open'}).innerHTML = ${JSON.stringify(pinnedSearch)};
        frame.style.fontSize = '${rootSize * rem}px';
      } else {
        frame.append(document.querySelector('#IconSizes [data-size="${size}"]').cloneNode(true));
      }
      document.body.append(frame);
      const icon = ${isReference} ? frame.shadowRoot.querySelector('svg') : frame.firstElementChild;
      const glyph = ${isReference} ? icon : icon.querySelector('svg');
      return [icon, glyph].flatMap(element => {
        const {width, height} = element.getBoundingClientRect();
        return [width, height];
      });
    })()`);
    try {
      assert.deepEqual(dimensions, Array(4).fill(rootSize * rem), `${size}, root ${rootSize}`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      return (await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip})).data;
    } finally {
      await evaluate(`document.querySelector('#icon-closure-raster-frame').remove()`);
    }
  }

  try {
    for (const rootSize of [16, 20]) {
      await evaluate(`document.documentElement.style.fontSize = '${rootSize}px'`);
      for (const [size, rem] of [['xsm', 0.75], ['sm', 1], ['md', 1.25], ['lg', 1.5]]) {
        const reference = await capture(size, rem, rootSize, true);
        const actual = await capture(size, rem, rootSize, false);
        const result = await evaluate(`(${comparePixels})(${JSON.stringify(reference)}, ${JSON.stringify(actual)})`);
        assert.ok(result.painted, `${size}, root ${rootSize}: reference is blank`);
        assert.ok(result.matches, `${size}, root ${rootSize}: RGBA pixels differ from pinned search`);
      }
    }
  } finally {
    await evaluate(originalRootStyle === null
      ? 'document.documentElement.removeAttribute("style")'
      : `document.documentElement.setAttribute('style', ${JSON.stringify(originalRootStyle)})`);
  }
  // Observe the callback on the live Dioxus fixture, not an SVG lookup made
  // by the test in place of the callback. Only the callback writes this marker.
  const svgObserved = `(() => {
    const target = document.querySelector('#icon-ref-target');
    const svg = target?.querySelector('svg');
    return svg?.getAttribute('data-icon-ref-reached') === 'true'
      && !target.querySelector('.astryx-icon').hasAttribute('data-icon-ref-reached')
      && document.querySelector('#icon-ref-observation').textContent === 'svg:http://www.w3.org/2000/svg';
  })()`;
  await waitFor(svgObserved);
  await evaluate(`window.__iconClosurePreviousSvg = document.querySelector('#icon-ref-target svg')`);
  await evaluate(`document.querySelector('#icon-ref-direct').click()`);
  await waitFor(`(${svgObserved}) && !window.__iconClosurePreviousSvg.isConnected`);
  assert.equal(await evaluate(`window.__iconClosurePreviousSvg.isConnected`), false);
  assert.equal(await evaluate(`document.querySelector('#icon-ref-target svg') === window.__iconClosurePreviousSvg`), false);
  assert.deepEqual(await evaluate(`(() => {
    const icon = document.querySelector('#icon-ref-target .astryx-icon');
    const style = getComputedStyle(icon);
    return [icon.classList.contains('icon-ref-custom'), style.width, style.height, style.color, style.opacity];
  })()`), [true, '16px', '16px', 'rgb(12, 34, 56)', '0.75']);

  await evaluate(`document.querySelector('#icon-ref-text').click()`);
  await waitFor(`document.querySelector('#icon-ref-observation').textContent === 'null'
    && document.querySelector('#icon-ref-target svg') === null`);
  assert.equal(await evaluate(`document.querySelector('#icon-ref-target').textContent.includes('Glyph without SVG')`), true);
  await evaluate(`document.querySelector('#icon-ref-direct').click()`);
  await waitFor(svgObserved);
  await evaluate(`window.__iconClosurePreviousSvg = document.querySelector('#icon-ref-target svg')`);
  await evaluate(`document.querySelector('#icon-ref-hide').click()`);
  await waitFor(`document.querySelector('#icon-ref-observation').textContent === 'null'
    && document.querySelector('#icon-ref-target .astryx-icon') === null`);
  assert.equal(await evaluate(`window.__iconClosurePreviousSvg.isConnected`), false);
  await evaluate(`delete window.__iconClosurePreviousSvg`);
  assert.deepEqual(exceptions, []);
  console.log('Icon closure: pinned search RGBA captures; live SVG refs on named/direct mount, replacement, no SVG and detach; composed styles');
});
