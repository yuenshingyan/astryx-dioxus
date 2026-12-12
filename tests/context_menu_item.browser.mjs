import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Solid (non-antialiased) ink samples from the pinned Storybook Neutral PNGs.
// See docs/context-menu-item-port.md for the capture paths, hashes and pixel positions.
const referenceInk = {
  light: {label: [192, 38, 44], icon: [192, 38, 44], outline: [27, 27, 27]},
  dark: {label: [255, 174, 167], icon: [255, 174, 167], outline: [241, 241, 241]},
};

function inkRegions(row, focusedRow) {
  const regions = Object.fromEntries(Object.entries({
    label: '.astryx-item__label', description: '.astryx-item__description', icon: 'svg',
  }).map(([slot, selector]) => {
    const node = row.querySelector(selector);
    const {left, top, right, bottom} = node.getBoundingClientRect();
    return [slot, {bounds: [left, top, right, bottom], color: getComputedStyle(node).color}];
  }));
  const {left, top, height} = focusedRow.getBoundingClientRect();
  const mid = top + height / 2;
  // Sample inside the 2px inset ring, away from the rounded corners and content.
  regions.outline = {
    bounds: [left + 0.75, mid - 1, left + 1.25, mid + 1],
    color: getComputedStyle(focusedRow).outlineColor,
  };
  return regions;
}

