import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8289'});
  const grid = "document.querySelector('#calendar-examples [role=grid]')";
  const day = n => `${grid}.querySelector('[data-day="${n}"]')`;
  const key = async (key, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode, modifiers,
        ...(key === 'Enter' && type === 'keyDown' ? {text: '\r', unmodifiedText: '\r'} : {})});
    }
  };
  await waitFor(grid);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'grid' && node.name?.value === 'April 2026'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Wednesday, April 15, 2026, selected'));
  assert.equal(await evaluate(`${day(15)}.closest('td').getAttribute('aria-selected')`), 'true');
  assert.equal(await evaluate(`${day(1)}.closest('td').cellIndex`), 3);
  assert.equal(await evaluate(`${grid}.tBodies[0].rows.length`), 6);
  const outside = `${grid}.querySelector('button[data-date="2026-03-31"]')`;
  assert.deepEqual(await evaluate(`[
    ${outside}.textContent.trim(), ${outside}.dataset.outside, ${outside}.disabled, ${outside}.tabIndex
  ]`), ['31', 'true', true, -1]);
  await evaluate(`${outside}.click()`);
  assert.equal(await evaluate(`${day(15)}.closest('td').getAttribute('aria-selected')`), 'true');
  await evaluate(`${day(15)}.focus()`);
  await key('ArrowRight', 39);
  await waitFor(`document.activeElement === ${day(16)} && ${day(16)}.tabIndex === 0`);
  await key('Enter', 13);
  await waitFor(`${day(16)}.closest('td').getAttribute('aria-selected') === 'true'`);
  assert.equal(await evaluate(`${day(16)}.getAttribute('aria-label')`), 'Thursday, April 16, 2026, selected');
  assert.equal(await evaluate(`${day(15)}.getAttribute('aria-label')`), 'Wednesday, April 15, 2026');
  assert.equal(await evaluate(`${day(15)}.closest('td').getAttribute('aria-selected')`), 'false');
  await evaluate(`${grid}.dir = 'rtl'`);
  await key('ArrowLeft', 37);
  await waitFor(`document.activeElement === ${day(17)}`);
  const next = "document.querySelector('#calendar-examples [aria-label=\"Next month\"]')";
  const previous = "document.querySelector('#calendar-examples [aria-label=\"Previous month\"]')";
  assert.ok(await evaluate(`${previous}.getAttribute('aria-disabled') === 'true' && ${day(9)}.disabled && !${day(10)}.disabled`));
  await evaluate(`${next}.focus(); ${next}.click()`);
  await waitFor(`${day(1)}.getAttribute('aria-label') === 'Friday, May 1, 2026'`);
  assert.equal(await evaluate(`${grid}.querySelectorAll('button[tabindex="0"]').length`), 1);
  assert.ok(await evaluate(`${next}.getAttribute('aria-disabled') === 'true' && !${previous}.hasAttribute('aria-disabled') && !${day(20)}.disabled && ${day(21)}.disabled`));
  assert.equal(await evaluate(`document.activeElement === ${next}`), true);
  await evaluate(`${next}.click()`);
  assert.equal(await evaluate(`${day(1)}.getAttribute('aria-label')`), 'Friday, May 1, 2026');
  const date = iso => `document.querySelector('button[data-date="${iso}"]:enabled')`;
  const expectFocus = iso => waitFor(`document.activeElement === ${date(iso)} && ${date(iso)}.tabIndex === 0`);
  await evaluate(`${day(1)}.focus()`);
  await key('ArrowRight', 39); // RTL: May 1 → April 30.
  await expectFocus('2026-04-30');
  await key('ArrowDown', 40);
  await expectFocus('2026-05-07');
  await key('PageDown', 34);
  assert.ok(await evaluate(`document.activeElement === ${date('2026-05-07')}`));
  await key('PageUp', 33); // April 7 is below min.
  assert.ok(await evaluate(`document.activeElement === ${date('2026-05-07')}`));
  await evaluate(`${date('2024-02-29')}.focus()`);
  await key('PageDown', 34, 8); // Shift.
  await expectFocus('2025-02-28');
  await key('PageDown', 34);
  await expectFocus('2025-03-28');
  await evaluate(`${date('2025-03-31')}.focus()`);
  await key('PageUp', 33);
  await expectFocus('2025-02-28');
  await evaluate(`${date('2025-02-27')}.focus()`);
  await key('End', 35); // Saturday is an outside day.
  await expectFocus('2025-02-28');
  await key('PageUp', 33);
  await expectFocus('2025-01-28');
  await evaluate(`${date('2025-01-03')}.closest('table').dir = 'rtl'; ${date('2025-01-03')}.focus()`);
  await key('Home', 36); // RTL still uses logical order, skipping leading outside days.
  await expectFocus('2025-01-01');

  const single = "document.querySelector('#calendar-single')";
  assert.ok(await evaluate(`${single}.textContent.includes('Selected: 2026-01-15')`));
  await evaluate(`${single}.querySelector('button[data-date="2026-01-16"]:enabled').click()`);
  await waitFor(`${single}.textContent.includes('Selected: 2026-01-16')`);

  const automatic = "document.querySelector('#calendar-automatic [role=grid]')";
  await waitFor(automatic);
  assert.deepEqual(await evaluate(`(() => {
    const today = new Date();
    const local = [today.getFullYear(), today.getMonth() + 1, today.getDate()]
      .map((part, i) => String(part).padStart(i === 0 ? 4 : 2, '0')).join('-');
    const expected = local < '2024-02-10' ? '2024-02-10' : local > '2024-02-20' ? '2024-02-20' : local;
    return [${automatic}.querySelector('button[tabindex="0"]').dataset.date === expected,
      !${automatic}.querySelector('[aria-selected="true"]')];
  })()`), [true, true]);
  assert.deepEqual(exceptions, []);
  console.log('Calendar: selection, automatic opening, outside days, RTL keys and roving focus passed');
});
