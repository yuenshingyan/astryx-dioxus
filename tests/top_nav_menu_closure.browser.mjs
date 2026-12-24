import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

import {withTarget} from './card_metrics.mjs';
import {checkTopNavMenuController} from './fixtures/top-nav-menu-closure/controller-check.mjs';
import {checkTopNavMenu} from './top_nav_menu.browser.mjs';

const reference = readFileSync(new URL('./fixtures/top-nav-menu-closure/basic-reference.html', import.meta.url), 'utf8');
const clip = {x: 32, y: 32, width: 600, height: 224, scale: 1};

function mountFrame(clip, scheme, html, open) {
  document.getElementById('top-nav-menu-capture')?.remove();
  const stage = document.createElement('div');
  stage.id = 'top-nav-menu-capture';
  stage.dir = 'ltr';
  stage.style.cssText = `position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;color-scheme:${scheme};` +
    'font:400 16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;' +
    '-webkit-font-smoothing:antialiased;';
  const root = html === null ? stage : stage.attachShadow({mode: 'open'});
  if (html === null) {
    stage.style.backgroundColor = 'var(--color-background-surface)';
    const nav = document.querySelector('#top-nav-menu-basic nav').cloneNode(true);
    root.append(nav);
    // Isolate the cloned recipe from the real invoker; only IDs and the
    // generated anchor name are replaced, not any rendered styles.
    const button = nav.querySelector('button[aria-haspopup="menu"]');
    const panel = nav.querySelector('[popover]');
    button.id = 'capture-tools-trigger';
    panel.id = 'capture-tools-panel';
    button.setAttribute('aria-controls', panel.id);
    panel.setAttribute('aria-labelledby', button.id);
    button.style.setProperty('anchor-name', '--capture-tools');
    panel.style.setProperty('position-anchor', '--capture-tools');
  } else {
    stage.style.backgroundColor = 'light-dark(#fff, #1f1f22)';
    root.innerHTML = html;
  }
  document.body.append(stage);
  const panel = root.querySelector('[popover]');
  const button = root.querySelector('button[aria-haspopup="menu"]');
  button.setAttribute('aria-expanded', String(open));
  if (open) panel.showPopover();

  const row = panel.querySelector('[role="menuitem"]').getBoundingClientRect();
  const tiles = open ? [...panel.querySelectorAll('[role="menuitem"] > :first-child')].map(tile => {
    const {left, top, width, height} = tile.getBoundingClientRect();
    return {x: Math.round(left - clip.x), y: Math.round(top - clip.y), width, height,
      radius: getComputedStyle(tile).borderRadius};
  }) : [];
  return {
    open: panel.matches(':popover-open'),
    hoverPoint: {x: row.left + row.width / 2, y: row.top + row.height / 2},
    tiles,
    home: (() => {
      const home = root.querySelector('[aria-current="page"]');
      const style = getComputedStyle(home);
      return {html:home.outerHTML,box:home.getBoundingClientRect().toJSON(),style:Object.fromEntries([...style].filter(key=>!key.startsWith('--')).map(key=>[key,style.getPropertyValue(key)]))};
    })(),
    artwork: [...root.querySelectorAll('[role="menuitem"] svg')].map(svg => ({
      html: svg.outerHTML,
      box: svg.getBoundingClientRect().toJSON(),
      paths: [...svg.querySelectorAll('path')].map(path => ({
        d: path.getAttribute('d'), transform: getComputedStyle(path).transform,
        stroke: getComputedStyle(path).stroke, width: getComputedStyle(path).strokeWidth,
        cap: getComputedStyle(path).strokeLinecap, join: getComputedStyle(path).strokeLinejoin,
      })),
    })),
  };
}

