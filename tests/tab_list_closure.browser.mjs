import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8227'});
  const root = "document.getElementById('tab-list-controlled-probe')";
  // Navigation can complete before Dioxus mounts the probe and its strip.
  const strip = `${root}?.querySelector('.astryx-tab-strip')`;
  const first = `${strip}?.querySelector('[data-tab-value=first]')`;
  const last = `${strip}?.querySelector('[data-tab-value=last]')`;
  await waitFor(`${first}?.getAttribute('aria-current') === 'true'`);
  await evaluate(`${last}.click()`);
  await waitFor(`document.getElementById('tab-list-requested').textContent === 'last'`);
  assert.equal(await evaluate("document.getElementById('tab-list-request-count').textContent"), '1',
    'on_change emits exactly one requested value');
  assert.equal(await evaluate(`${first}.getAttribute('aria-current')`), 'true',
    'a callback without parent acceptance does not mutate controlled selection');
  assert.equal(await evaluate(`${last}.getAttribute('aria-current')`), null);
  await evaluate(`${first}.focus()`);
  await waitFor(`${strip}.scrollLeft === 0`);
  await evaluate("document.getElementById('tab-list-select-last').click()");
  await waitFor(`${last}.getAttribute('aria-current') === 'true'`);
  await waitFor(`(() => {
    const viewport = ${strip}.getBoundingClientRect();
    const selected = ${last}.getBoundingClientRect();
    return ${strip}.scrollWidth > ${strip}.clientWidth && ${strip}.scrollLeft > 0 &&
      selected.left >= viewport.left - 1 && selected.right <= viewport.right + 1;
  })()`);
  assert.ok(await evaluate(`document.activeElement === ${first}`),
    'external controlled selection reveals the new tab without stealing existing tab focus');
  assert.equal(await evaluate(`${first}.getAttribute('aria-current')`), null);
  assert.equal(await evaluate("document.getElementById('tab-list-request-count').textContent"), '1',
    'parent value updates do not emit on_change');
  assert.deepEqual(exceptions, []);
  console.log('TabList closure: controlled request/acceptance and selected reveal passed');
});
