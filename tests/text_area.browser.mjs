import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8322'});
  const input = `document.getElementById('description-area')`;
  await waitFor(`${input}?.value === 'Initial description'`);
  assert.deepEqual(await evaluate(`[${input}.rows, getComputedStyle(${input}).resize, ${input}.labels[0].textContent.trim()]`), [3, 'vertical', 'Description']);
  assert.deepEqual(await evaluate(`[${input}.autocomplete, ${input}.spellcheck, document.getElementById('read-only-area').spellcheck]`), ['off', false, true]);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const lastEvent = "document.getElementById('text-area-last-event').textContent";
  await evaluate(`document.getElementById('text-area-focus').click()`);
  await waitFor(`${lastEvent} === 'Focused' && document.activeElement === ${input}`);
  await evaluate(`${input}.setSelectionRange(${input}.value.length, ${input}.value.length)`);
  await evaluate(`${input}.dispatchEvent(new ClipboardEvent('paste', {bubbles:true, cancelable:true}))`);
  await waitFor(`${lastEvent} === 'Paste requested'`);
  assert.equal(await evaluate(`${input}.value`), 'Initial description');
  const toggle = "document.getElementById('text-area-toggle-loading')";
  const spinner = `${input}.parentElement.querySelector('.astryx-text-area__loading .astryx-spinner')`;
  const padding = await evaluate(`getComputedStyle(${input}).paddingInlineEnd`);
  async function assertFlushResizeCorner() {
    const {edges, zIndex} = await evaluate(`(() => {
      const frame = ${input}.parentElement;
      const frameRect = frame.getBoundingClientRect();
      const controlRect = ${input}.getBoundingClientRect();
      const style = getComputedStyle(frame);
      return {
        edges: [
          controlRect.top - frameRect.top - parseFloat(style.borderTopWidth),
          frameRect.right - controlRect.right - parseFloat(style.borderRightWidth),
          frameRect.bottom - controlRect.bottom - parseFloat(style.borderBottomWidth),
          controlRect.left - frameRect.left - parseFloat(style.borderLeftWidth),
        ],
        zIndex: style.zIndex,
      };
    })()`);
    assert.ok(edges.every(delta => Math.abs(delta) < 0.5), `Textarea must fill the frame: ${edges}`);
    assert.equal(zIndex, '1');
  }
  await assertFlushResizeCorner();
  await evaluate(`${toggle}.click()`);
  await waitFor(`${input}.getAttribute('aria-busy') === 'true' && ${spinner}?.getAttribute('aria-hidden') === 'true'`);
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${input}).paddingInlineEnd) > ${parseFloat(padding)}`));
  await assertFlushResizeCorner();
  assert.equal(await evaluate(`${input}.enterKeyHint`), 'send');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await send('Input.insertText', {text: 'Second line'});
  await waitFor(`document.getElementById('description-preview').textContent.endsWith('Second line')`);
  assert.equal(await evaluate(`${input}.value`), 'Initial description\nSecond line');
  assert.ok(await evaluate(`document.activeElement === ${input}`));
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${input}.hasAttribute('aria-busy') && !${spinner}`);
  assert.equal(await evaluate(`getComputedStyle(${input}).paddingInlineEnd`), padding);
  assert.deepEqual(await evaluate(`Array.from(new FormData(document.getElementById('text-area-form')))`), [['reference', 'Reference notes']]);
  const disabled = `document.getElementById('disabled-area')`;
  const reason = `document.getElementById(${disabled}.getAttribute('aria-describedby'))`;
  await evaluate(`${disabled}.dispatchEvent(new PointerEvent('pointerover', {bubbles: true, pointerType: 'mouse'}))`);
  await waitFor(`${reason}?.matches(':popover-open') && ${reason}.textContent === 'Editing is locked after submission.'`);
  await evaluate(`${disabled}.dispatchEvent(new PointerEvent('pointerout', {bubbles: true, pointerType: 'mouse'}))`);
  await waitFor(`!${reason}?.matches(':popover-open')`);
  await evaluate(`document.getElementById('text-area-focus').focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await waitFor(`${lastEvent} === 'Blurred' && document.activeElement === ${disabled} && ${reason}?.matches(':popover-open')`);
  await send('Input.insertText', {text: 'blocked'});
  assert.deepEqual(await evaluate(`[document.activeElement.id, document.activeElement.value, document.activeElement.getAttribute('aria-disabled')]`), ['disabled-area', 'Unavailable', 'true']);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const error = nodes.find(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value.startsWith('Error message (detached)'));
  assert.match(error?.description?.value ?? '', /Explain the issue.*Enter a description/);

  const action = `document.getElementById('text-area-action')`;
  const events = `document.getElementById('text-area-action-events').textContent`;
  const finish = `document.getElementById('text-area-finish-edit')`;
  await evaluate(`document.getElementById('text-area-action-example').open = true; ${action}.focus(); ${action}.select()`);
  await send('Input.insertText', {text: 'First edit'});
  await waitFor(`${events} === 'change;action;' && ${action}.hasAttribute('aria-busy') && !${finish}.disabled`);
  assert.equal(await evaluate(`${action}.value`), 'First edit');
  await evaluate(`${action}.select()`);
  await send('Input.insertText', {text: 'Newer edit'});
  await waitFor(`${events} === 'change;action;change;action;'`);
  await evaluate(`${finish}.click()`);
  await waitFor(`${events}.endsWith('settled;')`);
  assert.deepEqual(await evaluate(`[${action}.value, ${action}.getAttribute('aria-busy')]`), ['Newer edit', 'true']);
  await evaluate(`${finish}.click()`);
  await waitFor(`${action}.value === 'Saved note' && !${action}.hasAttribute('aria-busy')`);
  assert.deepEqual(exceptions, []);
  console.log('TextArea: multiline editing, disabled reason, form semantics, and optimistic edits passed');
});
