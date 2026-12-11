import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior only: this suite neither captures nor certifies pinned appearance.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8323'});
  const root = "document.getElementById('number-input-precision')";
  const input = `${root}.querySelector('input')`;
  const changes = "document.getElementById('number-input-precision-changes').textContent";
  // Navigation can resolve before the showcase mounts; keep polling a missing root.
  await waitFor(`${root}?.querySelector('input')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const key = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code});
    }
  };
  const insert = async text => {
    await evaluate(`${input}.focus(); ${input}.select()`);
    await send('Input.insertText', {text});
    await waitFor(`${input}.value === ${JSON.stringify(text)}`);
  };
  const expectValue = async (value, count) => {
    await waitFor(`${input}.getAttribute('aria-valuenow') === ${JSON.stringify(value)} && ${changes} === '${count}'`);
  };
  assert.equal(await evaluate(`${input}.placeholder`), 'Enter weight');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-number-input__units').textContent`), 'kg');
  assert.deepEqual(await evaluate(`[${input}.getAttribute('aria-valuemin'), ${input}.getAttribute('aria-valuemax')]`), ['-0.25', '1.125']);
  await evaluate(`${input}.focus()`);
  await key('ArrowUp', 38);
  await expectValue('0.125', 1);
  await key('ArrowDown', 40);
  await expectValue('0', 2);

  // Ordinary range violations are unaltered drafts, then clamp at commit.
  await insert('-9');
  await expectValue('0', 2);
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  await key('Enter', 13);
  await expectValue('-0.25', 3);
  assert.equal(await evaluate(`${input}.value`), '-0.25');
  await evaluate(`${input}.blur()`);
  await expectValue('-0.25', 3);
  await insert('9');
  await evaluate(`${input}.blur()`);
  await expectValue('1.125', 4);
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  await evaluate(`${input}.focus()`);
  await key('ArrowUp', 38);
  await expectValue('1.125', 4); // No unchanged callback at the bound.

  // Native insertion is not filtered; rejection starts at Enter, not typing.
  await insert('not a number');
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null);
  assert.equal(await evaluate(`${root}.querySelector('.astryx-field-status')`), null);
  await key('Enter', 13);
  await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${input}.value`), 'not a number');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-field-status').textContent.trim()`), 'Enter a valid number.');
  await evaluate(`${input}.blur()`);
  assert.equal(await evaluate(`${input}.value`), 'not a number');
  await expectValue('1.125', 4);
  await insert('0.50');
  await waitFor(`${input}.getAttribute('aria-invalid') === null`);
  await expectValue('1.125', 4);
  await key('Enter', 13);
  await expectValue('0.5', 5);
  assert.equal(await evaluate(`${input}.value`), '0.50');
  await evaluate(`${input}.blur()`);
  await waitFor(`${input}.value === '0.5'`);
  await expectValue('0.5', 5); // Enter followed by blur commits only once.

  // Wheel defaults to enabled, but modifiers and horizontal-only input pass through.
  await evaluate(`${input}.focus()`);
  for (const options of [{deltaY: 0, deltaX: 1}, ...['altKey', 'ctrlKey', 'metaKey', 'shiftKey'].map(key => ({deltaY: -1, [key]: true}))]) {
    assert.equal(await evaluate(`${input}.dispatchEvent(new WheelEvent('wheel', {bubbles: true, cancelable: true, ...${JSON.stringify(options)}}))`), true);
    await expectValue('0.5', 5);
  }
  assert.equal(await evaluate(`${input}.dispatchEvent(new WheelEvent('wheel', {bubbles: true, cancelable: true, deltaY: -1}))`), false);
  await expectValue('0.625', 6);
  await evaluate(`${root}.querySelector('button[aria-label="Clear Weight"]').click()`);
  await waitFor(`${input}.value === '' && !${input}.hasAttribute('aria-valuenow') && ${changes} === '7'`);
  // Assigned recipes: exercise their actual caller-owned state, not a substitute fixture.
  const recipe = id => `document.getElementById('number-input-${id}')`;
  const progress = `${recipe('clearable')}.querySelector('input')`;
  const team = `${recipe('range')}.querySelector('input')`;
  const describedText = control => `(${control}.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean).map(id => document.getElementById(id)?.textContent.trim())`;
  const editRecipe = async (control, text, boundary) => {
    await evaluate(`${control}.focus(); ${control}.select()`);
    await send('Input.insertText', {text});
    await waitFor(`${control}.value === ${JSON.stringify(text)}`);
    if (boundary === 'Enter') await key('Enter', 13);
    else await evaluate(`${control}.blur()`);
  };
  assert.equal(await evaluate(`${progress}.value`), '75');
  assert.deepEqual(await evaluate(`[${progress}.getAttribute('aria-valuemin'), ${progress}.getAttribute('aria-valuemax')]`), ['0', '100']);
  assert.deepEqual(await evaluate(describedText(progress)), ['%']);
  await evaluate(`${recipe('clearable')}.querySelector('button[aria-label="Clear Progress"]').click()`);
  await waitFor(`${progress}.value === '' && !${progress}.hasAttribute('aria-valuenow') && !${recipe('clearable')}.querySelector('button')`);
  assert.equal(await evaluate(`document.activeElement === ${progress}`), true);
  assert.deepEqual(await evaluate(describedText(progress)), ['%']);
  await editRecipe(progress, '150', 'Enter');
  await waitFor(`${progress}.value === '100' && ${progress}.getAttribute('aria-valuenow') === '100'`);
  await editRecipe(progress, '-1', 'blur');
  await waitFor(`${progress}.value === '0' && ${progress}.getAttribute('aria-valuenow') === '0'`);
  assert.ok(await evaluate(`${recipe('clearable')}.querySelector('button[aria-label="Clear Progress"]') !== null`));

  assert.equal(await evaluate(`${team}.value`), '3');
  assert.equal(await evaluate(`${team}.placeholder`), '1–50');
  assert.deepEqual(await evaluate(`[${team}.getAttribute('aria-valuemin'), ${team}.getAttribute('aria-valuemax')]`), ['1', '50']);
  assert.deepEqual(await evaluate(describedText(team)), ['Number of people on the team']);
  await editRecipe(team, '0', 'Enter');
  await waitFor(`${team}.value === '1' && ${team}.getAttribute('aria-valuenow') === '1'`);
  await editRecipe(team, '51', 'blur');
  await waitFor(`${team}.value === '50' && ${team}.getAttribute('aria-valuenow') === '50'`);
  assert.deepEqual(await evaluate(describedText(team)), ['Number of people on the team']);
  assert.equal(await evaluate(`${recipe('range')}.querySelector('button')`), null);

  // NumberInputWithUnits: the actual Discount recipe, not the status percent example.
  const discountRoot = recipe('with-units');
  const discount = `${discountRoot}.querySelector('input')`;
  assert.equal(await evaluate(`${discountRoot}.querySelector('h3').textContent`), 'NumberInput — With Units');
  assert.equal(await evaluate(`document.querySelector('label[for="' + ${discount}.id + '"]').textContent.trim()`), 'Discount');
  assert.equal(await evaluate(`${discount}.placeholder`), 'Enter discount');
  assert.deepEqual(await evaluate(`[${discount}.value, ${discount}.getAttribute('aria-valuenow'), ${discount}.getAttribute('aria-valuemin'), ${discount}.getAttribute('aria-valuemax')]`), ['50', '50', '0', '100']);
  assert.deepEqual(await evaluate(describedText(discount)), ['%']);
  assert.equal(await evaluate(`${discountRoot}.querySelector('button')`), null);
  const expectDiscount = async value => {
    await waitFor(`${discount}.value === '${value}' && ${discount}.getAttribute('aria-valuenow') === '${value}'`);
    assert.deepEqual(await evaluate(describedText(discount)), ['%']);
    assert.equal(await evaluate(`${discountRoot}.querySelector('.astryx-number-input__units').textContent`), '%');
    assert.equal(await evaluate(`${discount}.getAttribute('aria-invalid')`), null);
  };
  await editRecipe(discount, '150', 'Enter');
  await expectDiscount('100');
  await key('ArrowUp', 38);
  await expectDiscount('100');
  await editRecipe(discount, '-1', 'blur');
  await expectDiscount('0');
  await evaluate(`${discount}.focus()`);
  await key('ArrowDown', 40);
  await expectDiscount('0');
  await editRecipe(discount, '12.5', 'Enter');
  await evaluate(`${discount}.blur()`);
  await expectDiscount('12.5');
  await evaluate(`${discount}.focus(); ${discount}.select()`);
  await key('Backspace', 8);
  await waitFor(`${discount}.value === ''`);
  await evaluate(`${discount}.blur()`);
  await expectDiscount('12.5'); // This recipe is not clearable.
  assert.equal(await evaluate(`${discountRoot}.querySelector('button')`), null);

  const statuses = await evaluate(`Array.from(${recipe('statuses')}.querySelectorAll('input')).map(input => ({
    label: document.querySelector('label[for="' + input.id + '"]').textContent.trim(),
    value: input.value,
    invalid: input.getAttribute('aria-invalid'),
    severity: input.closest('.astryx-number-input__entry').dataset.status,
    descriptions: (input.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean).map(id => document.getElementById(id)?.textContent.trim()),
    icon: !!input.parentElement.querySelector('.astryx-number-input__status-icon')
  }))`);
  assert.deepEqual(statuses, [
    {label: 'Budget', value: '-5', invalid: 'true', severity: 'error', descriptions: ['Must be a positive amount'], icon: true},
    {label: 'Headcount', value: '150', invalid: null, severity: 'warning', descriptions: ['Exceeds typical team size'], icon: true},
    {label: 'Completion', value: '25', invalid: null, severity: 'success', descriptions: ['On track', '%'], icon: true},
  ]);
  // Quantity's initial value/placeholder and editable fraction/zero behavior are
  // already covered by number_input; formatter/stepper parity remains blocked.
  assert.deepEqual(exceptions, []);
  console.log('NumberInput closure: fractional steps, commit counts, clamping, native drafts, rejection retention and default wheel passed');
});
