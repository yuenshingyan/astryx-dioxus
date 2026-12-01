import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8165'});
  await waitFor(`document.querySelectorAll('#command-list-grouped [role=option]').length === 6`);
  assert.deepEqual(await evaluate(`(() => {
    const examples = document.getElementById('command-palette-list-examples');
    return [...examples.querySelectorAll('h3')].map(heading => heading.textContent);
  })()`), ['CommandPaletteList — Item States', 'CommandPaletteList']);
  assert.deepEqual(await evaluate(`(() => {
    const list = document.getElementById('command-list-basic');
    return [...list.children].map(option => [option.textContent, option.getAttribute('role'),
      option.hasAttribute('data-highlighted'), option.getAttribute('aria-selected'), option.getAttribute('aria-disabled')]);
  })()`), [
    ['Go Home', 'option', false, 'false', null],
    ['Open Settings', 'option', true, 'false', null],
    ['View Profile', 'option', false, 'true', null],
    ['Help (unavailable)', 'option', false, 'false', 'true'],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const list = document.getElementById('command-list-grouped');
    const style = getComputedStyle(list);
    list.scrollTop = list.scrollHeight;
    const listBounds = list.getBoundingClientRect();
    const highlighted = list.querySelector('[data-highlighted]');
    const itemBounds = highlighted.getBoundingClientRect();
    return [style.flexDirection, style.rowGap, style.paddingTop, style.overflowY,
      list.scrollTop > 0, itemBounds.top >= listBounds.top && itemBounds.bottom <= listBounds.bottom,
      highlighted.textContent, list.closest('dialog') === null,
      [...list.querySelectorAll('[role=group]')].map(group => [group.getAttribute('aria-label'),
        [...group.querySelectorAll('[role=option]')].map(option => option.textContent)])];
  })()`), ['column', '2px', '4px', 'auto', true, true, 'Search Files', true, [
    ['Navigation', ['Go Home', 'Open Settings', 'View Profile']],
    ['Actions', ['New File', 'Search Files', 'Save All']],
  ]]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Commands', 'Grouped commands']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'listbox' && node.name?.value === name));
  }
  for (const [name, state] of [['View Profile', 'selected'], ['Help (unavailable)', 'disabled']]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'option' && node.name?.value === name &&
      node.properties?.some(property => property.name === state && property.value?.value === true)));
  }
  await evaluate(`document.querySelector('#command-list-basic [data-value="settings"]').click()`);
  await waitFor(`[...document.querySelectorAll('#command-palette-list-examples [data-toast-announcement]')]
    .some(toast => toast.textContent === 'Demo: settings would open here')`);
  await evaluate(`document.querySelector('#command-list-grouped [data-value="search"]').click()`);
  await waitFor(`[...document.querySelectorAll('#command-palette-list-examples [data-toast-announcement]')]
    .some(toast => toast.textContent === 'Demo: file search would open here')`);
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteList: named standalone lists, item states, grouped scrolling, and preview actions passed');
});
