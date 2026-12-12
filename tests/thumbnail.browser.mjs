import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.thumbnailWarnings = [];
    const warn = console.warn;
    console.warn = (...args) => {
      if (String(args[0]).startsWith('Thumbnail:')) window.thumbnailWarnings.push(args[0]);
      warn.apply(console, args);
    };
  `});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8131'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const root = query('#thumbnail-state');
  const gallery = query('#thumbnail-gallery');
  const open = query('#thumbnail-state .astryx-thumbnail__open');
  const remove = query('#thumbnail-state .astryx-thumbnail__remove button');
  const reveal = `getComputedStyle(${remove}.parentElement).opacity`;
  const disabledToggle = query('#thumbnail-toggle-disabled');
  const cycle = () => evaluate(`${query('#thumbnail-cycle')}.click()`);
  const key = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      // Include the character payload so CDP exercises native button activation.
      await send('Input.dispatchKeyEvent', {
        type, key, code, windowsVirtualKeyCode,
        ...(type === 'keyDown' && (key === 'Enter' || key === ' ')
          ? {text: key === 'Enter' ? '\r' : ' '}
          : {}),
      });
    }
  };
  const move = (x, y) => send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
  const hover = async element => {
    const [x, y] = await evaluate(`(() => {
      const element = ${element};
      element.scrollIntoView({block: 'center', behavior: 'instant'});
      const {left, top, width, height} = element.getBoundingClientRect();
      return [left + width / 2, top + height / 2];
    })()`);
    await move(x, y);
  };
  const click = async element => {
    await hover(element);
    const [x, y] = await evaluate(`(() => {
      const {left, top, width, height} = ${element}.getBoundingClientRect();
      return [left + width / 2, top + height / 2];
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  await waitFor(`${root}?.querySelector('.astryx-thumbnail__placeholder')`);
  await cycle();
  await waitFor(`${root}.querySelector('img')?.naturalWidth === 64`);
  assert.deepEqual(await evaluate(`[${root}.offsetWidth, ${root}.offsetHeight, ${root}.getAttribute('aria-label')]`), [64, 64, 'Test preview — Snowy mountain peaks']);
  assert.equal(await evaluate(`matchMedia('(hover: hover) and (pointer: fine)').matches`), true);
  await move(0, 0);
  assert.equal(await evaluate(reveal), '0');
  await hover(open);
  await waitFor(`${reveal} === '1'`);
  assert.deepEqual(await evaluate(`(() => {
    const surface = ${root}.querySelector('.astryx-thumbnail__surface');
    const slot = ${remove}.parentElement;
    const surfaceRect = surface.getBoundingClientRect();
    const slotRect = slot.getBoundingClientRect();
    const slotStyle = getComputedStyle(slot);
    return [slotStyle.position,
      Math.abs(slotRect.top - surfaceRect.top - parseFloat(slotStyle.top)) < 0.1,
      Math.abs(surfaceRect.right - slotRect.right - parseFloat(slotStyle.right)) < 0.1,
      !!${remove}.querySelector('svg path')];
  })()`), ['absolute', true, true, true]);
  const overlay = `getComputedStyle(${open}.parentElement, '::after').backgroundColor`;
  await waitFor(`${overlay} !== 'rgba(0, 0, 0, 0)'`);
  await move(0, 0);
  await waitFor(`${reveal} === '0' && ${overlay} === 'rgba(0, 0, 0, 0)'`);
  await evaluate(`${disabledToggle}.focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate(`document.activeElement === ${open}`), true);
  assert.equal(await evaluate(reveal), '1');
  await key('Enter', 'Enter', 13);
  await waitFor(`document.getElementById('thumbnail-opens').textContent === '1'`);
  await evaluate(`window.thumbnailOpen = ${open}`);
  await cycle();
  await waitFor(`${open}.getAttribute('aria-disabled') === 'true'`);
  assert.equal(await evaluate(`${open} === window.thumbnailOpen && document.activeElement === window.thumbnailOpen`), true);
  await key('Enter', 'Enter', 13);
  assert.equal(await evaluate(`document.getElementById('thumbnail-opens').textContent`), '1');
  await waitFor(`document.querySelector('[data-astryx-live-region="polite"]')?.textContent.includes('Loading')`);
  assert.equal(await evaluate(`!!${root}.querySelector('[role=progressbar]')`), false);
  assert.deepEqual(await evaluate(`(() => {
    const upload = ${root}.querySelector('.astryx-thumbnail__upload');
    const image = ${root}.querySelector('img');
    return [!!image, upload.getAttribute('aria-hidden'),
      !!upload.querySelector('.astryx-spinner__rotor'),
      getComputedStyle(upload).backgroundColor !== 'rgba(0, 0, 0, 0)'];
  })()`), [true, 'true', true, true]);
  await cycle();
  await waitFor(`!${open}.hasAttribute('aria-disabled')`);
  await evaluate(`${disabledToggle}.click(); ${disabledToggle}.focus()`);
  await waitFor(`${open}.getAttribute('aria-disabled') === 'true' && ${remove}.getAttribute('aria-disabled') === 'true'`);
  await send('Accessibility.enable');
  const {root: {nodeId}} = await send('DOM.getDocument');
  for (const [selector, name, element] of [
    ['.astryx-thumbnail__open', 'Open Test preview — Snowy mountain peaks', open],
    ['.astryx-thumbnail__remove button', 'Remove Test preview — Snowy mountain peaks', remove],
  ]) {
    const node = await send('DOM.querySelector', {nodeId, selector: `#thumbnail-state ${selector}`});
    const {nodes: [ax]} = await send('Accessibility.getPartialAXTree', {nodeId: node.nodeId, fetchRelatives: false});
    assert.deepEqual([ax.role.value, ax.name.value], ['button', name]);
    assert.equal(ax.properties.find(property => property.name === 'disabled')?.value.value, true);
    assert.deepEqual(await evaluate(`[${element}.disabled, ${element}.tabIndex]`), [false, 0]);
    await key('Tab', 'Tab', 9);
    assert.equal(await evaluate(`document.activeElement === ${element}`), true);
    assert.equal(await evaluate(reveal), '1');
    await key('Enter', 'Enter', 13);
    await key(' ', 'Space', 32);
    await evaluate(`${element}.click()`);
  }
  assert.deepEqual(await evaluate(`['opens', 'removes'].map(action => document.getElementById('thumbnail-' + action).textContent)`), ['1', '0']);
  await evaluate(`${disabledToggle}.click(); document.activeElement.blur()`);
  await waitFor(`!${remove}.hasAttribute('aria-disabled')`);
  assert.equal(await evaluate(reveal), '0');
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse)').matches && ${reveal} === '1'`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await waitFor(`matchMedia('(pointer: fine)').matches && ${reveal} === '0'`);

  const sample = query('#thumbnail-showcase img');
  await waitFor(`${sample}?.naturalWidth === 64`);
  assert.deepEqual(await evaluate(`[${sample}.alt, getComputedStyle(${sample}).objectFit, ${sample}.offsetWidth, ${sample}.offsetHeight]`), ['Snowy mountain peaks', 'cover', 64, 64]);
  assert.deepEqual(await evaluate(`[${query('#thumbnail-examples > h2')}.textContent,
    ${query('#thumbnail-showcase')}.getAttribute('aria-label'),
    ${query('#thumbnail-showcase')}.textContent.trim(),
    ${query('#thumbnail-showcase')}.querySelectorAll('button').length]`),
  ['Thumbnail', 'snowy-peaks.jpg — Snowy mountain peaks', '', 0]);
  await hover(sample);
  await waitFor(`[...document.querySelectorAll('[role=tooltip]')].some(tip => tip.textContent === 'snowy-peaks.jpg' && tip.getClientRects().length > 0)`);
  await move(0, 0);
  const states = query('#thumbnail-states');
  await waitFor(`[...${states}.querySelectorAll('img')].length === 2 &&
    [...${states}.querySelectorAll('img')].every(image => image.naturalWidth === 64)`);
  assert.deepEqual(await evaluate(`[${states}.previousElementSibling.textContent,
    ${states}.firstElementChild.textContent,
    [...${states}.querySelectorAll('.astryx-thumbnail')].map(root => [
      root.getAttribute('aria-label'), root.nextElementSibling.textContent,
      root.querySelector('img')?.alt ?? null, root.querySelectorAll('button').length,
    ])]`), ['Thumbnail — States', 'Lifecycle: empty → uploading → processing → loaded', [
      ['report.pdf', 'Placeholder', null, 0],
      ['uploading.jpg', 'Skeleton', null, 0],
      ['misty-valley.jpg — Misty mountain valley', 'Uploading', 'Misty mountain valley', 0],
      ['misty-valley.jpg — Misty mountain valley', 'Loaded', 'Misty mountain valley', 0],
    ]]);
  assert.deepEqual(await evaluate(`(() => {
    const previews = ${states}.querySelectorAll('.astryx-thumbnail');
    const upload = previews[2].querySelector('.astryx-thumbnail__upload');
    return [previews[2].querySelector('img').src === previews[3].querySelector('img').src,
      upload.getAttribute('aria-hidden'), !!upload.querySelector('[role=progressbar]')];
  })()`), [true, 'true', false]);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#thumbnail-states .astryx-thumbnail')].map(root => [
    !!root.querySelector('img'), !!root.querySelector('.astryx-thumbnail__placeholder'),
    !!root.querySelector('.astryx-skeleton'), !!root.querySelector('.astryx-thumbnail__upload .astryx-spinner__rotor'),
  ])`), [[false, true, false, false], [false, false, true, false], [true, false, false, true], [true, false, false, false]]);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#thumbnail-disabled .astryx-thumbnail')].map(root => [
    root.dataset.disabled ?? null, root.querySelector('button').getAttribute('aria-disabled'),
    getComputedStyle(root.querySelector('.astryx-thumbnail__remove')).opacity,
  ])`), [[null, null, '1'], [null, null, '1'], ['true', 'true', '0'], ['true', 'true', '0']]);
  assert.deepEqual(await evaluate(`[${query('#thumbnail-disabled')}.previousElementSibling.textContent,
    [...${query('#thumbnail-disabled')}.querySelectorAll('.astryx-thumbnail')].map(root => [
      root.getAttribute('aria-label'), !!root.querySelector('img'),
      !!root.querySelector('.astryx-thumbnail__placeholder'),
      root.querySelectorAll('button').length,
      root.querySelector('button').getAttribute('aria-label'),
      getComputedStyle(root).opacity,
    ])]`), ['Thumbnail — Disabled', [
      ['golden-sunset.jpg — Golden sunset over mountains', true, false, 1, 'Remove golden-sunset.jpg — Golden sunset over mountains', '1'],
      ['document.pdf', false, true, 1, 'Remove document.pdf', '1'],
      ['golden-sunset.jpg — Golden sunset over mountains', true, false, 1, 'Remove golden-sunset.jpg — Golden sunset over mountains', '0.5'],
      ['document.pdf', false, true, 1, 'Remove document.pdf', '0.5'],
    ]]);
  const removable = query('#thumbnail-removable');
  assert.deepEqual(await evaluate(`[...${removable}.querySelectorAll('.astryx-thumbnail__remove')].map(node => getComputedStyle(node).opacity)`), ['1', '1', '1', '1']);
  assert.equal(await evaluate(`!!${removable}.querySelector('.astryx-thumbnail__open')`), false);
  const removableItems = [
    ['forest-night.jpg', 'Forest at night under a crescent moon'],
    ['misty-valley.jpg', 'Misty mountain valley'],
    ['golden-sunset.jpg', 'Golden sunset over mountains'],
    ['snowy-peaks.jpg', 'Snowy mountain peaks'],
  ];
  await waitFor(`[...${removable}.querySelectorAll('img')].length === 4 &&
    [...${removable}.querySelectorAll('img')].every(image => image.naturalWidth === 64)`);
  assert.deepEqual(await evaluate(`[${removable}.parentElement.previousElementSibling.textContent,
    ${removable}.previousElementSibling.textContent,
    [...${removable}.querySelectorAll('.astryx-thumbnail')].map(root => [
      root.getAttribute('aria-label'), root.querySelector('img').alt,
      root.querySelector('button').getAttribute('aria-label'),
      root.querySelectorAll('button').length,
      root.querySelector('.astryx-thumbnail__remove').hasAttribute('data-reveal'),
    ])]`), ['Thumbnail — Removable', 'Remove buttons use a fixed scrim on light and dark images',
    removableItems.map(([label, alt]) => [`${label} — ${alt}`, alt, `Remove ${label} — ${alt}`, 1, false])]);
  // Resolve the actual shared tokens, rather than only checking that paints match each other.
  // This verifies fixed paint, not raster parity or image-luminance/APCA behavior.
  assert.deepEqual(await evaluate(`[...${removable}.querySelectorAll('button')].map(button => {
    const probe = document.createElement('span');
    probe.style.cssText = 'background-color:var(--color-overlay);color:var(--color-on-dark)';
    button.append(probe);
    const actual = getComputedStyle(button);
    const expected = getComputedStyle(probe);
    const result = [actual.backgroundColor === expected.backgroundColor,
      actual.color === expected.color, actual.backgroundColor !== 'rgba(0, 0, 0, 0)'];
    probe.remove();
    return result;
  })`), Array.from({length: 4}, () => [true, true, true]));
  // Remove a middle item first: length alone would miss a callback deleting the wrong item.
  const remainingItems = [...removableItems];
  for (const index of [1, 2, 0, 0]) {
    await click(`${removable}.querySelectorAll('button')[${index}]`);
    remainingItems.splice(index, 1);
    await waitFor(`${removable}.querySelectorAll('.astryx-thumbnail').length === ${remainingItems.length}`);
    assert.deepEqual(await evaluate(`[...${removable}.querySelectorAll('img')].map(image => image.alt)`),
      remainingItems.map(([, alt]) => alt));
  }
  assert.equal(await evaluate(`${removable}.textContent.trim()`), 'All removed.');

  const attachments = [
    ['forest-night.jpg', 'Forest at night under a crescent moon'],
    ['misty-valley.jpg', 'Misty mountain valley'],
    ['golden-sunset.jpg', 'Golden sunset over mountains'],
    ['snowy-peaks.jpg', 'Snowy mountain peaks'],
  ];
  assert.deepEqual(await evaluate(`[${gallery}.parentElement.previousElementSibling.textContent,
    ${gallery}.previousElementSibling.textContent]`),
  ['Thumbnail — Gallery', 'Click to preview, dismiss to remove']);
  await waitFor(`[...${gallery}.querySelectorAll('img')].length === 4 &&
    [...${gallery}.querySelectorAll('img')].every(image => image.naturalWidth === 64)`);
  assert.deepEqual(await evaluate(`[...${gallery}.querySelectorAll('.astryx-thumbnail')].map(root => [
    root.getAttribute('aria-label'), root.querySelector('img').alt,
    root.querySelector('.astryx-thumbnail__open').getAttribute('aria-label'),
    root.querySelector('.astryx-thumbnail__remove button').getAttribute('aria-label'),
  ])`), attachments.map(([label, alt]) => [`${label} — ${alt}`, alt, `Open ${label} — ${alt}`, `Remove ${label} — ${alt}`]));
  for (const [index, [label]] of attachments.entries()) {
    await click(`${gallery}.querySelectorAll('.astryx-thumbnail__open')[${index}]`);
    await waitFor(`${gallery}.textContent.trim() === ${JSON.stringify(`Selected: ${label}`)}`);
  }
  // Removing a different item must neither change selection nor invoke Open.
  await click(`${gallery}.querySelector('.astryx-thumbnail__remove button')`);
  await waitFor(`${gallery}.querySelectorAll('.astryx-thumbnail').length === 3`);
  assert.equal(await evaluate(`${gallery}.textContent.trim()`), 'Selected: snowy-peaks.jpg');
  assert.deepEqual(await evaluate(`[...${gallery}.querySelectorAll('img')].map(image => image.alt)`),
    attachments.slice(1).map(([, alt]) => alt));
  const warnings = query('#thumbnail-warnings');
  assert.deepEqual(await evaluate('window.thumbnailWarnings'), []);
  const isDebug = await evaluate(`${warnings}.dataset.debug === 'true'`);
  await evaluate(`${warnings}.click()`);
  const unnamed = query('#thumbnail-unnamed img');
  await waitFor(`${unnamed}?.naturalWidth === 64`);
  if (isDebug) await waitFor('window.thumbnailWarnings.length >= 1');
  assert.deepEqual(await evaluate(`[${unnamed}.alt, ${unnamed}.getAttribute('aria-hidden')]`), ['', 'true']);
  const originalSrc = await evaluate(`${unnamed}.src`);
  await cycle();
  await waitFor(`${unnamed}?.naturalWidth === 64 && ${unnamed}.src !== ${JSON.stringify(originalSrc)}`);
  assert.equal(await evaluate('window.thumbnailWarnings.length'), isDebug ? 1 : 0);
  assert.deepEqual(exceptions, []);
  console.log('Thumbnail: catalog examples, imagery, pointer reveal, tooltip, focus and separate actions passed');
});
