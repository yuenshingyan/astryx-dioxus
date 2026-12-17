import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const reference = readFileSync(new URL('./showcase-reference.html', import.meta.url), 'utf8');
const navSelector = '#top-nav-menu-examples nav[aria-label="Menu demo"]';
const clip = {x: 32, y: 32, width: 600, height: 280, scale: 1};
const stageStyle = `display:block;position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;` +
  `width:${clip.width}px;height:${clip.height}px;direction:ltr;overflow:hidden;` +
  'font:400 16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;' +
  '-webkit-font-smoothing:antialiased;';

async function compareShots(expectedPng, actualPng, {width, height}, tiles, home) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Unexpected screenshot size');
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  let firstDifference = null;
  let differences = 0;
  let tileCornerDifferences = 0;
  let homeCornerDifferences = 0;
  let painted = 0;
  const [homeLeft, homeTop, homeWidth, homeHeight] = home;
  const homeRight = Math.ceil(homeLeft + homeWidth) - 1;
  const homeBottom = Math.ceil(homeTop + homeHeight) - 1;
  const rgb = [0, 1, 2];
  for (let i = 0; i < expected.length; i += 4) {
    const alphaMatches = expected[i + 3] === actual[i + 3];
    const largestRgbDelta = Math.max(...rgb.map(c => Math.abs(expected[i + c] - actual[i + c])));
    if (rgb.some(c => expected[i + c] !== expected[c])) painted++;
    if (alphaMatches && largestRgbDelta <= 1) continue; // Decimal vs hex token rounding.
    const x = (i / 4) % width;
    const y = Math.floor(i / 4 / width);
    const isTileCorner = tiles.some(([left, top]) => {
      const dx = Math.min(x - left, left + 39 - x);
      const dy = Math.min(y - top, top + 39 - y);
      return dx >= 0 && dx < 8 && dy >= 0 && dy < 8;
    });
    // Chrome can blend rounded, translucent edges slightly differently when the
    // popup enters the top layer. Keep separate budgets for the tiles and Home.
    if (isTileCorner && alphaMatches && largestRgbDelta <= 12 && ++tileCornerDifferences <= 8) continue;
    const homeDx = Math.min(x - Math.floor(homeLeft), homeRight - x);
    const homeDy = Math.min(y - Math.floor(homeTop), homeBottom - y);
    const isHomeCorner = homeDx >= 0 && homeDx < 8 && homeDy >= 0 && homeDy < 8;
    if (isHomeCorner && alphaMatches && largestRgbDelta <= 4 && ++homeCornerDifferences <= 24) continue;
    differences++;
    firstDifference ??= {x, y, expected: [...expected.slice(i, i + 4)], actual: [...actual.slice(i, i + 4)]};
  }
  return {firstDifference, differences, painted};
}

