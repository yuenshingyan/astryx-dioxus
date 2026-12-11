import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Contract/geometry checks only. This suite is not a pinned raster comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8329'});
  const controls = "[...document.querySelectorAll('#selector-examples .astryx-rich-selector__trigger')]";
  await waitFor(`${controls}.length >= 12`);
  await evaluate('document.fonts.ready');
  const named = name => `${controls}.find(button => document.getElementById(button.getAttribute('aria-labelledby'))?.textContent === ${JSON.stringify(name)})`;
  const calendar = named('Calendar view');
  const density = named('Density');
  const department = named('Department');
  assert.deepEqual(await evaluate(`${controls}.map(button => button.parentElement.dataset.size).filter(size => size !== 'md')`), []);
  assert.equal(await evaluate(`getComputedStyle(${calendar}).backgroundColor`), 'rgba(0, 0, 0, 0)');
  assert.equal(await evaluate(`${calendar}.parentElement.dataset.variant`), 'ghost');
  assert.equal(await evaluate(`${department}.parentElement.dataset.variant`), 'input');
  assert.equal(await evaluate(`getComputedStyle(${department}).borderTopStyle`), 'solid');
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${department}).borderTopWidth) > 0`));
  assert.ok(await evaluate(`Math.abs(${department}.getBoundingClientRect().height - parseFloat(getComputedStyle(${department}.parentElement).getPropertyValue('--size-element-md'))) < 1`));

  const statuses = await evaluate(`${controls}.filter(button => button.parentElement.dataset.status).map(button => ({
    severity: button.parentElement.dataset.status,
    invalid: button.getAttribute('aria-invalid'),
    descriptions: (button.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean).map(id => {
      const node = document.getElementById(id);
      return node ? {text: node.textContent, role: node.getAttribute('role'), placement: node.dataset.variant ?? null} : null;
    }),
  }))`);
  assert.equal(statuses.length, 4);
  assert.ok(statuses.every(status => status.descriptions.every(Boolean)), 'all description references resolve');
  assert.deepEqual(statuses.map(status => status.severity), ['warning', 'error', 'warning', 'success']);
  assert.deepEqual(statuses.map(status => status.invalid), [null, 'true', null, null]);
  assert.equal(statuses[0].descriptions[0].role, 'tooltip');
  assert.equal(statuses[0].descriptions[0].text, 'This setting affects all users');
  assert.equal(statuses[1].descriptions[0].placement, 'attached');
  assert.equal(statuses[1].descriptions[0].text, 'Please select a role');
  assert.equal(statuses[2].descriptions[0].placement, 'attached');
  assert.equal(statuses[2].descriptions[0].text, 'Viewer has limited access');
  assert.deepEqual(statuses[3].descriptions, [], 'message-free success has no dangling description');
  assert.ok(await evaluate(`!${density}.querySelector('.astryx-rich-selector__chevron')`));

  await evaluate(`${calendar}.click()`);
  await waitFor(`${calendar}.getAttribute('aria-expanded') === 'true'`);
  const rows = `${calendar}.parentElement.querySelectorAll('[role=option]')`;
  const geometry = await evaluate(`[...${rows}].map(row => {
    const content = row.querySelector('.astryx-rich-selector__row-content');
    const children = [...row.children];
    const selected = row.getAttribute('aria-selected') === 'true';
    const bounds = row.getBoundingClientRect();
    const value = content.getBoundingClientRect();
    return {selected, children: children.length, contentFirst: children[0] === content,
      width: value.width, available: bounds.width - parseFloat(getComputedStyle(row).paddingLeft) - parseFloat(getComputedStyle(row).paddingRight),
      markWidth: selected ? children.at(-1).getBoundingClientRect().width : 0};
  })`);
  assert.equal(geometry.length, 3);
  assert.equal(geometry.filter(row => row.selected).length, 1);
  for (const row of geometry) {
    assert.ok(row.contentFirst, 'default indicator is at the logical end');
    if (row.selected) {
      assert.equal(row.children, 2);
      assert.ok(row.markWidth > 0, 'selected mark occupies space');
      assert.ok(row.width < row.available, 'selected content leaves room for the end mark');
    } else {
      assert.equal(row.children, 1, 'empty indicator creates no layout child');
      assert.ok(Math.abs(row.width - row.available) < 1, 'unselected content takes the full inner row width with no reserved mark/gap');
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Selector closure: default size, input/ghost paint, status descriptions, end-mark order and absent-mark geometry passed');
});
