import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Controlled-only regression: the caller deliberately withholds each new value.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8156'});
  const node = id => `document.getElementById(${JSON.stringify(id)})`;
  const pressed = id => `${node(`toggle-deferred-${id}`)}.getAttribute('aria-pressed')`;
  const click = id => evaluate(`${node(id)}.click()`);
  const text = id => `${node(id)}.textContent`;
  await waitFor(`${node('toggle-group-controlled')} !== null`);
  await evaluate(`${node('toggle-group-controlled')}.open = true`);

  assert.deepEqual(await evaluate(`[${pressed('grid')}, ${pressed('list')}]`), ['true', 'false'],
    'group value overrides contradictory member is_pressed props');
  await click('toggle-deferred-grid');
  await waitFor(`${text('toggle-single-request')} === 'Some(None)'`);
  assert.equal(await evaluate(pressed('grid')), 'true', 'no optimistic single deselection');
  assert.equal(await evaluate(`${node('toggle-deferred-grid')}.hasAttribute('aria-busy')`), false);
  assert.equal(await evaluate(text('toggle-member-events')), '0', 'no member callback or Action');
  await click('toggle-apply-single');
  await waitFor(`${pressed('grid')} === 'false' && ${pressed('list')} === 'false'`);
  await click('toggle-deferred-list');
  await waitFor(`${text('toggle-single-request')} === 'Some(Some("list"))'`);
  assert.equal(await evaluate(pressed('list')), 'false', 'selection waits for caller value');
  await click('toggle-apply-single');
  await waitFor(`${pressed('list')} === 'true'`);
  const previous = await evaluate(text('toggle-single-request'));
  await click('toggle-deferred-disabled');
  assert.equal(await evaluate(text('toggle-single-request')), previous, 'disabled member is inert');
  assert.equal(await evaluate(pressed('disabled')), 'false');

  await click('toggle-deferred-italic');
  await waitFor(`${text('toggle-multiple-request')} === 'Some(["bold", "italic"])'`);
  assert.deepEqual(await evaluate(`[${pressed('bold')}, ${pressed('italic')}]`), ['true', 'false'],
    'multiple append request does not mutate controlled selection');
  await click('toggle-apply-multiple');
  await waitFor(`${pressed('bold')} === 'true' && ${pressed('italic')} === 'true'`);
  await click('toggle-deferred-bold');
  await waitFor(`${text('toggle-multiple-request')} === 'Some(["italic"])'`);
  assert.equal(await evaluate(pressed('bold')), 'true', 'multiple removal also waits for caller');
  await click('toggle-apply-multiple');
  await waitFor(`${pressed('bold')} === 'false' && ${pressed('italic')} === 'true'`);
  assert.equal(await evaluate(text('toggle-member-events')), '0');
  assert.deepEqual(exceptions, []);
  console.log('ToggleButtonGroup closure: exact requests, caller-owned state, member isolation and disabled inertia passed');
});
