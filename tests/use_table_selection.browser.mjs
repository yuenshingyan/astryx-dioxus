import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8194'});

  const named = 'document.getElementById("table-selection-named")';
  const noWash = 'document.getElementById("table-selection-no-wash")';
  const box = (region, selector) => `${region}.querySelector('${selector} input[type="checkbox"]')`;
  const all = box(named, 'thead');
  const alice = box(named, 'tbody tr:nth-child(1)');
  const bob = box(named, 'tbody tr:nth-child(2)');
  const charlie = box(named, 'tbody tr:nth-child(3)');
  const row = checkbox => `${checkbox}.closest('tr')`;
  const selected = checkbox => `${row(checkbox)}.getAttribute('aria-selected') === 'true'`;
  const wash = checkbox => `${row(checkbox)}.style.backgroundColor`;
  const click = target => evaluate(`${target}.click()`);
  const nextPaint = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const washToggle = `${named}.querySelector('button')`;

  await waitFor(`${named} && ${charlie}?.checked && ${noWash}`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const checkboxNames = nodes.filter(node => node.role?.value === 'checkbox').map(node => node.name?.value);
  for (const name of ['Select all rows', 'Select Alice', 'Select Bob', 'Select Charlie', 'Select row']) {
    assert.ok(checkboxNames.includes(name), `Missing checkbox name: ${name}`);
  }
  assert.equal(await evaluate(`${named}.querySelector('tbody tr:last-child').cells.length`), 2);
  assert.equal(await evaluate(`${box(named, 'tbody tr:last-child')} === null`), true);
  assert.equal(await evaluate(`${charlie}.getAttribute('aria-disabled')`), 'true');
  assert.equal(await evaluate(`!${all}.checked && !${all}.indeterminate`), true);
  assert.ok(Math.abs(await evaluate(`${all}.closest('th').getBoundingClientRect().width`) - 36) <= 1);

  await click(charlie);
  await nextPaint();
  assert.equal(await evaluate(`${charlie}.checked && ${selected(charlie)}`), true);
  await evaluate(`window.tableSelectionBob = ${bob}; ${alice}.focus()`);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
  }
  await waitFor(`${alice}.checked && ${selected(alice)} && ${all}.indeterminate`);
  assert.equal(await evaluate(`${alice} === document.activeElement && ${bob} === window.tableSelectionBob`), true);
  assert.equal(await evaluate(wash(alice)), 'var(--color-accent-muted)');
  assert.equal(await evaluate(wash(bob)), '');
  // A user stylesheet cannot replace the inline wash. This checks cascade
  // behavior, not screenshot parity against the pinned upstream renderer.
  const selectedColor = await evaluate(`getComputedStyle(${row(alice)}).backgroundColor`);
  await evaluate(`(() => {
    const style = document.createElement('style');
    style.id = 'selection-userland-override';
    style.textContent = '#table-selection-named table.astryx-table tbody tr[aria-selected="true"] { background-color: rgb(1, 2, 3); }';
    document.head.append(style);
  })()`);
  assert.equal(await evaluate(`getComputedStyle(${row(alice)}).backgroundColor`), selectedColor);
  assert.notEqual(selectedColor, 'rgb(1, 2, 3)');
  await click(washToggle);
  await waitFor(`${wash(alice)} === '' && ${alice}.checked && ${selected(alice)}`);
  assert.equal(await evaluate(`getComputedStyle(${row(alice)}).backgroundColor`), 'rgb(1, 2, 3)',
    'opting out returns background ownership to the user stylesheet');
  await click(washToggle);
  await waitFor(`${wash(alice)} === 'var(--color-accent-muted)'`);
  assert.equal(await evaluate(`getComputedStyle(${row(alice)}).backgroundColor`), selectedColor);
  await evaluate(`document.getElementById('selection-userland-override').remove()`);

  // Row requests carry both item identity and the next (false/true) state.
  await click(alice);
  await waitFor(`!${alice}.checked && !(${selected(alice)}) && !${all}.indeterminate`);
  assert.equal(await evaluate(`${bob}.checked`), false);
  assert.equal(await evaluate(`${charlie}.checked`), true);
  await click(alice);
  await waitFor(`${alice}.checked && ${selected(alice)} && ${all}.indeterminate`);

  await click(all);
  await waitFor(`${all}.checked && !${all}.indeterminate && ${bob}.checked && ${selected(bob)}`);
  await click(all);
  await waitFor(`!${all}.checked && !${all}.indeterminate && !${alice}.checked && !${bob}.checked && !(${selected(alice)})`);
  assert.equal(await evaluate(`${charlie}.checked && ${selected(charlie)}`), true);
  assert.equal(await evaluate(wash(alice)), '');

  const detailAlice = box(noWash, 'tbody tr:first-child');
  const detailBob = box(noWash, 'tbody tr:nth-child(2)');
  const detailAll = box(noWash, 'thead');
  const detailTrigger = checkbox => `${row(checkbox)}.querySelector('button')`;
  const color = checkbox => `getComputedStyle(${row(checkbox)}).backgroundColor`;
  const openColor = await evaluate(color(detailAlice));
  const closedColor = await evaluate(color(detailBob));
  assert.notEqual(openColor, closedColor);
  await click(detailAlice);
  await waitFor(`${detailAlice}.checked && ${selected(detailAlice)}`);
  assert.equal(await evaluate(color(detailAlice)), openColor);
  assert.equal(await evaluate(wash(detailAlice)), '');
  assert.equal(await evaluate(`!${detailAll}.checked && !${detailAll}.indeterminate`), true);
  await click(detailTrigger(detailBob));
  await waitFor(`${detailTrigger(detailBob)}.getAttribute('aria-expanded') === 'true' && ${noWash}.querySelector('aside').textContent.includes('Details for Bob')`);
  assert.equal(await evaluate(color(detailAlice)), closedColor);
  assert.equal(await evaluate(color(detailBob)), openColor);
  assert.equal(await evaluate(`${detailAlice}.checked && ${selected(detailAlice)} && !${detailBob}.checked`), true);
  await click(detailAlice);
  await waitFor(`!${detailAlice}.checked && !(${selected(detailAlice)})`);
  assert.deepEqual(exceptions, []);
});