export async function checkShowcaseAppearance({send, evaluate, pause, waitFor}) {
  const nav = `document.querySelector(${JSON.stringify(navSelector)})`;
  const actual = nav + '.parentElement';
  const replayStage = "document.getElementById('top-nav-menu-showcase-reference')";
  const query = (root, selector) => `(${root}).querySelector(${JSON.stringify(selector)})`;
  const trigger = root => query(root, 'button[aria-haspopup="menu"]');
  const panel = root => query(root, '[popover]');
  const team = root => `(${panel(root)}).querySelectorAll('[role="menuitem"]')[1]`;
  const move = point => send('Input.dispatchMouseEvent', {type: 'mouseMoved', pointerType: 'mouse', ...point});
  const moveTo = async node => move(await evaluate(`(() => {
    const {x, y, width, height} = (${node}).getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`));
  const outside = () => move({x: 0, y: 0});
  const isOpen = root => `${panel(root)}.matches(':popover-open') && ${trigger(root)}.getAttribute('aria-expanded') === 'true'`;
  const isClosed = root => `!${panel(root)}.matches(':popover-open') && ${trigger(root)}.getAttribute('aria-expanded') === 'false'`;
  const originalAttributes = await evaluate(`Object.fromEntries(['style', 'class', 'data-astryx-theme']
    .map(name => [name, ${actual}.getAttribute(name)]))`);
  assert.equal(await evaluate("document.querySelector('#top-nav-menu-examples > h2').textContent"), 'Top Nav Menu');
  assert.deepEqual(await evaluate(`(() => {
    const home = ${query(nav, 'a[aria-current="page"]')};
    const search = ${query(nav, '#tools-search')};
    return [${query(nav, '.astryx-top-nav__heading')}.textContent.trim(), home.textContent.trim(),
      search.getAttribute('aria-label'), search.classList.contains('astryx-button--ghost'),
      search.getAttribute('data-icon-only'), search.querySelector('svg').getAttribute('aria-hidden')];
  })()`), ['Platform', 'Home', 'Search', true, 'true', 'true']);
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  await evaluate("window.scrollTo({top: 0, left: 0, behavior: 'instant'}); document.fonts.ready.then(() => true)");

  async function capture(root, open) {
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const tiles = open ? await evaluate(`Array.from(${panel(root)}.querySelectorAll('[role="menuitem"] > :first-child'), tile => {
      const {left, top, width, height} = tile.getBoundingClientRect();
      return [Math.round(left - ${clip.x}), Math.round(top - ${clip.y}), width, height, getComputedStyle(tile).borderRadius];
    })`) : [];
    const boxes = await evaluate(`[${query(root, '[aria-current="page"]')}, ${trigger(root)},
      ${query(root, '[aria-label="Search"]')}, ${panel(root)}].map(node => {
        const {left, top, width, height} = node.getBoundingClientRect();
        return [left - ${clip.x}, top - ${clip.y}, width, height];
      })`);
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
    return {data, tiles, boxes};
  }

  try {
    // The catalog wraps the live recipe in its branded theme, but the replay uses Core.
    // Reset the token scope at the staged wrapper without moving the live controller.
    await evaluate(`${actual}.classList.add('astryx-theme'); ${actual}.dataset.astryxTheme = 'core';`);
    for (const scheme of ['light', 'dark']) {
      await send('Emulation.setEmulatedMedia', {features: [
        {name: 'prefers-color-scheme', value: scheme},
        {name: 'prefers-reduced-motion', value: 'reduce'},
      ]});
      await outside();
      const css = stageStyle + `color-scheme:${scheme};`;
      await evaluate(`${actual}.style.cssText = ${JSON.stringify(css + 'background:var(--color-background-surface);')}`);
      await waitFor(isClosed(actual));
      const closed = await capture(actual, false);
      await moveTo(trigger(actual));
      await waitFor(isOpen(actual));
      assert.equal(await evaluate(`${panel(actual)}.contains(document.activeElement)`), false, 'hover does not move focus into Tools');
      const opened = await capture(actual, true);
      await moveTo(team(actual));
      await waitFor(`(${isOpen(actual)}) && ${team(actual)}.matches(':hover')`);
      const hovered = await capture(actual, true);
      await outside();
      await waitFor(isClosed(actual));
      // Let the live controller's close-induced pointer re-entry guard expire before the next theme.
      if (scheme === 'light') await pause(300);

      // The replay isolates the pinned recipe's CSS from the port's stylesheet.
      await evaluate(`(() => {
        const host = document.createElement('div');
        host.id = 'top-nav-menu-showcase-reference';
        host.style.cssText = ${JSON.stringify(css + 'background:light-dark(#fff,#1f1f22);')};
        host.attachShadow({mode:'open'}).innerHTML = ${JSON.stringify(reference)};
        document.body.append(host);
      })()`);
      const replay = `${replayStage}.shadowRoot`;
      const referenceClosed = await capture(replay, false);
      await moveTo(trigger(replay));
      await evaluate(`${trigger(replay)}.setAttribute('aria-expanded', 'true'); ${panel(replay)}.showPopover()`);
      const referenceOpened = await capture(replay, true);
      await moveTo(team(replay));
      await waitFor(`${team(replay)}.matches(':hover')`);
      const referenceHovered = await capture(replay, true);
      await outside();
      await evaluate(`${replayStage}.remove()`);

      for (const [state, expected, rendered] of [
        ['closed', referenceClosed, closed], ['hover-open', referenceOpened, opened],
        ['Team Members hovered', referenceHovered, hovered],
      ]) {
        const label = `Top Nav Menu Showcase (Core ${scheme}, ${state})`;
        if (state !== 'closed') {
          assert.equal(expected.tiles.length, 3);
          assert.ok(expected.tiles.every(([, , width, height, radius]) => width === 40 && height === 40 && radius === '8px'));
        }
        assert.deepEqual(rendered.tiles, expected.tiles, `${label}: icon tile geometry`);
        assert.deepEqual(rendered.boxes[0], expected.boxes[0], `${label}: selected Home bounds`);
        const args = [expected.data, rendered.data, clip, expected.tiles, expected.boxes[0]]
          .map(value => JSON.stringify(value)).join(',');
        const diff = await evaluate(`(${compareShots})(${args})`);
        assert.ok(diff.painted > clip.width, `${label}: blank reference capture`);
        assert.equal(diff.differences, 0, `${label}: first pixel difference ${JSON.stringify(diff.firstDifference)}; ` +
          `Home/Tools/Search/popup bounds (x, y, w, h) expected ${JSON.stringify(expected.boxes)}, ` +
          `rendered ${JSON.stringify(rendered.boxes)}`);
      }
    }
  } finally {
    await evaluate(`(() => {
      ${replayStage}?.remove();
      const stage = ${actual};
      for (const [name, value] of Object.entries(${JSON.stringify(originalAttributes)})) {
        if (value === null) stage.removeAttribute(name);
        else stage.setAttribute(name, value);
      }
    })()`);
    await send('Emulation.setEmulatedMedia', {features: []});
  }
  console.log('Top Nav Menu Showcase: light/dark closed, hover-open, and Team Members hover screenshots match the pinned-source replay');
}
