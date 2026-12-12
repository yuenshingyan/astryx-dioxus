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
    const basic = document.getElementById('command-list-basic');
    return [style.flexDirection, style.rowGap, style.paddingTop, style.overflowY,
      list.className === basic.className && list.getAttribute('role') === basic.getAttribute('role'),
      list.scrollTop > 0, itemBounds.top >= listBounds.top && itemBounds.bottom <= listBounds.bottom,
      highlighted.textContent, list.closest('dialog, [role=dialog]') === null,
      [...list.children].map(group => [group.getAttribute('role'), group.getAttribute('aria-label'),
        [...group.querySelectorAll(':scope > [role=option]')].map(option => option.textContent)])];
  })()`), ['column', '2px', '4px', 'auto', true, true, true, 'Search Files', true, [
    ['group', 'Navigation', ['Go Home', 'Open Settings', 'View Profile']],
    ['group', 'Actions', ['New File', 'Search Files', 'Save All']],
  ]]);
  const {root} = await send('DOM.getDocument');
  const {nodes} = await send('Accessibility.getFullAXTree');
  async function accessibleNode(selector, role, name) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {node: {backendNodeId}} = await send('DOM.describeNode', {nodeId});
    const node = nodes.find(node => node.backendDOMNodeId === backendNodeId);
    assert.deepEqual([node?.ignored, node?.role?.value, node?.name?.value], [false, role, name], selector);
    return node;
  }
  await accessibleNode('#command-list-basic', 'listbox', 'Commands');
  await accessibleNode('#command-list-grouped', 'listbox', 'Grouped commands');
  for (const [value, name, state] of [
    ['profile', 'View Profile', 'selected'], ['help', 'Help (unavailable)', 'disabled'],
  ]) {
    const node = await accessibleNode(`#command-list-basic > [data-value="${value}"]`, 'option', name);
    assert.equal(node.properties?.find(property => property.name === state)?.value?.value, true, `${name}: ${state}`);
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
