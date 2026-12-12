import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8328'});
  const field = label => `Array.from(document.querySelectorAll('#date-range-input-examples .astryx-date-range-input-field')).find(el => el.querySelector('.astryx-date-range-input__trigger')?.getAttribute('aria-label')?.startsWith(${JSON.stringify(`${label}: `)}))`;
  const report = field('Report period');
  const trigger = `${report}.querySelector('.astryx-date-range-input__trigger')`;
  const panel = `${report}.querySelector('[role=dialog]')`;
  const presets = `${panel}.querySelectorAll('.astryx-date-range-input__preset')`;
  const summary = `${report}.previousElementSibling.textContent`;
  const click = selector => evaluate(`${selector}.click()`);
  await waitFor(`${report} && ${trigger}`);
  assert.equal(await evaluate(summary), 'No range selected');
  const choices = [
    ['Last 7 days', '2026-06-24'],
    ['Last 14 days', '2026-06-17'],
    ['Last 30 days', '2026-06-01'],
    ['Last 90 days', '2026-04-02'],
  ];
  for (const [index, [label, start]] of choices.entries()) {
    await click(trigger);
    await waitFor(`${panel}.matches(':popover-open') && ${presets}.length === 4`);
    assert.deepEqual(await evaluate(`Array.from(${presets}, el => el.textContent)`), choices.map(([name]) => name));
    assert.equal(await evaluate(`${presets}[${index}].textContent`), label);
    assert.equal(await evaluate(`${presets}[${index}].getAttribute('aria-disabled')`), null);
    assert.equal(await evaluate(`${presets}[${index}].closest('[role=group]').getAttribute('aria-label')`), 'Preset date ranges');
    await click(`${presets}[${index}]`);
    await waitFor(`${summary} === '${start} → 2026-06-30' && !${panel}.matches(':popover-open')`);
    assert.equal(await evaluate(`${trigger}.textContent`), `${start} – 2026-06-30`);
    await waitFor(`document.activeElement === ${trigger}`);
    await click(trigger);
    await waitFor(`${panel}.matches(':popover-open') && ${presets}[${index}].getAttribute('aria-current') === 'true'`);
    assert.equal(await evaluate(`${panel}.querySelectorAll('[aria-current=true]').length`), 1);
    await click(trigger);
    await click(`${report}.querySelector('button[aria-label="Clear Report period"]')`);
    await waitFor(`${summary} === 'No range selected'`);
  }

  // Status is caller-owned: clearing a range must not silently discard validation.
  for (const [label, severity, start, end, message] of [
    ['Booking period', 'error', '2026-01-01', '2026-01-31', 'Selected dates are no longer available'],
    ['Preferred period', 'warning', '2026-06-01', '2026-06-30', 'High demand — limited availability'],
    ['Confirmed period', 'success', '2026-03-01', '2026-03-31', 'Dates confirmed and available'],
  ]) {
    const root = field(label);
    const button = `${root}.querySelector('.astryx-date-range-input__trigger')`;
    assert.equal(await evaluate(`${button}.textContent`), `${start} – ${end}`);
    assert.equal(await evaluate(`${root}.querySelector('.astryx-date-range-input').dataset.status`), severity);
    assert.equal(await evaluate(`${button}.getAttribute('aria-invalid')`), severity === 'error' ? 'true' : null);
    const descriptions = `(${button}.getAttribute('aria-describedby') || '').split(/\\s+/).map(id => document.getElementById(id)?.textContent)`;
    assert.ok((await evaluate(descriptions)).some(text => text?.includes(message)));
    await click(`${root}.querySelector('button[aria-label="Clear ${label}"]')`);
    await waitFor(`${button}.textContent === 'Select date range'`);
    assert.equal(await evaluate(`${root}.querySelector('.astryx-date-range-input').dataset.status`), severity);
    assert.ok((await evaluate(descriptions)).some(text => text?.includes(message)));
    await click(button);
    await waitFor(`${root}.querySelector('[role=dialog]').matches(':popover-open')`);
    await click(button);
  }
  assert.deepEqual(exceptions, []);
  console.log('DateRangeInput closure: all report presets and three caller-owned validation states passed');
});
