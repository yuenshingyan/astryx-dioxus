import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8207'});
  const group = `document.getElementById('checkbox-list-closure-standalone')`;
  const boxes = `${group}.querySelectorAll('input')`;
  const editable = `${boxes}[2]`;
  const count = `document.getElementById('checkbox-list-closure-submissions').textContent.trim()`;
  const submit = () => evaluate(`document.getElementById('checkbox-list-closure-form').requestSubmit()`);
  await waitFor(`${group}?.querySelectorAll('input').length === 3 && ${editable}.required`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await evaluate(`[...${boxes}].map(input => [input.required, input.readOnly, input.getAttribute('aria-disabled')])`), [
    [false, true, null], [false, false, 'true'], [true, false, null],
  ]);
  // No status prop: native validation does not invent caller-facing error text.
  assert.equal(await evaluate(`${group}.hasAttribute('aria-describedby')`), false);
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${editable} && ${count} === '0' && ${editable}.validity.valueMissing`));
  const space = async () => {
    await evaluate(`${editable}.focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
    }
  };
  await space();
  await waitFor(`${editable}.dataset.checked === 'true' && !${editable}.required`);
  await submit();
  await waitFor(`${count} === '1'`);
  await space();
  await waitFor(`${editable}.dataset.checked === 'false' && ${editable}.required`);
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${editable} && ${count} === '1'`));

  const toggle = () => evaluate(`document.getElementById('checkbox-list-closure-optionality').click()`);
  await toggle();
  await waitFor(`!${editable}.required`);
  await submit();
  await waitFor(`${count} === '2'`);
  await toggle();
  await waitFor(`${editable}.required`);
  await submit();
  assert.ok(await evaluate(`document.activeElement === ${editable} && ${count} === '2'`));

  // The existing collection fixture supplies its own detached error via status.
  const required = `document.getElementById('checkbox-list-required')`;
  assert.ok(await evaluate(`(() => {
    const ids = ${required}.getAttribute('aria-describedby').split(/\\s+/);
    return ids.some(id => document.getElementById(id)?.textContent.includes('Select at least one format.'));
  })()`));
  assert.deepEqual(exceptions, []);
  console.log('CheckboxList closure: standalone required selection, disabled/read-only target skipping, optional precedence, caller status passed');
});
