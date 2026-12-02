import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8166'});
  await send('Page.bringToFront');
  const option = value => `document.querySelector('#command-palette-item-examples [data-value="${value}"]')`;
  const picked = `document.getElementById('command-palette-item-picked')`;
  const basic = `document.getElementById('command-palette-item-basic')`;
  await waitFor(`!!${option('save')} && document.readyState === 'complete'`);
  assert.equal(await evaluate(`${basic}.querySelector('h3').textContent`), 'CommandPaletteItem — Basic');
  assert.deepEqual(await evaluate(`Array.from(${basic}.querySelectorAll('[role=option]'), row => [
    row.dataset.value, row.hasAttribute('data-highlighted'), row.getAttribute('aria-selected'),
    row.getAttribute('aria-disabled'), row.tabIndex,
  ])`), [
    ['new-file', false, 'false', null, -1],
    ['open-recent', true, 'false', null, -1],
    ['save-all', false, 'false', null, -1],
    ['publish', false, 'false', 'true', -1],
  ]);
  const click = async value => {
    const point = await evaluate(`(() => {
      const row = ${option(value)};
      row.scrollIntoView({block: 'center', behavior: 'instant'});
      const {left, top, width, height} = row.getBoundingClientRect();
      const x = left + width / 2;
      const y = top + height / 2;
      return {x, y, hitsRow: row.contains(document.elementFromPoint(x, y))};
    })()`);
    const {x, y, hitsRow} = point;
    assert.ok(hitsRow, `pointer must hit ${value}`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  await click('new-file');
  await waitFor(`${picked}.textContent === 'new-file'`);
  await click('publish');
  assert.equal(await evaluate(`new Promise(resolve => requestAnimationFrame(() =>
    requestAnimationFrame(() => resolve(${picked}.textContent))))`), 'new-file');
  assert.equal(await evaluate(`${option('save')}.querySelectorAll('kbd').length`), 2);
  assert.equal(await evaluate(`${option('save')}.tabIndex`), -1);
  assert.deepEqual(await evaluate(`['ArrowDown', 'ArrowUp', 'Enter', ' '].flatMap(key =>
    ['keydown', 'keyup'].map(type => ${option('save')}.dispatchEvent(
      new KeyboardEvent(type, {key, bubbles: true, cancelable: true}))))`),
    Array(8).fill(true), 'standalone options must not consume navigation or activation keys');
  assert.deepEqual(await evaluate(`new Promise(resolve => requestAnimationFrame(() =>
    requestAnimationFrame(() => resolve([${picked}.textContent,
      ${option('save')}.hasAttribute('data-highlighted'), ${option('save')}.getAttribute('aria-selected')]))))`),
    ['new-file', false, 'false']);
  await click('save');
  await waitFor(`${picked}.textContent === 'save' && ${option('save')}.getAttribute('aria-selected') === 'true'`);
  assert.equal(await evaluate(`${option('save')}.hasAttribute('data-highlighted')`), false);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'option' && node.name?.value === 'Publish (disabled)' && node.properties?.some(property => property.name === 'disabled' && property.value?.value === true)));
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteItem: Basic example, pointer selection, and independent option states passed');
});
