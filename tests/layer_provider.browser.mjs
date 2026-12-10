import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8279'});
  const root = "document.getElementById('layer-provider-examples')";
  const toggle = `${root}?.querySelector('button')`;
  const panel = name => `${root}.querySelector('[role=dialog][aria-label="${name}"]')`;
  const edge = (name, key) => `${panel(name)}.style.getPropertyValue('--_astryx-layer-inset-${key}')`;
  await waitFor(toggle);
  const bar = "document.getElementById('layer-provider-bottom-bar')";
  assert.equal(await evaluate(`getComputedStyle(${bar}).position`), 'fixed');
  assert.equal(await evaluate(`${bar}.getBoundingClientRect().height`), 56);
  assert.equal(await evaluate(`${bar}.getBoundingClientRect().bottom`), await evaluate('innerHeight'));
  assert.equal(await evaluate(edge('Inherited inset', 'block-end')), '56px');
  assert.equal(await evaluate(edge('Local inset', 'inline-start')), '24px');
  assert.equal(await evaluate(edge('Local inset', 'block-end')), '');
  assert.equal(await evaluate(`${panel('No provider')}.hasAttribute('data-layer-inset')`), false);
  const inherited = panel('Inherited inset');
  const trigger = `document.querySelector('[aria-controls="' + ${inherited}.id + '"]')`;
  const surface = `${inherited}.getBoundingClientRect()`;
  const anchor = `${trigger}.getBoundingClientRect()`;
  const settlePlacement = () => evaluate(
    `new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`,
  );
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  await settlePlacement();
  assert.ok(await evaluate(`${surface}.width <= innerWidth - 96 + 1`));

  assert.ok(await evaluate(`${surface}.right <= innerWidth - 80 + 1`), 'wide panel clears inline-end in LTR');
  await evaluate(`${root}.dir = 'rtl'`);
  await settlePlacement();
  assert.ok(await evaluate(`${surface}.left >= 80 - 1`), 'wide panel clears inline-end in RTL');
  await evaluate(`${root}.dir = 'ltr'`);

  // Isolate the block-axis fallback from inline overflow. At 100vi with an
  // anchor at 45vw, both below AND above can fail horizontally, legitimately
  // selecting the slide fallback instead of the above fallback.
  await evaluate(`${inherited}.style.setProperty('--_popover-width', '240px')`);
  const height = await evaluate(`${surface}.height`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`!${inherited}.matches(':popover-open')`);
  await evaluate(`Object.assign(${trigger}.style, {
    position: 'fixed', bottom: '${height + 24}px', left: '45vw',
  }); ${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  // Native anchor fallback selection is committed during rendering, not when
  // :popover-open first becomes true.
  await settlePlacement();
  assert.ok(await evaluate(`${surface}.bottom < ${anchor}.top`), 'bottom reserve flips the panel above');
  assert.ok(await evaluate(`${surface}.bottom <= ${bar}.getBoundingClientRect().top`), 'flipped layer clears the actual persistent bottom bar');
  assert.ok(await evaluate(`${surface}.right <= innerWidth - 80 + 1`), 'panel clears inline-end in LTR');
  await evaluate(`${root}.dir = 'rtl'`);
  await settlePlacement();
  assert.ok(await evaluate(`${surface}.left >= 80 - 1`), 'inline-end reserve follows RTL');

  await evaluate(`${toggle}.click()`);
  await waitFor(`!${inherited}.hasAttribute('data-layer-inset') && !${inherited}.matches(':popover-open')`);
  assert.equal(await evaluate(bar), null, 'clearing the example reservation removes its bar');
  // Updating the provider rewrites the surface's inline style; preserve the
  // same width so clearing tests only the reservation, not a new width.
  await evaluate(`${inherited}.style.setProperty('--_popover-width', '240px'); ${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  await settlePlacement();
  assert.ok(await evaluate(`${surface}.top > ${anchor}.bottom`), 'clearing the reserve restores below placement');
  assert.equal(await evaluate(edge('Local inset', 'inline-start')), '24px');
  assert.deepEqual(exceptions, []);
  console.log('LayerProvider: inherited and replaced edges, sibling isolation, viewport width budget, reserved-edge placement, RTL, and reactive clearing passed');
});
