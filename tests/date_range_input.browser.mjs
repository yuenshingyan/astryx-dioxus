import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8328'});
  const root = `document.querySelector('#date-range-input-examples .astryx-date-range-input-field')`;
  const trigger = `${root}.querySelector('.astryx-date-range-input__trigger')`;
  const panel = `${root}.querySelector('[role=dialog]')`;
  const clear = `${root}.querySelector('button[aria-label="Clear Date range"]')`;
  const output = `document.getElementById('date-range-value').textContent`;
  const day = iso => `${panel}.querySelector('[data-range-day="${iso}"]')`;
  const click = selector => evaluate(`${selector}.click()`);

  await waitFor(`${root} && ${trigger}`);
  assert.equal(await evaluate(`${trigger}.textContent`), 'Select date range');
  assert.equal(await evaluate(`${root}.querySelectorAll('input').length`), 0);
  await click(trigger);
  await waitFor(`${panel}.matches(':popover-open') && ${panel}.querySelectorAll('[role=grid]').length === 2`);
  const presets = `${panel}.querySelectorAll('.astryx-date-range-input__preset')`;
  assert.deepEqual(await evaluate(`Array.from(${presets}, el => el.textContent)`), ['Last 7 days', 'Last 30 days']);
  await click(`${presets}[0]`);
  await waitFor(`${output} === '2026-06-24 to 2026-06-30' && !${panel}.matches(':popover-open')`);

  await click(trigger);
  await waitFor(`${day('2026-06-23')} && ${day('2026-06-24')}`);
  await click(day('2026-06-24'));
  assert.equal(await evaluate(output), '2026-06-24 to 2026-06-30');
  await click(day('2026-06-23'));
  await waitFor(`${output} === '2026-06-23 to 2026-06-24' && ${clear}`);

  const toggle = "document.getElementById('date-range-toggle-loading')";
  await evaluate(`${trigger}.focus(); ${toggle}.click()`);
  await waitFor(`${trigger}.getAttribute('aria-busy') === 'true' && !${clear}`);
  assert.ok(await evaluate(`document.activeElement === ${trigger} && !${trigger}.disabled`));
  assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-spinner[aria-hidden=true]').length`), 1);
  await click(trigger);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'false');
  await click(toggle);
  await waitFor(`${clear} && !${trigger}.hasAttribute('aria-busy')`);
  await click(clear);
  await waitFor(`${output} === 'No range selected' && document.activeElement === ${trigger}`);
  assert.deepEqual(exceptions, []);
  console.log('DateRangeInput: trigger, presets, calendar selection, loading and clearing passed');
});
