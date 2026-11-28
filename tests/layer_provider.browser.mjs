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
  assert.equal(await evaluate(edge('Inherited inset', 'block-end')), '56px');
  assert.equal(await evaluate(edge('Local inset', 'inline-start')), '24px');
  assert.equal(await evaluate(edge('Local inset', 'block-end')), '');
  assert.equal(await evaluate(`${panel('No provider')}.hasAttribute('data-layer-inset')`), false);
  const inherited = panel('Inherited inset');
  const trigger = `document.querySelector('[aria-controls="' + ${inherited}.id + '"]')`;
  const surface = `${inherited}.getBoundingClientRect()`;
  const anchor = `${trigger}.getBoundingClientRect()`;
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  assert.ok(await evaluate(`${surface}.width <= innerWidth - 96 + 1`));

  // Leave room below by viewport bounds alone, but not once the bottom reserve
  // is counted. The wide surface must also shift off the inline-end reserve.
  const height = await evaluate(`${surface}.height`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`!${inherited}.matches(':popover-open')`);
  await evaluate(`Object.assign(${trigger}.style, {
    position: 'fixed', bottom: '${height + 24}px', left: '45vw',
  }); ${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  assert.ok(await evaluate(`${surface}.bottom < ${anchor}.top`), 'bottom reserve flips the panel above');
  assert.ok(await evaluate(`${surface}.right <= innerWidth - 80 + 1`), 'panel clears inline-end in LTR');
  await evaluate(`${root}.dir = 'rtl'`);
  assert.ok(await evaluate(`${surface}.left >= 80 - 1`), 'inline-end reserve follows RTL');

  await evaluate(`${toggle}.click()`);
  await waitFor(`!${inherited}.hasAttribute('data-layer-inset') && !${inherited}.matches(':popover-open')`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${inherited}.matches(':popover-open')`);
  assert.ok(await evaluate(`${surface}.top > ${anchor}.bottom`), 'clearing the reserve restores below placement');
  assert.equal(await evaluate(edge('Local inset', 'inline-start')), '24px');
  assert.deepEqual(exceptions, []);
  console.log('LayerProvider: inherited and replaced edges, sibling isolation, viewport width budget, reserved-edge placement, RTL, and reactive clearing passed');
});
