import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const table = `document.querySelector('#table-multi-sort-orders table')`;
  const summary = `document.getElementById('table-order-sort').textContent`;
  const customer = `${table}.tHead.rows[0].cells[1].querySelector('button')`;
  const total = `${table}.tHead.rows[0].cells[2].querySelector('button')`;
  const sort = button => `${button}.closest('th').getAttribute('aria-sort')`;
  const rows = table => `Array.from(${table}.tBodies[0].rows, row => row.cells[0].textContent)`;
  const click = (button, shiftKey) => evaluate(`${button}.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, shiftKey: ${shiftKey}}))`);
  const expectOrder = async (label, ...ids) => {
    await waitFor(`${summary} === ${JSON.stringify(`Sorted by: ${label}`)}`);
    assert.deepEqual(await evaluate(rows(table)), ids.map(String));
  };

  await waitFor(`!!${table}?.tBodies[0]?.rows.length`);
  await expectOrder('none', 1042, 1043, 1044, 1045, 1046, 1047, 1048);
  assert.equal(await evaluate(sort(customer)), null);
  assert.equal(await evaluate(sort(total)), null);

  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${customer}.focus()`);
  const enter = {key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13};
  await send('Input.dispatchKeyEvent', {type: 'keyDown', ...enter, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', ...enter});
  await expectOrder('customer ascending', 1043, 1045, 1048, 1044, 1047, 1042, 1046);
  assert.equal(await evaluate(`document.activeElement === ${customer}`), true);

  await click(total, true);
  await expectOrder('customer ascending, then total ascending', 1045, 1048, 1043, 1044, 1047, 1046, 1042);
  assert.equal(await evaluate(sort(customer)), 'ascending');
  assert.equal(await evaluate(sort(total)), 'ascending');
  const priorityIds = await evaluate(`[${customer}, ${total}].map(button => button.getAttribute('aria-describedby'))`);
  assert.ok(priorityIds.every(Boolean));
  assert.notEqual(...priorityIds);
  for (const [index, id] of priorityIds.entries()) {
    const target = `document.getElementById(${JSON.stringify(id)})`;
    assert.equal(await evaluate(`${target}.hidden`), true);
    assert.equal(await evaluate(`${target}.textContent`), `Sort priority ${index + 1} of 2`);
  }
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [label, rank] of [['Customer', 1], ['Total ($)', 2]]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' &&
      node.name?.value === label && node.description?.value === `Sort priority ${rank} of 2`));
  }

  await click(total, true);
  await expectOrder('customer ascending, then total descending', 1043, 1048, 1045, 1047, 1044, 1042, 1046);
  assert.equal(await evaluate(sort(total)), 'descending');
  await click(total, true);
  await expectOrder('customer ascending', 1043, 1045, 1048, 1044, 1047, 1042, 1046);
  assert.equal(await evaluate(sort(total)), null);
  assert.deepEqual(await evaluate(`[${customer}, ${total}].map(button => button.getAttribute('aria-describedby'))`), [null, null]);
  assert.ok(await evaluate(`${JSON.stringify(priorityIds)}.every(id => !document.getElementById(id))`));
  await click(total, false);
  await expectOrder('total ascending', 1046, 1045, 1044, 1048, 1042, 1043, 1047);
  assert.equal(await evaluate(sort(customer)), null);

  const locale = `document.getElementById('table-sort-locale')`;
  const labels = rows(`${locale}.querySelector('table')`);
  assert.deepEqual(await evaluate(labels), ['Item 2', 'Item 10', 'z', 'ä']);
  await evaluate(`${locale}.querySelector('button').click()`);
  await waitFor(`${labels}.join(',') === 'ä,Item 2,Item 10,z'`);
  assert.deepEqual(await evaluate(labels), ['ä', 'Item 2', 'Item 10', 'z']);
  const localeHeader = `${locale}.querySelector('thead button')`;
  await evaluate(`${localeHeader}.click()`);
  await waitFor(`${sort(localeHeader)} === 'descending'`);
  assert.deepEqual(await evaluate(labels), ['z', 'Item 10', 'Item 2', 'ä']);
  // Change only the provider locale while keeping descending sort active.
  await evaluate(`${locale}.querySelector('button').click()`);
  await waitFor(`${labels}.join(',') === 'ä,z,Item 10,Item 2'`);
  assert.deepEqual(await evaluate(labels), ['ä', 'z', 'Item 10', 'Item 2']);
  assert.equal(await evaluate(sort(localeHeader)), 'descending');
  await evaluate(`${localeHeader}.click()`);
  await waitFor(`${sort(localeHeader)} === null`);
  assert.deepEqual(await evaluate(labels), ['z', 'ä', 'Item 10', 'Item 2']);
  assert.deepEqual(exceptions, []);
});
