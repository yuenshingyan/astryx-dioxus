import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// The coordinator serves showcase; standalone runs can still target toolbar_patterns.
// Both mount the same recipes, and neither route may silently skip the assertions.
const is_standalone = Boolean(process.env.TOOLBAR_PATTERNS_URL);
const url = process.env.TOOLBAR_PATTERNS_URL ?? process.env.SHOWCASE_URL;
assert.ok(url, 'Set SHOWCASE_URL or TOOLBAR_PATTERNS_URL to the served example');
const scope = is_standalone ? '' : '#toolbar-patterns ';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url});
  const toolbar = label => `${scope}[role="toolbar"][aria-label="${label}"]`;
  const get = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const bulk = toolbar('Bulk actions');
  await waitFor(`${get(bulk)}?.querySelectorAll('button').length === 3`);
  for (const title of ['Bulk Actions', 'Card Header', 'Sizes', 'Table Filter', 'Tab Navigation']) {
    assert.ok(await evaluate(`Array.from(document.querySelectorAll('${scope}h2')).some(h => h.textContent === ${JSON.stringify(`Toolbar — ${title}`)})`));
  }
  assert.equal(await evaluate(`${get(bulk)}.parentElement.dataset.variant`), 'muted');
  assert.equal(await evaluate(`${get(bulk)}.dataset.size`), 'sm');
  assert.ok(await evaluate(`${get(bulk)}.textContent.includes('3 selected')`));
  assert.deepEqual(await evaluate(`Array.from(${get(bulk)}.querySelectorAll('button'), b => [b.getAttribute('aria-label') || b.textContent.trim(), b.dataset.size])`),
    [['Delete', 'sm'], ['Archive', 'sm'], ['Deselect all', 'sm']]);
  await evaluate(`Array.from(${get(bulk)}.querySelectorAll('button')).find(b => b.textContent.trim() === 'Deselect all').click()`);
  await waitFor(`${get(bulk)} === null`);
  assert.equal(await evaluate(`document.querySelectorAll('${scope}table[aria-label="Users"] tbody tr').length`), 5, 'deselect does not delete rows');
  assert.equal(await evaluate(`document.querySelectorAll('${scope}table[aria-label="Users"] input:checked').length`), 0);
  await evaluate(`document.querySelector('${scope}table[aria-label="Users"] input').click()`);
  await waitFor(`${get(bulk)}?.textContent.includes('1 selected')`);
  assert.equal(await evaluate(`${get(bulk)}.dataset.size`), 'sm', 'remounted batch toolbar keeps its size');

  const card = toolbar('User list actions');
  assert.equal(await evaluate(`${get(`${card} .astryx-toolbar__start h4`)}.textContent`), 'Card title');
  assert.deepEqual(await evaluate(`Array.from(${get(`${card} .astryx-toolbar__end`)}.querySelectorAll('button'), b => b.getAttribute('aria-label'))`), ['Filter', 'Add user']);
  assert.equal(await evaluate(`${get(card)}.closest('nav')`), null, 'contextual controls are not app navigation');
  for (const [action, message] of [['Filter', 'Demo: filters would open here'], ['Add user', 'Demo: an add form would open here']]) {
    await evaluate(`${get(`${card} button[aria-label="${action}"]`)}.click()`);
    await waitFor(`document.body.textContent.includes(${JSON.stringify(message)})`);
  }

  const heights = [];
  for (const [label, size] of [['Small', 'sm'], ['Medium', 'md'], ['Large', 'lg']]) {
    const row = toolbar(`${label} toolbar`);
    assert.equal(await evaluate(`${get(row)}.dataset.size`), size);
    assert.deepEqual(await evaluate(`Array.from(${get(row)}.querySelectorAll('button'), b => b.dataset.size)`), [size, size]);
    const pair = await evaluate(`Array.from(${get(row)}.querySelectorAll('button'), b => b.getBoundingClientRect().height)`);
    assert.ok(pair[0] > 0);
    assert.equal(pair[0], pair[1], 'icon-only and text button share inherited height');
    heights.push(pair[0]);
  }
  assert.ok(heights[0] < heights[1] && heights[1] < heights[2], 'size cascade changes rendered child height');
  assert.deepEqual(exceptions, []);
  console.log('Toolbar closure: contextual recipes, small muted batch actions, card title/icon callbacks, and three inherited child heights passed (not visual parity)');
});
