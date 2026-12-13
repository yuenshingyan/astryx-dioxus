import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const count = `document.getElementById('rust-overflow-count')?.textContent`;
  const labels = `Array.from(document.querySelectorAll('#rust-overflow-visible > span'), el => el.textContent)`;
  await waitFor(`${count} === '2'`);
  assert.deepEqual(await evaluate(labels), ['Alpha', 'Beta']);
  assert.deepEqual(await evaluate(`(() => {
    const measure = document.getElementById('rust-overflow-measure');
    return [measure.inert, measure.getAttribute('aria-hidden'), getComputedStyle(measure).visibility,
      Array.from(measure.children, el => el.offsetWidth)];
  })()`), [true, 'true', 'hidden', [48, 34, 26]]);

  await evaluate(`document.getElementById('rust-overflow-grow').click()`);
  await waitFor(`${count} === '3'`);
  assert.deepEqual(await evaluate(labels), ['Alpha', 'Beta', 'Gamma']);
  await evaluate(`document.getElementById('rust-overflow-shrink').click()`);
  await waitFor(`${count} === '1'`);
  assert.deepEqual(await evaluate(labels), ['Alpha']);

  await evaluate(`document.getElementById('rust-overflow-toggle').click()`);
  await waitFor(`!document.getElementById('rust-overflow-owner')`);
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  await evaluate(`document.getElementById('rust-overflow-toggle').click()`);
  await waitFor(`${count} === '2'`);
  assert.deepEqual(await evaluate(labels), ['Alpha', 'Beta']);
  assert.deepEqual(exceptions, []);
  console.log('useOverflow: live Rust/WASM bindings, shared computation, resize and owner remount passed');
});