function comparePixels(expected, actual, width, tiles) {
  const rgba = (image, i) => Array.from(image.subarray(i, i + 4));
  const rgb = [0, 1, 2];
  const channels = [...rgb, 3];
  let paintedPixels = 0;
  let changedPixels = 0;
  let cornerPixels = 0;
  let firstDifference = null;
  for (let i = 0; i < expected.length; i += 4) {
    if (channels.some(channel => expected[i + channel] !== expected[channel])) paintedPixels++;
    const sameAlpha = expected[i + 3] === actual[i + 3];
    // Allow one RGB step for decimal vs hex token alpha.
    const withinRgb = limit => rgb.every(channel => Math.abs(expected[i + channel] - actual[i + channel]) <= limit);
    if (sameAlpha && withinRgb(1)) continue;
    const x = (i / 4) % width;
    const y = Math.floor(i / 4 / width);
    // Chrome can quantize coverage differently at the translucent icon tile
    // corners. Keep that exception within the pinned 8px corner squares;
    // the icons, tile interiors, and rest of the frame use the strict check.
    const isTileCorner = tiles.some(tile => {
      const dx = Math.min(x - tile.x, tile.x + tile.width - 1 - x);
      const dy = Math.min(y - tile.y, tile.y + tile.height - 1 - y);
      return dx >= 0 && dx < 8 && dy >= 0 && dy < 8;
    });
    if (isTileCorner && sameAlpha && withinRgb(12)) {
      cornerPixels++;
      if (cornerPixels <= 8) continue;
    }
    changedPixels++;
    firstDifference ??= {x, y, expected: rgba(expected, i), actual: rgba(actual, i)};
  }
  return {paintedPixels, changedPixels, cornerPixels, firstDifference};
}

