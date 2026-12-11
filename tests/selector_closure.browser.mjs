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
  await evaluate(`${calendar}.click()`);

  const root = "document.querySelector('#selector-contract-fixtures .astryx-rich-selector')";
  const button = `${root}.querySelector('.astryx-rich-selector__trigger')`;
  const toggle = id => evaluate(`document.getElementById('selector-contract-${id}').click()`);
  const data = () => evaluate("Array.from(new FormData(document.getElementById('selector-contract-form')))");
  const request = "document.getElementById('selector-contract-request').textContent";
  const clear = `${root}.querySelector('.astryx-rich-selector__clear button')`;
  await waitFor(button);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);

  // The caller can reject either a selected value or null; no uncontrolled fallback.
  await toggle('reject');
  await evaluate(`${button}.click()`);
  await waitFor(`${root}.dataset.open === 'true'`);
  await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
  await waitFor(`${request} === 'Viewer' && ${root}.dataset.open === 'false'`);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);
  await evaluate(`${clear}.click()`);
  await waitFor(`${request} === 'null'`);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);
  await toggle('reject');
  await evaluate(`${clear}.click()`);
  await waitFor(`${root}.querySelector('input[type=hidden]').value === ''`);
  assert.deepEqual(await data(), [['contract-role', '']]);
  assert.equal(await evaluate(`${clear} === null`), true);
  await evaluate(`${button}.click()`);
  await waitFor(`${root}.dataset.open === 'true'`);
  await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
  await waitFor(`${root}.querySelector('input[type=hidden]').value === 'Viewer'`);
  assert.deepEqual(await data(), [['contract-role', 'Viewer']]);

  await toggle('readonly');
  await waitFor(`${button}.getAttribute('aria-readonly') === 'true'`);
  assert.equal(await evaluate(`${button}.getAttribute('role')`), 'combobox');
  assert.equal(await evaluate(`${root}.querySelector('[role=listbox], .astryx-rich-selector__clear, .astryx-rich-selector__chevron')`), null);
  assert.equal(await evaluate(`getComputedStyle(${button}).opacity`), '1');
  assert.equal(await evaluate(`getComputedStyle(${button}.querySelector('.astryx-rich-selector__value')).opacity`), '1');
  await evaluate(`${button}.focus(); ${button}.click()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  assert.ok(await evaluate(`document.activeElement === ${button} && ${root}.dataset.open === 'false'`));
  assert.deepEqual(await data(), [['contract-role', 'Viewer']]);

  await toggle('disabled');
  await waitFor(`${button}.getAttribute('aria-disabled') === 'true'`);
  assert.equal(await evaluate(`${button}.hasAttribute('aria-readonly') || ${button}.disabled`), false);
  await evaluate(`${button}.focus(); ${button}.click()`);
  for (const key of ['Enter', ' ', 'ArrowDown']) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key});
  }
  assert.ok(await evaluate(`document.activeElement === ${button} && ${root}.dataset.open === 'false'`));
  assert.deepEqual(await data(), []);
  const tooltip = `document.getElementById(${button}.getAttribute('aria-describedby'))`;
  await waitFor(`${tooltip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${tooltip}.textContent`), 'Permission required');
  await evaluate(`${button}.blur()`);
  await waitFor(`!${tooltip}.matches(':popover-open')`);
  const bounds = await evaluate(`(() => { ${button}.scrollIntoView({block:'center'}); const r = ${button}.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...bounds});
  await waitFor(`${tooltip}.matches(':popover-open')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await toggle('disabled');
  await toggle('readonly');

  const team = named('Team');
  await evaluate(`${team}.click()`);
  await waitFor(`${team}.parentElement.querySelector('dialog[open] [role=listbox]')`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await waitFor(`${team}.getAttribute('aria-expanded') === 'false'`);

  // Exercise the real matchMedia subscription, not a mocked DOM attribute.
  try {
    for (const [width, touch, sheet] of [[1000, false, false], [390, false, false], [1000, true, false], [390, true, true]]) {
      await send('Emulation.setDeviceMetricsOverride', {width, height: 800, deviceScaleFactor: 1, mobile: touch});
      await send('Emulation.setTouchEmulationEnabled', {enabled: touch});
      await waitFor(`matchMedia('(max-width: 639px) and (pointer: coarse)').matches === ${sheet} && ${root}.dataset.sheet === '${sheet}'`);
      await evaluate(`${button}.click()`);
      await waitFor(`${root}.dataset.open === 'true'`);
      if (sheet) {
        await waitFor(`${root}.querySelector('dialog[open] [role=listbox]')`);
      } else {
        await waitFor(`${root}.querySelector('[popover]:popover-open [role=listbox]')`);
      }
      // A second trigger click is not available behind a modal sheet; Escape closes both.
      await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
      await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
      await waitFor(`${root}.dataset.open === 'false'`);
    }
  } finally {
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await send('Emulation.clearDeviceMetricsOverride');
  }
  assert.deepEqual(exceptions, []);
  console.log('Selector closure: default size, input/ghost paint, status descriptions, end-mark order and absent-mark geometry passed');
});