async function countReferenceInk(data, viewport, regions, ink) {
  const image = new Image();
  image.src = `data:image/png;base64,${data}`;
  await image.decode();
  const {width, height, deviceScaleFactor: scale} = viewport;
  if (image.naturalWidth !== width * scale || image.naturalHeight !== height * scale) {
    throw new Error(`Unexpected viewport capture size: ${image.naturalWidth} × ${image.naturalHeight}`);
  }
  return Object.fromEntries(Object.entries(regions).map(([slot, {bounds: [left, top, right, bottom]}]) => {
    const x = Math.floor(left * scale);
    const y = Math.floor(top * scale);
    const w = Math.ceil(right * scale) - x;
    const h = Math.ceil(bottom * scale) - y;
    const ctx = new OffscreenCanvas(w, h).getContext('2d');
    ctx.drawImage(image, x, y, w, h, 0, 0, w, h);
    const {data: pixels} = ctx.getImageData(0, 0, w, h);
    // The pinned story's Delete has no description; upstream assigns it the same text token as the label.
    const [r, g, b] = ink[slot === 'description' ? 'label' : slot];
    let count = 0;
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i] === r && pixels[i + 1] === g && pixels[i + 2] === b && pixels[i + 3] === 255) count++;
    }
    return [slot, count];
  }));
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8232'});
  await send('Page.bringToFront');
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const surface = id => `${byId(id)}.querySelector('.astryx-context-menu')`;
  const menu = id => `${surface(id)}.querySelector('[role="menu"]')`;
  const first = id => `${menu(id)}.querySelector('[role="menuitem"]')`;
  const trigger = id => `${byId(id)}.querySelector('[data-context-menu-disabled]')`;
  const isOpen = id => `${surface(id)}.matches(':popover-open')`;
  const press = async (key, code, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode, modifiers});
    }
  };
  const open = async id => {
    await evaluate(`${trigger(id)}.scrollIntoView({block: 'center'}); ${trigger(id)}.focus()`);
    await press('F10', 'F10', 121, 8);
    await waitFor(`${isOpen(id)} && document.activeElement === ${first(id)}`);
  };
  const point = row => evaluate(`(() => {
    const {left, top, width, height} = ${row}.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  const click = async (row, button = 'left', modifiers = 0) => {
    const coordinates = await point(row);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...coordinates, button, clickCount: 1, modifiers});
    }
  };

  const focusTargets = [
    'a[href]', 'area[href]', 'button', 'input', 'select', 'textarea', 'summary', 'iframe', 'object', 'embed',
    'audio[controls]', 'video[controls]', '[tabindex]', '[contenteditable]',
  ];
  const nestedControls = JSON.stringify(`[role="menuitem"] :is(${focusTargets.join(',')})`);
  const basic = 'context-menu-item-examples';
  const showcase = 'context-menu-item-showcase';
  await waitFor(`${byId(basic)} && document.hasFocus()`);
  for (const [id, expected, iconCount] of [
    [basic, ['Edit', 'Duplicate', 'Delete'], 0],
    [showcase, ['Edit', 'Duplicate', 'Share', 'Delete'], 4],
  ]) {
    await open(id);
    assert.deepEqual(await evaluate(`Array.from(${menu(id)}.querySelectorAll('[role=menuitem]'),
      row => row.querySelector('.astryx-item__label').textContent)`), expected);
    assert.ok(await evaluate(`${first(id)}.textContent.includes('Modify this item')`));
    assert.equal(await evaluate(`${menu(id)}.querySelectorAll('svg').length`), iconCount);
    assert.equal(await evaluate(`${menu(id)}.querySelectorAll(${nestedControls}).length`), 0);
    if (iconCount) {
      assert.ok(await evaluate(`${first(id)}.querySelector('.astryx-item__start svg path[d^="M11 4"]') !== null`),
        'the custom Edit SVG reaches the leading icon slot');
    }
    await press('End', 'End', 35);
    await press('Enter', 'Enter', 13);
    await waitFor(`!${isOpen(id)} && document.activeElement === ${trigger(id)} &&
      ${byId(id)}.querySelector('output').textContent === 'Delete requested'`);
  }

  const states = 'context-menu-item-states';
  const copy = byId('context-item-copy');
  const disabled = byId('context-item-disabled');
  const link = byId('context-item-link');
  const newTab = byId('context-item-new-tab');
  const remove = byId('context-item-delete');
  const after = byId('context-item-after');
  const output = byId('context-item-action-result');
  const result = `${output}.textContent`;
  await open(states);
  // The showcase only reports success if both mounted events identify their owned menuitem roots.
  await waitFor(`${byId('context-item-mounted')}.textContent === 'true/true'`);
  assert.deepEqual(await evaluate(`Array.from(${menu(states)}.querySelectorAll('[role=menuitem]'), row => [
    row.tagName, row.tabIndex, row.getAttribute('aria-disabled'), row.getAttribute('href'), row.getAttribute('target'),
  ])`), [
    ['DIV', -1, null, null, null],
    ['A', -1, 'true', null, null],
    ['A', -1, null, '#context-item-destination', '_self'],
    ['A', -1, null, '#context-item-destination', '_blank'],
    ['DIV', -1, null, null, null],
  ]);
  assert.equal(await evaluate(`${link}.dataset.linkAdapter`), 'example');
  assert.equal(await evaluate(`${link}.dataset.rowPurpose`), 'details');
  assert.ok(await evaluate(`${newTab}.relList.contains('noopener') && ${newTab}.relList.contains('noreferrer')`));
  assert.equal(await evaluate(`${copy}.dataset.rowPurpose`), 'copy');
  assert.deepEqual(await evaluate(`[
    ${copy}.querySelector('.astryx-item__label strong').textContent,
    ${copy}.querySelector('.astryx-item__description em').textContent,
    ${copy}.querySelector('.astryx-item__end > span').textContent,
    ${remove}.querySelector('.astryx-item__start svg').getAttribute('aria-hidden'),
  ]`), ['Copy title', 'Copy the document title', 'Title only', 'true']);
  assert.equal(await evaluate(`${menu(states)}.querySelectorAll(${nestedControls}).length`), 0);

  // The parent navigates both anchored and action rows, wrapping at either end.
  for (const [key, code, row] of [
    ['ArrowUp', 38, remove], ['ArrowDown', 40, copy], ['End', 35, remove],
    ['ArrowUp', 38, newTab], ['Home', 36, copy],
  ]) {
    await press(key, key, code);
    await waitFor(`document.activeElement === ${row} && ${isOpen(states)}`);
  }

  // Distinct theme overrides catch use of the text token for destructive artwork.
  assert.deepEqual(await evaluate(`(() => {
    const example = ${byId(states)};
    example.style.setProperty('--color-text-error', 'rgb(150, 20, 30)');
    example.style.setProperty('--color-icon-error', 'rgb(170, 40, 50)');
    const colors = Array.from(${remove}.querySelectorAll('.astryx-item__label,.astryx-item__description,svg'),
      node => getComputedStyle(node).color);
    example.style.removeProperty('--color-text-error');
    example.style.removeProperty('--color-icon-error');
    return colors;
  })()`), ['rgb(170, 40, 50)', 'rgb(150, 20, 30)', 'rgb(150, 20, 30)']);

  await evaluate(`window.contextItemClicks = [];
    ${copy}.addEventListener('click', event => window.contextItemClicks.push([
      event.detail, event.altKey, event.ctrlKey, event.metaKey, event.shiftKey,
    ]));`);
  await press('Enter', 'Enter', 13, 15);
  await press(' ', 'Space', 32, 8);
  await waitFor(`${isOpen(states)} && document.activeElement === ${copy} &&
    ${copy}.textContent.includes('Copied') && ${byId('context-item-copies')}.textContent === '2'`);
  assert.deepEqual(await evaluate('window.contextItemClicks'), [
    [0, true, true, true, true], [0, false, false, false, true],
  ]);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(disabled)});
  assert.ok(await evaluate(`document.activeElement === ${copy}`));
  await click(disabled);
  assert.ok(await evaluate(`document.activeElement === ${copy} && ${isOpen(states)}`));
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`document.activeElement === ${disabled}`);
  await press('Enter', 'Enter', 13);
  await press(' ', 'Space', 32);
  assert.ok(await evaluate(`${isOpen(states)} && !location.hash && ${result} === 'No action yet'`));
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(link)});
  await waitFor(`document.activeElement === ${link}`);
  await press('Tab', 'Tab', 9);
  await waitFor(`!${isOpen(states)} && document.activeElement === ${after}`);

  for (const [activation, activate] of [
    ['pointer', () => click(link)],
    ['Enter', () => press('Enter', 'Enter', 13)],
    ['Space', () => press(' ', 'Space', 32)],
  ]) {
    await open(states);
    await evaluate(`${link}.focus({preventScroll: true})`);
    assert.equal(await evaluate('location.hash'), '');
    await activate();
    await waitFor(`!${isOpen(states)} && location.hash === '#context-item-destination' && ${result} === 'Details selected'`);
    assert.equal(await evaluate(`${output}.dataset.hasFragmentAtSelection`), 'false',
      `${activation}: the callback must run before the destination fragment is set`);
    await evaluate(`${after}.click(); history.replaceState(null, '', location.pathname + location.search)`);
    await waitFor(`${result} === 'No action yet' && !${output}.hasAttribute('data-has-fragment-at-selection')`);
  }

  // Trusted pointer clicks exercise the browser's native new-tab activation.
  const modifier = await evaluate(`navigator.platform.startsWith('Mac') ? 4 : 2`);
  for (const [button, modifiers] of [['left', modifier], ['middle', 0]]) {
    await send('Page.bringToFront');
    await open(states);
    const {targetInfos} = await send('Target.getTargets');
    const seen = new Set(targetInfos.map(info => info.targetId));
    const destination = await evaluate(`${link}.href`);
    let popup;
    try {
      await click(link, button, modifiers);
      await waitFor(`!${isOpen(states)}`);
      for (let i = 0; i < 100 && !popup; i++) {
        const {targetInfos: targets} = await send('Target.getTargets');
        popup = targets.find(info => !seen.has(info.targetId) && info.url === destination);
        if (!popup) await new Promise(resolve => setTimeout(resolve, 50));
      }
      assert.ok(popup, `${button} click should open the native destination in another tab`);
      assert.ok(await evaluate(`!location.hash && ${result} === 'No action yet'`));
    } finally {
      if (popup) await send('Target.closeTarget', {targetId: popup.targetId});
    }
  }

  await send('Page.bringToFront');
  const heights = [];
  for (const [size, paddingRem] of [['sm', 0.25], ['md', 0.375], ['lg', 0.5]]) {
    const id = `context-item-${size}`;
    await open(id);
    assert.equal(await evaluate(`${surface(id)}.dataset.menuRowSize`), size);
    // Pinned DropdownMenuItem uses spacing-1, spacing-1-5 and spacing-2 respectively.
    const {start, end, rem, height} = await evaluate(`(() => {
      const row = ${first(id)};
      const style = getComputedStyle(row);
      return {start: parseFloat(style.paddingBlockStart), end: parseFloat(style.paddingBlockEnd),
        rem: parseFloat(getComputedStyle(document.documentElement).fontSize), height: row.getBoundingClientRect().height};
    })()`);
    assert.deepEqual([start, end], [paddingRem * rem, paddingRem * rem], `${size} row block padding`);
    heights.push(height);
    await press('Escape', 'Escape', 27);
    await waitFor(`!${isOpen(id)} && document.activeElement === ${trigger(id)}`);
  }
  assert.ok(heights[0] > 0 && heights[0] < heights[1] && heights[1] < heights[2], `expected increasing row heights: ${heights}`);
  // Use a higher device scale for full-coverage stroke pixels even on diagonal artwork.
  const viewport = {width: 1000, height: 800, deviceScaleFactor: 3, mobile: false};
  await send('Emulation.setDeviceMetricsOverride', viewport);
  for (const [scheme, ink] of Object.entries(referenceInk)) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'prefers-reduced-motion', value: 'reduce'},
    ]});
    await evaluate(`${byId(states)}.dataset.astryxTheme = 'neutral';
      ${byId(states)}.style.colorScheme = ${JSON.stringify(scheme)}`);
    await open(states);
    await evaluate(`(async () => {
      await document.fonts.ready;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    })()`);
    assert.ok(await evaluate(`${copy}.matches(':focus-visible')`), `${scheme} keyboard-open row must be focus-visible`);
    const regions = await evaluate(`(${inkRegions})(${remove}, ${copy})`);
    for (const [slot, {bounds: [left, top, right, bottom]}] of Object.entries(regions)) {
      assert.ok(left >= 0 && top >= 0 && right <= viewport.width && bottom <= viewport.height &&
        right > left && bottom > top, `${scheme} ${slot} sample must fit within the viewport: ${[left, top, right, bottom]}`);
    }
    // The open popover is fixed in the viewport. Capture that viewport and crop
    // in pixel space rather than moving the capture to a scrolled document clip.
    const {data} = await send('Page.captureScreenshot', {
      format: 'png', fromSurface: true, captureBeyondViewport: false,
    });
    const args = [data, viewport, regions, ink].map(value => JSON.stringify(value)).join(',');
    const counts = await evaluate(`(${countReferenceInk})(${args})`);
    for (const [slot, count] of Object.entries(counts)) {
      assert.ok(count >= 3, `${scheme} ${slot}: found only ${count} pixels matching the pinned paint (computed color: ${regions[slot].color})`);
    }
    await press('Escape', 'Escape', 27);
    await waitFor(`!${isOpen(states)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('ContextMenuItem: examples, slots, pinned destructive ink and keyboard focus outline, disabled and retained rows, keyboard and hover focus, links and inherited sizing passed');
});