async function compareFrames(expectedPng, actualPng, {width, height}, tiles, comparePixels) {
  async function pixels(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected raster size: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([pixels(expectedPng), pixels(actualPng)]);
  return comparePixels(expected, actual, width, tiles);
}

async function compareBasicAppearance({send, evaluate, exceptions}) {
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  const move = point => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  const frames = ['closed', 'open', 'first row hovered'];
  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme},
      {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    for (const state of frames) {
      async function capture(html) {
        await move({x: 0, y: 0});
        const isOpen = state !== 'closed';
        const args = [clip, scheme, html, isOpen].map(value => JSON.stringify(value)).join(',');
        const frame = await evaluate(`(${mountFrame})(${args})`);
        assert.equal(frame.open, isOpen);
        if (state === 'first row hovered') await move(frame.hoverPoint);
        await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
        const firstRowHovered = await evaluate(`(() => {
          const stage = document.getElementById('top-nav-menu-capture');
          return (stage.shadowRoot ?? stage).querySelector('[role="menuitem"]').matches(':hover');
        })()`);
        assert.equal(firstRowHovered, state === 'first row hovered');
        const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
        return {data, tiles: frame.tiles, artwork: frame.artwork, home: frame.home};
      }
      const expected = await capture(reference);
      const actual = await capture(null);
      if (state !== 'closed') {
        assert.equal(expected.tiles.length, 2);
        assert.ok(expected.tiles.every(({width, height, radius}) => width === 40 && height === 40 && radius === '8px'));
      }
      assert.deepEqual(actual.tiles, expected.tiles, `Core ${scheme} ${state}: icon tile geometry`);
      const args = [expected.data, actual.data, clip, expected.tiles].map(value => JSON.stringify(value)).join(',');
      const diff = await evaluate(`(${compareFrames})(${args}, ${comparePixels})`);
      assert.ok(diff.paintedPixels > clip.width, 'source replay must not be a blank frame');
      if (diff.changedPixels) console.error('Basic replay diagnostic:', JSON.stringify({scheme,state,tiles:expected.tiles,diff,expectedHome:expected.home,actualHome:actual.home,expected:expected.artwork,actual:actual.artwork}));
      assert.equal(diff.changedPixels, 0, `Core ${scheme} ${state}: ${JSON.stringify(diff.firstDifference)} ` +
        `(${diff.cornerPixels} small icon-corner differences)`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('TopNavMenu Basic: Core light/dark closed, open, and row-hover screenshots match pinned-source replay');
}

async function checkChevronRendering({send, evaluate, waitFor}) {
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-reduced-motion', value: 'no-preference'},
  ]});
  const transition = await evaluate(`(() => {
    const fixture = document.createElement('button');
    fixture.id = 'top-nav-chevron-contract';
    fixture.type = 'button';
    fixture.className = 'astryx-top-nav-menu__trigger';
    fixture.setAttribute('aria-expanded', 'false');
    fixture.inert = true;
    fixture.append(document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').cloneNode(true));
    document.body.append(fixture);
    const svg = fixture.querySelector('svg'), style = getComputedStyle(svg);
    return {property: style.transitionProperty, duration: style.transitionDuration};
  })()`);
  try {
    assert.equal(transition.property, 'rotate', 'plain SVG keeps the source rotation transition');
    assert.notEqual(transition.duration, '0s');
    const animatedProperties = await evaluate(`(() => {
      const fixture = document.getElementById('top-nav-chevron-contract');
      fixture.setAttribute('aria-expanded', 'true');
      const svg = fixture.querySelector('svg');
      getComputedStyle(svg).rotate;
      return svg.getAnimations().map(animation => animation.transitionProperty);
    })()`);
    assert.ok(animatedProperties.includes('rotate'), 'opening starts a native SVG rotation transition');
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    const result = await evaluate(`(() => {
      const fixture = document.getElementById('top-nav-chevron-contract');
      const wrapper = fixture.firstElementChild, glyph = wrapper.querySelector('.astryx-icon__glyph');
      const original = glyph.firstElementChild.cloneNode(true);
      const read = () => ({wrapper: getComputedStyle(wrapper).transform,
        svg: glyph.querySelector('svg') ? getComputedStyle(glyph.querySelector('svg')).rotate : null,
        duration: glyph.querySelector('svg') ? getComputedStyle(glyph.querySelector('svg')).transitionDuration : null});
      const plain = read();
      fixture.setAttribute('aria-expanded', 'false');
      const closed = read();
      fixture.setAttribute('aria-expanded', 'true');
      glyph.firstElementChild.style.transform = 'translateX(2px)';
      const styled = {...read(), ownTransform: getComputedStyle(glyph.firstElementChild).transform};
      glyph.replaceChildren(original.cloneNode(true));
      glyph.firstElementChild.classList.add('caller-artwork');
      const classed = read();
      const text = document.createElement('span');text.textContent = '↓';
      glyph.replaceChildren(text);
      const nonSvg = read();
      glyph.replaceChildren(original.cloneNode(true), document.createElement('span'));
      const compound = read();
      return {plain, closed, styled, classed, nonSvg, compound};
    })()`);
    assert.deepEqual(result.plain, {wrapper: 'none', svg: '180deg', duration: '0s'});
    assert.equal(result.closed.wrapper, 'none');
    assert.equal(result.closed.svg, 'none');
    for (const kind of ['styled', 'classed', 'nonSvg', 'compound']) {
      assert.equal(result[kind].wrapper, 'matrix(-1, 0, 0, -1, 0, 0)', `${kind} retains whole-artwork rotation`);
    }
    assert.equal(result.styled.ownTransform, 'matrix(1, 0, 0, 1, 2, 0)', 'caller transform is untouched');
    for (const kind of ['styled', 'classed', 'compound']) assert.equal(result[kind].svg, 'none');
    assert.equal(await evaluate(`document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').hasAttribute('data-plain-svg')`), true);
    await evaluate(`(() => {
      const glyph = document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron .astryx-icon__glyph');
      window.__topNavChevronTextProbe = document.createTextNode('caller text');
      glyph.append(window.__topNavChevronTextProbe);
      return true;
    })()`);
    await waitFor(`!document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').hasAttribute('data-plain-svg')`);
    await evaluate('window.__topNavChevronTextProbe.data = " "; true');
    await waitFor(`document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').hasAttribute('data-plain-svg')`);
    await evaluate('window.__topNavChevronTextProbe.data = "caller text"; true');
    await waitFor(`!document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').hasAttribute('data-plain-svg')`);
    await evaluate('window.__topNavChevronTextProbe.remove(); delete window.__topNavChevronTextProbe; true');
    await waitFor(`document.querySelector('#top-nav-menu-basic .astryx-top-nav-menu__chevron').hasAttribute('data-plain-svg')`);
  } finally {
    await evaluate('window.__topNavChevronTextProbe?.remove(); delete window.__topNavChevronTextProbe; document.getElementById("top-nav-chevron-contract")?.remove(); true');
  }
}

await checkTopNavMenuController();
await withTarget(async target => {
  await checkTopNavMenu(target);
  // The still-open result-reporting action belongs to the interaction fixture,
  // not the Basic capture. Clear it before composing the isolated frames.
  await target.evaluate(`document.querySelector('#top-nav-menu-actions [popover]').hidePopover(); window.scrollTo(0, 0)`);
  await compareBasicAppearance(target);
  await checkChevronRendering(target);
});
