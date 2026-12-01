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
  await waitFor(`${ltr}?.querySelector('[aria-label="Resize Name column"]') != null`);
  await evaluate(`${ltr}.querySelector('thead').scrollIntoView({block: 'center'})`);

  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };
  const ltrTable = `${ltr}.querySelector('table')`;
  const name = handle(ltr, 'name');
  const start = await width(cell(ltr, 'name'));
  const neighbor = await width(cell(ltr, 'email'));
  const total = await width(ltrTable);
  close(neighbor, 2 * start);
  close(await width(cell(ltr, 'role')), 120);
  assert.equal(await evaluate(`${name}.getAttribute('aria-valuenow')`), String(Math.round(start)));
  assert.equal(await evaluate(`${name}.getAttribute('aria-valuetext')`), `${Math.round(start)} pixels`);
  assert.ok(Number(await evaluate(`${name}.getAttribute('aria-valuemax')`)) >= start - 0.5);

  const drag = async (target, delta, beforeRelease = async () => {}) => {
    const {x, y} = await evaluate(`(() => {
      const {left, top, width, height} = ${target}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, x, y});
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', button: 'left', buttons: 1, x: x + delta, y});
    await beforeRelease();
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', buttons: 0, clickCount: 1, x: x + delta, y});
  };
  await drag(name, 30, async () => {
    close(await width(cell(ltr, 'name')), start + 30);
    close(await width(cell(ltr, 'email')), neighbor - 30);
    close(await width(ltrTable), total);
    assert.equal(await evaluate(output(ltr)), '');
  });
  await waitFor(`${output(ltr)}.includes('name:')`);
  assert.match(await evaluate(output(ltr)), /^email: [\d.]+, name: [\d.]+$/);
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

  // The pixel column at the end still has a handle and reports its own change.
  await drag(handle(ltr, 'role'), 20);
  await waitFor(`${output(ltr)} === 'role: 140.00'`);
  close(await width(cell(ltr, 'role')), 140);

  const rtlName = handle(rtl, 'name');
  const rtlRole = cell(rtl, 'role');
  const last = await width(rtlRole);
  close(await width(cell(rtl, 'name')), 160);
  assert.equal(await evaluate(`${handle(rtl, 'role')} === null`), true);
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuemin')`), '100');
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuemax')`), '230');
  assert.equal(await evaluate(`${rtlName}.getAttribute('aria-valuetext')`), null);
  assert.ok(await evaluate(`${rtlName}.getBoundingClientRect().left - ${cell(rtl, 'name')}.getBoundingClientRect().left < 2`));
  await evaluate(`${rtlName}.focus()`);
  await key('ArrowLeft', 37);
  close(await width(cell(rtl, 'name')), 170);
  close(await width(rtlRole), last - 10);
  assert.equal(await evaluate(output(rtl)), '');
  await key('Escape', 27);
  close(await width(cell(rtl, 'name')), 160);
  close(await width(rtlRole), last);
  await key('Home', 36);
  close(await width(cell(rtl, 'name')), 100);
  await key('Enter', 13);
  await waitFor(`${output(rtl)}.startsWith('name: 100.00, role: ')`);
  await key('End', 35);
  close(await width(cell(rtl, 'name')), 230);
  await key('Enter', 13);
  await waitFor(`${output(rtl)}.startsWith('name: 230.00, role: ')`);

  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'columnheader' && node.name?.value === 'Name'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'separator' && node.name?.value === 'Resize Name column'));
  assert.deepEqual(exceptions, []);
  console.log('Column resize: controlled geometry, commits, constraints, RTL and splitter semantics passed');
});
