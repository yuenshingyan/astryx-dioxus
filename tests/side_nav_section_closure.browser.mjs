import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const {recipes, icons} = JSON.parse(readFileSync(new URL(
  './fixtures/side-nav-section-closure/catalog.json', import.meta.url,
), 'utf8'));
const clip = {x: 0, y: 0, width: 280, height: 232, scale: 1};
const examples = {
  SideNavSectionBasic: 'Basic navigation groups',
  SideNavSectionShowcase: 'Navigation groups showcase',
};
const palettes = {
  light: {surface: '#ffffff', ink: '#000000', title: '#474747', icon: '#6a6a6a', selected: '#0000000f'},
  dark: {surface: '#262626', ink: '#ffffff', title: '#9e9e9e', icon: '#9e9e9e', selected: '#ffffff1a'},
};

function reference(recipe, colors) {
  // Pinned SideNav, SideNavSection, navItemStyles and Icon(sm), with Neutral
  // values resolved at a 16px root. This replay does not use the port's tokens.
  const row = ({label, icon, selected}) => `
    <a href="#" style="display:flex;align-items:center;gap:8px;box-sizing:border-box;width:100%;min-height:32px;
      padding-inline:8px;border-radius:10px;color:${colors.ink};text-decoration:none;
      background:${selected ? colors.selected : 'transparent'};font:${selected ? 500 : 400} 14px/1.4286 Figtree">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"
        style="width:16px;height:16px;flex-shrink:0;color:${selected ? 'inherit' : colors.icon}">
        ${icons[icon].map(d => `<path stroke-linecap="round" stroke-linejoin="round" d="${d}"/>`).join('')}
      </svg><span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${label}</span>
    </a>`;
  return `<nav style="width:260px;height:100%;display:flex;flex-direction:column;overflow:hidden;background:inherit">
    <div style="padding:8px;flex:1;overflow:hidden auto">
    ${recipe.map(({title, items}) => `<div style="display:flex;flex-direction:column;padding-block:4px">
      <div style="display:flex;align-items:center;gap:8px;padding:4px 8px">
        <span style="display:flex;flex:1;flex-direction:column;min-width:0">
          <span style="font:600 12px/1.6667 Figtree;color:${colors.title};overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${title}</span>
        </span>
      </div>
      <div style="display:flex;flex-direction:column;gap:2px">${items.map(row).join('')}</div>
    </div>`).join('')}
    </div></nav>`;
}

function mountCapture({scheme, surface, label, html, width, height}) {
  document.getElementById('side-nav-section-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'side-nav-section-capture';
  host.style.cssText = `position:fixed;top:0;left:0;z-index:2147483647;overflow:hidden;` +
    `width:${width}px;height:${height}px;background:${surface};color-scheme:${scheme};direction:ltr;` +
    'font:400 16px/1.5 Figtree;-webkit-font-smoothing:antialiased';
  if (html !== null) {
    host.innerHTML = html;
  } else {
    host.dataset.astryxTheme = 'neutral';
    host.append(document.querySelector(`#side-nav-section-examples nav[aria-label="${label}"]`).cloneNode(true));
  }
  document.body.append(host);
  const rows = [...host.querySelectorAll('a')];
  return rows.map(row => {
    const {left, top, right, bottom} = row.getBoundingClientRect();
    return left >= 0 && top >= 0 && right <= width && bottom <= height && right > left && bottom > top;
  });
}

async function comparePixels(expectedPng, actualPng, {width, height}) {
  async function decode(data) {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected raster dimensions: ${image.width}×${image.height}`);
    }
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const rgba = (buffer, offset) => [...buffer.subarray(offset, offset + 4)];
  const background = rgba(expected, 0);
  if (!expected.some((value, index) => value !== background[index % 4])) {
    throw new Error('Reference capture is a blank surface');
  }
  const mismatch = expected.findIndex((value, index) => value !== actual[index]);
  if (mismatch < 0) return null;
  const position = Math.floor(mismatch / 4);
  return {x: position % width, y: Math.floor(position / width),
    expected: rgba(expected, position * 4), actual: rgba(actual, position * 4)};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8151'});
  await waitFor(`document.querySelectorAll('#side-nav-section-examples nav a').length === 7`);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.ok(await evaluate(`Promise.all(['400 14px', '500 14px', '600 12px'].map(async font => {
    const faces = await document.fonts.load(font + ' Figtree', 'Overview Dashboard Analytics Account Profile Settings');
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  })).then(results => results.every(Boolean))`), 'both captures must use bundled Figtree');

  for (const [name, label] of Object.entries(examples)) {
    const recipe = recipes[name];
    const rowCount = recipe.reduce((count, group) => count + group.items.length, 0);
    for (const [scheme, colors] of Object.entries(palettes)) {
      const capture = async html => {
        const mounted = await evaluate(`(${mountCapture})(${JSON.stringify({scheme, surface: colors.surface, label, html, ...clip})})`);
        assert.deepEqual(mounted, Array(rowCount).fill(true), `${name} ${scheme}: every row must fit the capture`);
        await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
        return (await send('Page.captureScreenshot', {format: 'png', clip})).data;
      };
      const expected = await capture(reference(recipe, colors));
      const actual = await capture(null);
      const mismatch = await evaluate(`(${comparePixels})(${JSON.stringify(expected)},${JSON.stringify(actual)},${JSON.stringify(clip)})`);
      assert.equal(mismatch, null, `${name} ${scheme} pinned-source raster: ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('SideNavSection: Basic and Showcase rasters match the pinned-source replay in Neutral light and dark');
});
