import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const section = variant => `document.getElementById('filtering-${variant}')`;
  const select = (scope, selector) => `${scope}.querySelector(${JSON.stringify(selector)})`;
  const output = variant => `${select(section(variant), 'output')}.textContent`;
  const column = (variant, key) => select(section(variant), `thead th[data-column-key="${key}"]`);
  const button = (scope, text) => `Array.from(${scope}.querySelectorAll('button')).find(el => el.textContent.trim() === ${JSON.stringify(text)})`;
  const controlled = trigger => `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const readout = (variant, text) => waitFor(`${output(variant)} === ${JSON.stringify(text)}`);
  const key = (target, key) => evaluate(`${target}.dispatchEvent(new KeyboardEvent('keydown', ${JSON.stringify({key, bubbles: true, cancelable: true})}))`);
  const type = (target, text) => evaluate(`${target}.focus(); ${target}.value = ${JSON.stringify(text)}; ${target}.dispatchEvent(new Event('input', {bubbles: true}))`);
  const click = target => evaluate(`${target}.click()`);

  const popover = select(column('popover', 'name'), 'button[aria-label="Filter Name"]');
  await waitFor(`${section('popover')} && ${popover}`);
  assert.equal(await evaluate(`${popover}.getAttribute('aria-expanded')`), 'false');
  assert.ok(await evaluate(`${column('popover', 'id')}.querySelector('button') === null`));
  const panel = controlled(popover);
  const draft = select(panel, 'input');
  await click(button(section('popover'), 'Set name to Alice'));
  await readout('popover', 'name: Alice');
  await click(popover);
  await waitFor(`${panel}.matches(':popover-open') && ${draft}.value === 'Alice'`);
  await type(draft, 'Bob');
  assert.equal(await evaluate(output('popover')), 'name: Alice', 'Editing a draft does not commit');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await waitFor(`!${panel}.matches(':popover-open')`);
  await click(popover);
  await waitFor(`${panel}.matches(':popover-open') && ${draft}.value === 'Alice'`);
  await type(draft, 'Bob');
  await click(button(panel, 'Apply'));
  await readout('popover', 'name: Bob');
  assert.deepEqual(await evaluate(`Array.from(${section('popover')}.querySelectorAll('tbody tr'), row => row.cells[0].textContent)`), ['Bob']);
  await click(popover);
  await waitFor(`${panel}.matches(':popover-open') && ${draft}.value === 'Bob'`);
  await click(button(panel, 'Reset'));
  await readout('popover', 'No filters');
  await waitFor(`!${popover}.hasAttribute('data-active')`);

  const inlineName = select(column('inline', 'name'), '[data-filter-variant="inline"] input');
  await type(inlineName, 'Ali');
  await readout('inline', 'name: Ali');
  await type(inlineName, '');
  await readout('inline', 'No filters');

  // Upstream gives both inline editors the small size, but reserves distinct
  // alignment heights in columns without a filter. Measure actual layout.
  const spacerHeight = variant => `${select(column(variant, 'id'), '.astryx-table-filter__spacer')}.getBoundingClientRect().height`;
  assert.deepEqual(await evaluate(`[${spacerHeight('inline')}, ${spacerHeight('compact')}]`), [32, 28]);
  const compactName = select(column('compact', 'name'), '[data-filter-variant="inline-compact"] input');
  assert.deepEqual(await evaluate(`[${inlineName}.closest('[data-size]').dataset.size, ${compactName}.closest('[data-size]').dataset.size]`), ['sm', 'sm']);

  const status = select(column('inline', 'status'), '[role=combobox]');
  await click(status);
  const choices = controlled(status);
  await waitFor(`${choices}?.closest(':popover-open')`);
  const option = `Array.from(${choices}.querySelectorAll('[role=option]')).find(el => el.textContent.trim() === 'Active')`;
  await click(option);
  await readout('inline', 'status: Active');

  const team = select(column('inline', 'team'), '[role=combobox]');
  await click(team);
  const teamPanel = controlled(team);
  await waitFor(`${teamPanel}.matches(':popover-open')`);
  const checkbox = name => `Array.from(${teamPanel}.querySelectorAll('input[type=checkbox]')).find(el => Array.from(el.labels).some(label => label.textContent.trim() === ${JSON.stringify(name)}))`;
  await click(checkbox('Design'));
  await readout('inline', 'status: Active; team: Design');
  await click(checkbox('Engineering'));
  await readout('inline', 'status: Active; team: Design, Engineering');
  await click(button(teamPanel, 'Reset'));
  await readout('inline', 'status: Active');
  await click(team);
  await waitFor(`!${teamPanel}.matches(':popover-open')`);

  const date = select(column('compact', 'joined'), '.astryx-date-input__control');
  const native = await evaluate(`${date}.type === 'date'`);
  if (native) {
    await evaluate(`${date}.value = '2024-02-29'; ${date}.dispatchEvent(new Event('change', {bubbles: true}))`);
  } else {
    await type(date, '02/29/2024');
    await key(date, 'Enter');
  }
  await readout('compact', 'joined: 2024-02-29');
  const number = select(column('compact', 'score'), '[role=spinbutton]');
  await type(number, '0');
  await key(number, 'Enter');
  await readout('compact', 'joined: 2024-02-29; score: 0');
  await click(button(section('compact'), 'Clear all filters'));
  await readout('compact', 'No filters');
  assert.equal(await evaluate(output('inline')), 'status: Active', 'Each Table owns an independent managed map');
  assert.deepEqual(exceptions, []);
});
