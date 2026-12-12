import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const ltr = `document.getElementById('column-resize-demo')`;
  const rtl = `document.getElementById('column-resize-rtl')`;
  const cell = (root, key) => `${root}.querySelector('[data-column-key="${key}"]')`;
  const handle = (root, key) => `${cell(root, key)}.querySelector('[role=separator]')`;
  const output = root => `${root}.querySelector('output').textContent.trim()`;
  const width = selector => evaluate(`${selector}.getBoundingClientRect().width`);
  const close = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1, `${actual} ≈ ${expected}`);
  const table = root => `${root}.querySelector('table')`;
  for (const root of [ltr, rtl]) {
    await waitFor(`(() => {
      const demo = ${root};
      return demo?.querySelector('table')?.style.getPropertyValue('--_table-resize-table-width')
        && demo.querySelector('[data-column-key="name"] [role=separator]')?.getAttribute('aria-label') === 'Resize Name column';
    })()`);
  }
  const assertUpdate = async (root, expected) => {
    const updates = Object.fromEntries((await evaluate(output(root))).split(', ').map(entry => {
      const [key, value] = entry.split(': ');
      return [key, Number(value)];
    }));
    assert.deepEqual(Object.keys(updates).sort(), Object.keys(expected).sort());
    for (const [key, value] of Object.entries(expected)) {
      assert.ok(Math.abs(updates[key] - value) < 0.05, `${key}: ${updates[key]} ≈ ${value}`);
    }
  };
  const assertInlineEnd = async (root, key, edge) => {
    const boundary = selector => evaluate(`${selector}.getBoundingClientRect().${edge}`);
    close(await boundary(handle(root, key)), await boundary(cell(root, key)));
  };
  await evaluate(`${ltr}.querySelector('thead').scrollIntoView({block: 'center'})`);

  const key = async (key, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode, modifiers});
    }
  };
  const ltrTable = table(ltr);
  const name = handle(ltr, 'name');
  await assertInlineEnd(ltr, 'name', 'right');
  const start = await width(cell(ltr, 'name'));
  const neighbor = await width(cell(ltr, 'email'));
  const total = await width(ltrTable);
  close(total, await evaluate(`${ltrTable}.closest('[data-scroll-content]').clientWidth`));
  close(neighbor, 2 * start);
  close(await width(cell(ltr, 'role')), 120);
  assert.equal(await evaluate(`${name}.getAttribute('aria-valuenow')`), String(Math.round(start)));
  assert.equal(await evaluate(`${name}.getAttribute('aria-valuetext')`), `${Math.round(start)} pixels`);
  assert.ok(Number(await evaluate(`${name}.getAttribute('aria-valuemax')`)) >= start - 0.5);

  const drag = async (target, delta, beforeRelease = async () => {}) => {
    const {x, y, outsideY} = await evaluate(`(() => {
      const {left, top, width, height} = ${target}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2, outsideY: top - 4};
    })()`);
    assert.ok(outsideY >= 0, 'release point above the header is still inside the viewport');
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, x, y});
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', button: 'left', buttons: 1, x: x + delta, y: outsideY});
    assert.equal(await evaluate(`${target}.hasAttribute('data-resizing')`), true);
    await beforeRelease();
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', buttons: 0, clickCount: 1, x: x + delta, y: outsideY});
    assert.equal(await evaluate(`${target}.hasAttribute('data-resizing')`), false);
  };
  await drag(name, 30, async () => {
    close(await width(cell(ltr, 'name')), start + 30);
    close(await width(cell(ltr, 'email')), neighbor - 30);
    close(await width(ltrTable), total);
    assert.equal(await evaluate(output(ltr)), '');
  });
  await waitFor(`${output(ltr)}.includes('name:')`);
  await assertUpdate(ltr, {email: neighbor - 30, name: start + 30});
  close(await width(cell(ltr, 'name')), start + 30);
  close(await width(cell(ltr, 'email')), neighbor - 30);
  close(await width(ltrTable), total);

  // The neighbor cannot shrink below its 120 px declared pixel minimum.
  const priorUpdates = await evaluate(output(ltr));
  await evaluate(`${handle(ltr, 'email')}.focus()`);
  await key('ArrowRight', 39);
  close(await width(cell(ltr, 'email')), neighbor - 30);
  close(await width(cell(ltr, 'role')), 120);
  await key('Enter', 13);
  assert.equal(await evaluate(output(ltr)), priorUpdates);
  await key('Home', 36);
  close(await width(cell(ltr, 'email')), 120);
  close(await width(cell(ltr, 'role')), neighbor - 30);
  close(await width(ltrTable), total);
  assert.equal(await evaluate(output(ltr)), priorUpdates);
  await key('Escape', 27);

  // The pixel column at the end still has a handle and reports its own change.
  await drag(handle(ltr, 'role'), 20);
  await waitFor(`${output(ltr)} === 'role: 140.00'`);
  close(await width(cell(ltr, 'role')), 140);

  // The announced fallback maximum explains the value to AT; it is not a resize cap.
  const role = handle(ltr, 'role');
  const announcedMax = Number(await evaluate(`${role}.getAttribute('aria-valuemax')`));
  assert.ok(Number.isFinite(announcedMax) && announcedMax >= 140);
  await evaluate(`${role}.focus()`);
  await key('End', 35);
  close(await width(cell(ltr, 'role')), 140);
  const steps = Math.floor((announcedMax - 140) / 50) + 1;
  for (let step = 0; step < steps; step++) await key('ArrowRight', 39, 8);
  close(await width(cell(ltr, 'role')), 140 + steps * 50);
  assert.ok(await width(cell(ltr, 'role')) > announcedMax);
  assert.equal(await evaluate(output(ltr)), 'role: 140.00');
  await key('Escape', 27);
  close(await width(cell(ltr, 'role')), 140);

  await evaluate(`${rtl}.querySelector('thead').scrollIntoView({block: 'center'})`);
  const rtlName = handle(rtl, 'name');
  const rtlRole = cell(rtl, 'role');
  const last = await width(rtlRole);
  close(await width(cell(rtl, 'name')), 160);
  assert.equal(await evaluate(`${handle(rtl, 'role')} === null`), true);
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuemin')`), '100');
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuemax')`), '230');
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuetext')`), null);
  await assertInlineEnd(rtl, 'name', 'left');
  await evaluate(`${rtlName}.focus()`);
  await key('ArrowLeft', 37);
  close(await width(cell(rtl, 'name')), 170);
  close(await width(rtlRole), last - 10);
  assert.equal(await evaluate(output(rtl)), '');
  await key('Escape', 27);
  close(await width(cell(rtl, 'name')), 160);
  close(await width(rtlRole), last);
  await key('Home', 36);
  const homeRole = Math.min(last + 60, 230);
  close(await width(cell(rtl, 'name')), 100);
  close(await width(rtlRole), homeRole);
  assert.equal(await evaluate(output(rtl)), '');
  await key('Enter', 13);
  await waitFor(`${output(rtl)}.startsWith('name: 100.00,')`);
  await assertUpdate(rtl, {name: 100, role: homeRole});
  close(await width(rtlRole), homeRole);
  const homeUpdates = await evaluate(output(rtl));
  await key('End', 35);
  const endRole = Math.max(homeRole - 130, 100);
  close(await width(cell(rtl, 'name')), 230);
  close(await width(rtlRole), endRole);
  assert.equal(await evaluate(output(rtl)), homeUpdates);
  await key('Enter', 13);
  await waitFor(`${output(rtl)}.startsWith('name: 230.00,')`);
  await assertUpdate(rtl, {name: 230, role: endRole});
  close(await width(rtlRole), endRole);

  const endUpdates = await evaluate(output(rtl));
  await drag(rtlName, 20, async () => {
    close(await width(cell(rtl, 'name')), 210);
    close(await width(rtlRole), endRole + 20);
    assert.equal(await evaluate(output(rtl)), endUpdates);
  });
  await waitFor(`${output(rtl)}.startsWith('name: 210.00,')`);
  await assertUpdate(rtl, {name: 210, role: endRole + 20});
  close(await width(cell(rtl, 'name')), 210);
  close(await width(rtlRole), endRole + 20);

  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'columnheader' && node.name?.value === 'Name'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'separator' && node.name?.value === 'Resize Name column'));
  assert.deepEqual(exceptions, []);
  console.log('Column resize: controlled geometry, commits, constraints, RTL and splitter semantics passed');
});
