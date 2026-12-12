import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8193'});
  await waitFor(`document.getElementById('toolbar-share')?.tabIndex === -1`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#toolbar-three button'), b => b.tabIndex)`), [0, -1, -1]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(n => n.role?.value === 'toolbar' && n.name?.value === 'Document actions'));
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
  };
  await evaluate(`document.getElementById('toolbar-edit').focus()`);
  await press('ArrowDown', 40);
  assert.equal(await evaluate(`document.activeElement.id`), 'toolbar-edit', 'horizontal navigation ignores the vertical axis');
  await press('ArrowRight', 39);
  await waitFor(`document.activeElement.id === 'toolbar-share'`);
  await evaluate(`document.getElementById('toolbar-three').dir = 'rtl'`);
  await press('ArrowLeft', 37);
  await waitFor(`document.activeElement.id === 'toolbar-export'`);

  // Home and End should land on the first and last enabled controls, respectively.
  await evaluate(`document.getElementById('toolbar-three').removeAttribute('dir')`);
  for (const [key, code, disabled, start] of [
    ['Home', 36, 'toolbar-edit', 'toolbar-export'],
    ['End', 35, 'toolbar-export', 'toolbar-edit'],
  ]) {
    await evaluate(`{
      document.getElementById('${disabled}').disabled = true;
      document.getElementById('${start}').focus();
    }`);
    assert.equal(await evaluate(`document.activeElement.id`), start);
    await press(key, code);
    await waitFor(`document.activeElement.id === 'toolbar-share'`);
    assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#toolbar-three button'))
      .filter(button => !button.disabled && button.tabIndex === 0).map(button => button.id)`), ['toolbar-share']);
    await evaluate(`document.getElementById('${disabled}').disabled = false`);
  }

  const vertical = `document.querySelector('[aria-label="Layout actions"]')`;
  await evaluate(`${vertical}.querySelector('button').focus()`);
  await press('ArrowRight', 39);
  assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Align', 'vertical navigation ignores the horizontal axis');
  await press('ArrowDown', 40);
  assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Distribute');
  await press('ArrowUp', 38);
  assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Align');

  const three = `document.getElementById('toolbar-three')`;
  const laneBoxes = `Array.from(${three}.children, lane => lane.getBoundingClientRect())`;
  await evaluate(`${three}.style.inlineSize = '600px'`);
  assert.ok(await evaluate(`(() => {
    const row = ${three}.getBoundingClientRect();
    const [start, center, end] = ${laneBoxes};
    return Math.abs(center.x + center.width / 2 - row.x - row.width / 2) < 1
      && Math.max(start.top, center.top, end.top) < Math.min(start.bottom, center.bottom, end.bottom);
  })()`), 'wide lanes share one line with the heading centered');
  await evaluate(`${three}.style.inlineSize = '150px'`);
  assert.ok(await evaluate(`(() => {
    const [start, , end] = ${laneBoxes};
    return end.top >= start.bottom;
  })()`), 'the end lane wraps rather than covering the heading');

  await evaluate(`${three}.style.inlineSize = '600px'; ${three}.dir = 'rtl'`);
  assert.ok(await evaluate(`(() => {
    const row = ${three}.getBoundingClientRect();
    const [start, center, end] = ${laneBoxes};
    return Math.abs(center.x + center.width / 2 - row.x - row.width / 2) < 1
      && Math.max(start.top, center.top, end.top) < Math.min(start.bottom, center.bottom, end.bottom)
      && start.x > end.x;
  })()`), 'lanes unwrap, the heading re-centers, and logical start/end reverse in RTL');
  await evaluate(`${three}.style.removeProperty('inline-size'); ${three}.removeAttribute('dir')`);

  if (process.env.TOOLBAR_PATTERNS_URL) {
    await send('Page.navigate', {url: process.env.TOOLBAR_PATTERNS_URL});
    await verifyPatterns({evaluate, waitFor});
  }
  assert.deepEqual(exceptions, []);
  console.log('Toolbar: named role, roving tab stop, RTL, Home/End, vertical navigation and lane geometry passed');
});

async function verifyPatterns({evaluate, waitFor}) {
  const get = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const click = selector => evaluate(`${get(selector)}.click()`);
  const toolbar = label => `[role="toolbar"][aria-label="${label}"]`;
  await waitFor(`${get(toolbar('Job filters'))} !== null`);
  const names = await evaluate(`Array.from(document.querySelectorAll('h2'), heading => heading.textContent)`);
  for (const title of ['Bulk Actions', 'Card Header', 'Sizes', 'Table Filter', 'Three Slot', 'Tab Navigation']) {
    assert.ok(names.includes(`Toolbar — ${title}`), `missing named pattern: ${title}`);
  }
  for (const [label, size] of [['Small', 'sm'], ['Medium', 'md'], ['Large', 'lg']]) {
    assert.deepEqual(await evaluate(`Array.from(${get(toolbar(`${label} toolbar`))}.querySelectorAll('button'), b => b.dataset.size)`), [size, size]);
  }
  const bulk = toolbar('Bulk actions');
  assert.equal(await evaluate(`${get(bulk)}.parentElement.dataset.variant`), 'muted');
  assert.equal(await evaluate(`${get(bulk)}.dataset.size`), 'sm');
  await click(`${bulk} button[aria-label="Archive"]`);
  await waitFor(`${get(bulk)} === null`);
  assert.equal(await evaluate(`Array.from(document.querySelectorAll('td')).filter(cell => cell.textContent === 'Archived').length`), 3);

  await click(`${toolbar('User list actions')} button[aria-label="Filter"]`);
  await waitFor(`document.body.textContent.includes('Demo: filters would open here')`);
  const tab = `${toolbar('Section navigation')} [data-tab-value="Analytics"]`;
  await click(tab);
  await waitFor(`${get(tab)}.getAttribute('aria-current') === 'true'`);
  await click(`${toolbar('Section navigation')} button[aria-label="New item"]`);
  await waitFor(`document.body.textContent.includes('Demo: a new item form would open here')`);
  await evaluate(`Array.from(${get(toolbar('Document toolbar'))}.querySelectorAll('button'))
    .find(button => button.textContent.trim() === 'Save').click()`);
  await waitFor(`document.body.textContent.includes('Demo: your changes would be saved here')`);

  const filters = toolbar('Job filters');
  const row = `${filters} .astryx-overflow-list__row`;
  const fold = `${row} .toolbar-filter-demo__fold`;
  const count = `${filters} [role="status"]`;
  const search = `${filters} input`;
  const setValue = (selector, value, event) => evaluate(`(() => {
    const control = ${get(selector)};
    control.value = ${JSON.stringify(value)};
    control.dispatchEvent(new Event('${event}', {bubbles: true}));
  })()`);
  await waitFor(`document.querySelectorAll('${row} > div select').length === 3`);
  const status = `${row} > div select`;
  assert.ok(await evaluate(`(() => {
    const control = ${get(status)};
    control.focus();
    return control.tabIndex === 0 && control.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Home', bubbles: true, cancelable: true,
    })) && document.activeElement === control;
  })()`), 'native selectors retain their tab stop and selection keys');
  await setValue(status, 'Overdue', 'change');
  await waitFor(`${get(count)}.textContent === '1 of 5'`);
  await setValue(search, 'not a matching job', 'input');
  await waitFor(`${get(count)}.textContent === '0 of 5'`);
  await click(`${filters} .astryx-link`);
  await waitFor(`${get(count)}.textContent === '5 of 5'`);

  await evaluate(`${get(filters)}.style.inlineSize = '200px'`);
  await waitFor(`${get(fold)} !== null`);
  const visible = await evaluate(`Array.from(document.querySelectorAll('${row} > div select'),
    select => select.querySelector('option[value="any"]').textContent)`);
  assert.deepEqual(visible, ['Status', 'Priority', 'Customer'].slice(0, visible.length));
  assert.equal(await evaluate(`${get(fold)}.textContent.trim()`), `+${3 - visible.length}`);
  await click(fold);
  const folded = `${row} [popover]:popover-open`;
  await waitFor(`${get(folded)} !== null`);
  assert.equal(await evaluate(`${get(folded)}.querySelectorAll('select').length`), 3 - visible.length);
  const lastClause = `${folded} .toolbar-filter-demo__panel > div:last-child select`;
  await setValue(lastClause, 'Northgate Dental', 'change');
  await waitFor(`${get(count)}.textContent === '2 of 5'`);
  if (await evaluate(`${get(folded)} !== null`)) await click(fold);
  await waitFor(`${get(folded)} === null`);
  await click(`${filters} .astryx-link`);
  await waitFor(`${get(count)}.textContent === '5 of 5'`);
  await evaluate(`${get(filters)}.style.removeProperty('inline-size')`);
  await waitFor(`document.querySelectorAll('${row} > div select').length === 3 && ${get(fold)} === null`);

  await click(`${filters} button[aria-label="View options"]`);
  const picker = `${filters} [popover]:popover-open[aria-label="View options"]`;
  await waitFor(`${get(picker)} !== null`);
  await click(`${picker} input[type="checkbox"]`);
  await waitFor(`document.querySelector('table[aria-label="Jobs"] th')?.textContent.trim() === 'Customer'`);
  console.log('Toolbar patterns: named examples, bulk archive, card actions, sizes, tabs, and table filtering passed');
}
