import assert from 'node:assert/strict';

import {withTarget} from './card_metrics.mjs';

// Offline source replay, not port markup or port CSS. Lowered from Meta Astryx
// 476a3153417dbf75c565f7df05b0784e94ddd59e:
// Under packages/cli/assets/templates/blocks/components/LayoutFooter/:
// LayoutFooterActions.tsx (8d3bb631bf8027e43ab56fa0db6ea09b0f2a37b3),
// LayoutFooterActions.doc.mjs (47a9e53522ef323ddb82fb9030586dbc5957533e),
// LayoutFooterShowcase.tsx (53661461c19a603d18f0267444cc026f74a4bcb4), and
// LayoutFooterShowcase.doc.mjs (6d5958dd5bebf1048d876ef16cfea8064f86ed86).
// Lower only the resting declarations. Both captures use the same bundled
// Figtree face and 16:9 catalog frame. With no enclosing padding container,
// LayoutHeader and LayoutPanel resolve every inset to spacing step 4.
const replay = (hasSidebar) => `
<style>
  :host {
    background: light-dark(#fff, #262626);
    --divider: light-dark(#00000014, #ffffff1a);
  }
  * { box-sizing: border-box; }
  .center { display: flex; align-items: center; justify-content: center; width: 400px; max-width: 100%; }
  .preview { width: 100%; min-width: 0; aspect-ratio: 16 / 9; }
  .layout { width: 100%; height: 100%; }
  .column { display: flex; flex-direction: column; height: 100%; }
  .middle { display: flex; flex: 1; min-height: 0; }
  .content-slot { flex: 1; min-width: 0; min-height: 0; }
  .scroll { height: 100%; overflow: auto; padding: 1rem; }
  .muted-card { padding: .75rem; border-radius: .75rem; background: light-dark(#f1f1f1, #1b1b1b); }
  .header, .footer, .panel { flex-shrink: 0; }
  .header { border-block-end: 1px solid var(--divider); }
  .footer { border-block-start: 1px solid var(--divider); }
  .panel { width: 140px; padding: 1rem; overflow: auto; border-inline-end: 1px solid var(--divider); }
  .inset { padding: 1rem; }
  .actions { display: flex; justify-content: flex-end; gap: .5rem; }
  button {
    display: inline-flex; align-items: center; justify-content: center; gap: .5rem;
    min-width: 0; max-width: 100%; height: max(32px, 1lh);
    padding: .5rem .75rem; border: 0; border-radius: .625rem;
    font: 500 .875rem/1.4286 Figtree, sans-serif; white-space: nowrap;
  }
  .button-content {
    display: flex; flex: 1 1 auto; align-self: stretch; align-items: inherit;
    justify-content: inherit; gap: inherit; min-width: 0;
  }
  .label { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .secondary { background: light-dark(#0000000f, #ffffff1a); color: light-dark(#000, #fff); }
  .primary { background: light-dark(#1b1b1b, #f1f1f1); color: light-dark(#fff, #111); }
</style>
<div class="center"><div class="preview"><div class="layout"><div class="column">
  ${hasSidebar ? '<div class="header"><div class="inset"><div class="muted-card"></div></div></div>' : ''}
  <div class="middle">
    ${hasSidebar ? '<div class="panel"><div class="muted-card"></div></div>' : ''}
    <div class="content-slot"><div class="scroll"><div class="muted-card"></div></div></div>
  </div>
  <div class="footer"><div class="inset"><div class="actions">
    <button type="button" class="secondary"><span class="button-content"><span class="label">Cancel</span></span></button>
    <button type="button" class="primary"><span class="button-content"><span class="label">Save</span></span></button>
  </div></div></div>
</div></div></div></div>`;

const recipes = [
  {id: 'layout-footer-actions', name: 'LayoutFooter — Actions', reference: replay(false)},
  {id: 'layout-footer-showcase', name: 'LayoutFooterShowcase', reference: replay(true)},
];

function mountFrame(clip, scheme, direction, id, referenceHtml) {
  document.getElementById('layout-footer-capture')?.remove();
  const section = document.getElementById('layout-footer-examples');
  const stage = document.createElement('div');
  stage.id = 'layout-footer-capture';
  stage.dir = direction;
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;
    width:${clip.width}px;height:${clip.height}px;overflow:hidden;writing-mode:horizontal-tb;
    color-scheme:${scheme};font:400 14px/20px Figtree,sans-serif;`;
  if (referenceHtml === null) {
    stage.style.backgroundColor = 'var(--color-background-surface)';
    // Capture the mounted recipe, including its real Center and all Layout slots.
    stage.append(section.querySelector(`#${id}`).closest('.astryx-center').cloneNode(true));
  } else {
    // Shadow DOM prevents the showcase stylesheet from painting the replay.
    stage.attachShadow({mode: 'open'}).innerHTML = referenceHtml;
  }
  section.append(stage);
}

async function compareRasters(expectedPng, actualPng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Expected ${width}×${height} capture, got ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let paintedPixels = 0;
  let changedPixels = 0;
  let firstDifference = null;
  for (let i = 0; i < expected.length; i += 4) {
    if ([0, 1, 2, 3].some(channel => expected[i + channel] !== expected[channel])) paintedPixels++;
    if (![0, 1, 2, 3].some(channel => expected[i + channel] !== actual[i + channel])) continue;
    changedPixels++;
    firstDifference ??= {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: rgba(expected, i), actual: rgba(actual, i)};
  }
  return {paintedPixels, changedPixels, firstDifference};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1024, height: 768, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8125'});
  for (const {id} of recipes) {
    await waitFor(`(() => {
      const footer = document.getElementById('${id}');
      return footer?.querySelector('button:last-child')?.textContent.trim() === 'Save' && getComputedStyle(footer).flexShrink === '0';
    })()`);
  }
  await send('Page.bringToFront');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1000, y: 700});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.equal(await evaluate(`document.fonts.load('500 14px Figtree', 'Cancel Save').then(faces =>
    faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true, 'Figtree must load');

  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    for (const direction of ['ltr', 'rtl']) {
      for (const width of [400, 320]) {
        const clip = {x: 32, y: 32, width, height: width * 9 / 16, scale: 1};
        for (const {id, name, reference} of recipes) {
          const label = `${name}, ${scheme} ${direction} ${width}×${clip.height}`;
          async function capture(html) {
            const args = [clip, scheme, direction, id, html].map(value => JSON.stringify(value)).join(',');
            await evaluate(`(${mountFrame})(${args})`);
            await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
            const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
            return data;
          }
          const args = [await capture(reference), await capture(null), clip].map(value => JSON.stringify(value)).join(',');
          const diff = await evaluate(`(${compareRasters})(${args})`);
          assert.ok(diff.paintedPixels > width, `${label}: reference must paint more than the divider`);
          assert.equal(diff.changedPixels, 0, `${label}: first changed pixel ${JSON.stringify(diff.firstDifference)}`);
        }
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Both LayoutFooter recipes match their pinned-source replays in eight light/dark, LTR/RTL and width cases each');
});
