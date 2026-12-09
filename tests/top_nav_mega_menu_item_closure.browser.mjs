import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const fixture = name => readFileSync(new URL(`./fixtures/top-nav-mega-menu-item-closure/${name}`, import.meta.url), 'utf8');
const css = fixture('reference.css');
const demos = [
  {name: 'Basic', selector: '#mega-item-basic .astryx-top-nav-mega-menu-item', reference: fixture('basic-reference.html')},
  {name: 'Showcase', selector: '#mega-item-showcase .astryx-top-nav-mega-menu-item', reference: fixture('showcase-reference.html')},
  {name: 'Drawer', selector: '#mega-item-drawer .astryx-top-nav-mega-menu-item', reference: fixture('basic-reference.html').replace('class="grid"', 'class="drawer"')},
];

function mount(reference, css, selector, scheme, drawer) {
  document.getElementById('mega-item-capture')?.remove();
  const stage = document.createElement('div');
  stage.id = 'mega-item-capture';
  stage.className = 'astryx-theme';
  stage.dataset.astryxTheme = 'core';
  stage.style.cssText = `display:block;position:fixed;inset:0 auto auto 0;z-index:2147483647;width:600px;height:240px;` +
    `box-sizing:border-box;padding:8px;overflow:hidden;direction:ltr;color-scheme:${scheme};` +
    'background:light-dark(#fff,#1f1f22);color:light-dark(#0a1317,#dfe2e5);' +
    'font:400 16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;';
  if (reference !== null) {
    stage.attachShadow({mode: 'open'}).innerHTML = `<style>${css}</style>${reference}`;
  } else {
    const container = document.createElement('div');
    container.style.cssText = drawer ? 'display:flex;flex-direction:column' :
      'display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px';
    container.append(...Array.from(document.querySelectorAll(selector), tile => tile.cloneNode(true)));
    stage.append(container);
  }
  document.body.append(stage);
}

async function compare(expectedPng, actualPng) {
  async function pixels(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== 600 || image.height !== 240) throw new Error('Unexpected capture dimensions');
    const ctx = new OffscreenCanvas(600, 240).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, 600, 240).data;
  }
  const [expected, actual] = await Promise.all([pixels(expectedPng), pixels(actualPng)]);
  // One RGB level accommodates decimal source alpha versus port hex alpha.
  // No percentage, position, or alpha-channel tolerance is permitted.
  const index = expected.findIndex((v, i) => Math.abs(v - actual[i]) > (i % 4 === 3 ? 0 : 1));
  return index < 0 ? null : {x: Math.floor(index / 4) % 600, y: Math.floor(index / 2400),
    channel: index % 4, expected: expected[index], actual: actual[index]};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8154'});
  await waitFor(`document.querySelectorAll('#mega-item-basic a').length === 2`);
  await send('Page.bringToFront');
  // Clone the mounted item output, not its top-layer panel or surrounding chrome.
  await waitFor(`document.querySelectorAll('#mega-item-showcase .astryx-top-nav-mega-menu-item').length === 4`);
  await waitFor(`document.querySelectorAll('#mega-item-drawer .astryx-top-nav-mega-menu-item').length === 2`);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  const root = `document.getElementById('mega-item-capture')`;
  const first = `(${root}.shadowRoot ?? ${root}).querySelector('a')`;
  const clip = {x: 0, y: 0, width: 600, height: 240, scale: 1};
  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    for (const demo of demos) {
      for (const state of ['rest', 'hover', 'active', 'focus']) {
        async function capture(reference) {
          await evaluate(`(${mount})(${JSON.stringify(reference)}, ${JSON.stringify(css)}, ${JSON.stringify(demo.selector)}, ${JSON.stringify(scheme)}, ${demo.name === 'Drawer'})`);
          assert.equal(await evaluate(`(${root}.shadowRoot ?? ${root}).querySelectorAll('a').length`), demo.name === 'Showcase' ? 4 : 2);
          const point = await evaluate(`(() => { const r = ${first}.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
          await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...(state === 'hover' || state === 'active' ? point : {x: 599, y: 239})});
          if (state === 'active') await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...point});
          if (state === 'focus') {
            await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
            await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
            await evaluate(`${first}.focus({preventScroll:true})`);
            assert.equal(await evaluate(`${first}.matches(':focus-visible')`), true);
          }
          if (state === 'hover') assert.equal(await evaluate(`${first}.matches(':hover')`), true);
          if (state === 'active') assert.equal(await evaluate(`${first}.matches(':active')`), true);
          await evaluate('document.fonts.ready');
          await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
          const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
          if (state === 'active') await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point});
          return data;
        }
        const expected = await capture(demo.reference);
        const actual = await capture(null);
        const difference = await evaluate(`(${compare})(${JSON.stringify(expected)},${JSON.stringify(actual)})`);
        assert.equal(difference, null, `${demo.name} ${scheme} ${state}: ${JSON.stringify(difference)}`);
      }
    }
  }
  await evaluate(`${root}.remove()`);
  assert.deepEqual(exceptions, []);
  console.log('TopNavMegaMenuItem core source replay: Basic, Showcase and Drawer RGBA comparisons (light/dark; rest/hover/active/focus)');
});
