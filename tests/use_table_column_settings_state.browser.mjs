import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const demo = "document.getElementById('table-column-visibility-picker')";
  const trigger = `${demo}.querySelector('button[aria-haspopup="dialog"]')`;
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const table = `${demo}.querySelector('table')`;
  const checkbox = key => `document.getElementById('column-visibility-${key}')`;
  const reset = `[...${panel}.querySelectorAll('button')].find(button => button.textContent.trim() === 'Reset')`;
  const text = cells => `Array.from(${cells}, cell => cell.textContent.trim())`;
  const headers = text(`${table}.tHead.rows[0].cells`);
  const rows = `Array.from(${table}.tBodies[0].rows, row => ${text('row.cells')})`;
  const expectHeaders = labels => waitFor(`${headers}.join('|') === ${JSON.stringify(labels.join('|'))}`);
  const press = async (key, code, windowsVirtualKeyCode) => {
    const params = {key, code, windowsVirtualKeyCode};
    // CDP needs Enter's character to generate the native button activation.
    await send('Input.dispatchKeyEvent', {
      type: 'keyDown', ...params, ...(key === 'Enter' ? {text: '\r'} : {}),
    });
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...params});
  };

  await waitFor(`${demo}?.querySelector('table')?.tBodies[0]?.rows.length === 3`);
  await expectHeaders(['Name', 'Email', 'Role']);
  await waitFor(`${trigger}?.getAttribute('aria-expanded') === 'false'`);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${trigger}`), 'Columns trigger must receive focus before pressing Enter');
  await press('Enter', 'Enter', 13);
  await waitFor(`${panel}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'true'`);
  assert.ok(await evaluate(`${checkbox('name')}.checked && ${checkbox('email')}.checked && ${checkbox('role')}.checked`));
  assert.equal(await evaluate(`${checkbox('name')}.getAttribute('aria-disabled')`), 'true');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [role, name] of [['dialog', 'Column settings'], ['checkbox', 'Name'], ['checkbox', 'Email'], ['checkbox', 'Role']]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name), `Missing ${role}: ${name}`);
  }

  await evaluate(`${checkbox('name')}.click()`);
  assert.ok(await evaluate(`${checkbox('name')}.checked`));
  await expectHeaders(['Name', 'Email', 'Role']);

  await evaluate(`${checkbox('email')}.focus()`);
  await press(' ', 'Space', 32);
  await expectHeaders(['Name', 'Role']);
  assert.equal(await evaluate(`${checkbox('email')}.checked`), false);
  assert.deepEqual(await evaluate(rows), [['Alice', 'Engineer'], ['Bob', 'Designer'], ['Charlie', 'Manager']]);

  await evaluate(`${checkbox('email')}.click()`);
  await expectHeaders(['Name', 'Role', 'Email']);
  assert.ok(await evaluate(`${checkbox('email')}.checked`));
  assert.deepEqual(await evaluate(rows), [
    ['Alice', 'Engineer', 'alice@example.com'],
    ['Bob', 'Designer', 'bob@example.com'],
    ['Charlie', 'Manager', 'charlie@example.com'],
  ]);

  await evaluate(`${checkbox('role')}.click()`);
  await expectHeaders(['Name', 'Email']);
  await evaluate(`${reset}.focus()`);
  await press('Enter', 'Enter', 13);
  await expectHeaders(['Name', 'Email', 'Role']);
  assert.ok(await evaluate(`${checkbox('role')}.checked && ${checkbox('name')}.checked`));
  assert.deepEqual(await evaluate(rows), [
    ['Alice', 'alice@example.com', 'Engineer'],
    ['Bob', 'bob@example.com', 'Designer'],
    ['Charlie', 'charlie@example.com', 'Manager'],
  ]);

  await press('Escape', 'Escape', 27);
  await waitFor(`!${panel}.matches(':popover-open') && document.activeElement === ${trigger}`);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'false');
  assert.deepEqual(exceptions, []);
});
