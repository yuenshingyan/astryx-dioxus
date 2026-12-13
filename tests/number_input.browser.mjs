import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8323'});
  const input = "document.querySelector('#number-input-form .astryx-number-input__control')";
  const output = "document.getElementById('number-input-value').textContent";
  await waitFor(input);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  // The default non-clearable field still accepts fractions, but an empty
  // draft must not widen its change contract to null.
  const quantity = "document.querySelector('#number-input-examples > .astryx-number-input input')";
  await waitFor(quantity);
  assert.equal(await evaluate(`${quantity}.closest('.astryx-field').querySelector('.astryx-input-clear-button')`), null);
  const editQuantity = async text => {
    await evaluate(`${quantity}.focus(); ${quantity}.select()`);
    if (text) await send('Input.insertText', {text});
    else {
      for (const type of ['keyDown', 'keyUp']) {
        await send('Input.dispatchKeyEvent', {type, key: 'Backspace', code: 'Backspace', windowsVirtualKeyCode: 8});
      }
    }
    await evaluate(`${quantity}.blur()`);
  };
  await editQuantity('2.5');
  await waitFor(`${quantity}.value === '2.5' && ${quantity}.getAttribute('aria-valuenow') === '2.5'`);
  await editQuantity('');
  await waitFor(`${quantity}.value === '2.5' && ${quantity}.getAttribute('aria-valuenow') === '2.5'`);
  await editQuantity('0');
  await waitFor(`${quantity}.value === '0' && ${quantity}.getAttribute('aria-valuenow') === '0'`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'spinbutton' && node.name?.value === 'Quantity'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'spinbutton' && node.name?.value === 'Bounded quantity'));
  assert.equal(await evaluate(`document.getElementById(${input}.getAttribute('aria-describedby')).textContent`), 'Enter a number from 0 to 10.');
  const budget = nodes.find(node => !node.ignored && node.role?.value === 'spinbutton' && node.name?.value === 'Budget');
  assert.equal(budget?.description?.value, 'Must be a positive amount');
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#number-input-statuses input'), el => {
    const message = el.closest('.astryx-field').querySelector('.astryx-field-status');
    const isDescribed = el.getAttribute('aria-describedby').split(' ').includes(message.id);
    return [el.getAttribute('aria-invalid'), el.checkValidity(), isDescribed && message.textContent.trim(), message.dataset.variant];
  })`), [
    ['true', true, 'Must be a positive amount', 'attached'],
    [null, true, 'Exceeds typical team size', 'attached'],
    [null, true, 'On track', 'attached'],
  ]);
  const completion = nodes.find(node => !node.ignored && node.role?.value === 'spinbutton' && node.name?.value === 'Completion');
  assert.match(completion?.description?.value ?? '', /On track.*%/);
  const entry = "document.querySelector('#number-input-statuses .astryx-number-input__entry[data-units]')";
  assert.deepEqual(await evaluate(`[${entry}.querySelector('input').value, ${entry}.querySelector('.astryx-number-input__units').textContent]`), ['25', '%']);
  const isSuffixOnRight = `${entry}.querySelector('input').getBoundingClientRect().right <= ${entry}.querySelector('span').getBoundingClientRect().left`;
  assert.ok(await evaluate(isSuffixOnRight));
  await evaluate(`${entry}.dir = 'rtl'`);
  assert.ok(await evaluate(`${entry}.querySelector('span').getBoundingClientRect().right <= ${entry}.querySelector('input').getBoundingClientRect().left`));
  const {x, y} = await evaluate(`(() => {
    const units = ${entry}.querySelector('.astryx-number-input__units');
    units.scrollIntoView({block: 'center'});
    const rect = units.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
  })()`);
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
  }
  await waitFor(`document.activeElement === ${entry}.querySelector('input')`);
  assert.equal(await evaluate(`${entry}.querySelector('input').value`), '25');
  const clear = `${input}.form.querySelector('button[aria-label="Clear Bounded quantity"]')`;
  assert.equal(await evaluate(`${input}.form.querySelectorAll('.astryx-input-clear-button').length`), 1);
  assert.equal(await evaluate(`${input}.value`), '0');
  await evaluate(`window.clearEvents = 0; for (const type of ['input','change']) ${input}.addEventListener(type, () => window.clearEvents++); ${clear}.focus()`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13, ...(type === 'keyDown' ? {text:'\r'} : {})});
  await waitFor(`${output} === 'Empty' && ${input}.value === '' && !${clear} && document.activeElement === ${input}`);
  assert.equal(await evaluate('window.clearEvents'), 0);
  assert.equal(await evaluate(`${input}.getAttribute('aria-valuenow')`), null, 'clear emits the empty controlled value');
  const typeDraft = text => evaluate(`${input}.focus(); ${input}.value = ${JSON.stringify(text)}; ${input}.dispatchEvent(new Event('input', {bubbles:true}))`);
  await typeDraft('0');
  assert.equal(await evaluate(output), 'Empty');
  await evaluate(`${input}.blur()`);
  await waitFor(`${output} === '0' && ${clear}`);
  await evaluate(`${input}.focus()`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'ArrowUp', code:'ArrowUp', windowsVirtualKeyCode:38});
  await waitFor(`${output} === '1'`);
  // CDP modifier bits: Alt (1), Ctrl (2), Meta (4), Shift (8).
  for (const modifiers of [1, 2, 4, 8]) {
    for (const [key, windowsVirtualKeyCode] of [['ArrowUp', 38], ['ArrowDown', 40]]) {
      for (const type of ['keyDown', 'keyUp']) {
        await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode, modifiers});
      }
      assert.equal(await evaluate(`${input}.value`), '1', `${key} with modifier ${modifiers}`);
    }
  }
  await evaluate(`${input}.blur()`);
  assert.equal(await evaluate(output), '1');
  assert.deepEqual(await evaluate(`Array.from(new FormData(${input}.form))`), [['quantity', '1'], ['fixed', '3']]);
  const fixed = `${input}.form.elements.fixed`;
  assert.ok(await evaluate(`${fixed}.readOnly && getComputedStyle(${fixed}).opacity === '1' && ${input}.form.querySelector('input:disabled').value === '4'`));
  const wheel = target => evaluate(`${target}.dispatchEvent(new WheelEvent('wheel', {deltaY:-1, bubbles:true, cancelable:true}))`);
  await evaluate(`${fixed}.focus()`);
  for (const [key, windowsVirtualKeyCode] of [['ArrowUp', 38], ['ArrowDown', 40]]) {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  }
  await send('Input.insertText', {text: '99'});
  assert.equal(await wheel(fixed), true, 'read-only wheel scroll must not be consumed');
  assert.equal(await evaluate(`${fixed}.value`), '3');
  assert.equal(await wheel(input), true, 'unfocused wheel scroll must not be consumed');
  await evaluate(`${input}.focus()`);
  assert.equal(await wheel(input), false, 'focused wheel scroll steps the field');
  await waitFor(`${output} === '2'`);
  await typeDraft('not a number');
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${input}.value`), 'not a number');
  assert.equal(await evaluate(`new FormData(${input}.form).get('quantity')`), '2');
  assert.equal(await evaluate(`${input}.closest('.astryx-field').querySelector('.astryx-field-status').dataset.variant`), 'detached');
  await typeDraft('1 234');
  await waitFor(`${input}.getAttribute('aria-invalid') === null`);
  assert.equal(await evaluate(`new FormData(${input}.form).get('quantity')`), '1 234');
  await evaluate(`${input}.blur()`);
  await waitFor(`${output} === '10' && ${input}.value === '10'`);
  await evaluate(`${input}.focus(); ${input}.select()`);
  await send('Input.insertText', {text: '1,50'});
  await waitFor(`${input}.value === '1,50'`);
  assert.equal(await evaluate(output), '10');
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
  await waitFor(`${output} === '1.5'`);
  assert.equal(await evaluate(`${input}.value`), '1,50', 'unclamped Enter keeps the draft spelling');
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.value === '1.5'`);
  await evaluate(`${input}.focus()`);
  await waitFor(`${input}.value === '1,5'`);
  await typeDraft('');
  await evaluate(`${input}.blur()`);
  await waitFor(`${output} === 'Empty'`);

  const typeIn = (target, text) => evaluate(`${target}.focus(); ${target}.value = ${JSON.stringify(text)}; ${target}.dispatchEvent(new Event('input', {bubbles:true}))`);
  const budgetInput = "document.querySelector('#number-input-statuses input')";
  const warningInput = "document.querySelectorAll('#number-input-statuses input')[1]";
  const successInput = "document.querySelectorAll('#number-input-statuses input')[2]";
  const callerMessage = target => `${target}.closest('.astryx-field').querySelector('.astryx-field-status').textContent.trim()`;
  await typeIn(budgetInput, 'unreadable');
  assert.equal(await evaluate(`${budgetInput}.closest('.astryx-field').querySelector('[role="alert"]').textContent.trim()`), '');
  await evaluate(`${budgetInput}.blur()`);
  await waitFor(`${budgetInput}.closest('.astryx-field').querySelector('[role="alert"]').textContent.trim() === 'Enter a valid number.'`);
  assert.equal(await evaluate(callerMessage(budgetInput)), 'Must be a positive amount');
  assert.equal(await evaluate(`${budgetInput}.getAttribute('aria-invalid')`), 'true');
  await typeIn(warningInput, 'unreadable');
  assert.equal(await evaluate(callerMessage(warningInput)), 'Exceeds typical team size');
  await evaluate(`${warningInput}.blur()`);
  await waitFor(`${callerMessage(warningInput)} === 'Enter a valid number.'`);
  assert.equal(await evaluate(`${warningInput}.getAttribute('aria-invalid')`), 'true');
  await typeIn(warningInput, '');
  await waitFor(`${callerMessage(warningInput)} === 'Exceeds typical team size'`);

  // Success and message-less caller errors cannot mask the field's rejection.
  // A caller error alone is already invalid; data-rejected distinguishes entry rejection.
  for (const target of [
    successInput,
    "document.querySelectorAll('#number-input-entry-closure input')[0]",
    "document.querySelectorAll('#number-input-entry-closure input')[1]",
  ]) {
    await typeIn(target, 'unreadable');
    assert.equal(await evaluate(`${target}.getAttribute('data-rejected')`), null);
    await evaluate(`${target}.blur()`);
    await waitFor(`${callerMessage(target)} === 'Enter a valid number.'`);
    assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), 'true');
    assert.equal(await evaluate(`${target}.getAttribute('data-rejected')`), 'true');
    assert.equal(await evaluate(`${target}.getAttribute('aria-describedby').split(' ').includes(${target}.closest('.astryx-field').querySelector('.astryx-field-status').id)`), true);
    await typeIn(target, '2');
    await waitFor(`${target}.getAttribute('data-rejected') === null`);
    if (target === successInput) {
      assert.equal(await evaluate(callerMessage(target)), 'On track');
      assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), null);
    } else {
      assert.equal(await evaluate(`${target}.closest('.astryx-field').querySelector('.astryx-field-status')`), null);
      assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), 'true', 'caller error survives valid entry correction');
    }
  }

  // Inherited blur-or-enter also waits for Enter, and repeated rejected commits
  // keep exactly one successful form value. Refocus alone does not edit text.
  await typeDraft('3');
  await evaluate(`${input}.blur()`);
  await waitFor(`${output} === '3'`);
  await typeDraft('unreadable');
  assert.equal(await evaluate(`${input}.getAttribute('data-rejected')`), null);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
  await waitFor(`${input}.getAttribute('data-rejected') === 'true'`);
  await evaluate(`${input}.blur(); ${input}.focus(); ${input}.blur()`);
  assert.deepEqual(await evaluate(`new FormData(${input}.form).getAll('quantity')`), ['3']);
  assert.equal(await evaluate(`${input}.value`), 'unreadable');
  await typeDraft('still unreadable');
  await waitFor(`${input}.name === 'quantity'`);
  assert.deepEqual(await evaluate(`new FormData(${input}.form).getAll('quantity')`), ['still unreadable']);
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.name === ''`);
  assert.deepEqual(await evaluate(`new FormData(${input}.form).getAll('quantity')`), ['3']);
  await evaluate(`document.getElementById('number-input-replace-value').click()`);
  await waitFor(`${input}.value === '7' && ${input}.getAttribute('data-rejected') === null`);
  assert.equal(await evaluate(`${input}.name`), 'quantity');
  assert.equal(await evaluate(`${input}.form.querySelector('input[type="hidden"][name="quantity"]')`), null);
  assert.deepEqual(await evaluate(`new FormData(${input}.form).getAll('quantity')`), ['7']);

  const conflicting = "document.querySelector('#number-input-form input[aria-valuemin=\"10\"]')";
  await typeIn(conflicting, '5');
  assert.equal(await evaluate(`${conflicting}.getAttribute('aria-invalid')`), null);
  await evaluate(`${conflicting}.blur()`);
  await waitFor(`${conflicting}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${conflicting}.value`), '5');
  assert.equal(await evaluate(callerMessage(conflicting)), 'Enter a valid number.');
  assert.equal(await evaluate(`${conflicting}.getAttribute('aria-valuenow')`), null, 'impossible range never commits a numeric draft');
  await typeIn(conflicting, '6');
  await evaluate(`${conflicting}.blur()`);
  assert.equal(await evaluate(`${conflicting}.value`), '6');
  assert.equal(await evaluate(`${conflicting}.getAttribute('aria-invalid')`), 'true');
  await typeIn(conflicting, '');
  await waitFor(`${conflicting}.getAttribute('aria-invalid') === null`);
  assert.deepEqual(exceptions, []);
  console.log('NumberInput: accessible name and description, keyboard step, draft commits, rejection retention, and form behavior passed');
});
