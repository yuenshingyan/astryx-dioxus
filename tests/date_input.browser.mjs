import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8325'});
  const input = "document.querySelector('#date-input-examples input[name=start]')";
  const output = "document.getElementById('date-input-value').textContent";
  await waitFor(input);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${input}.labels[0].textContent.trim()`), 'Start date ∙ Required');
  assert.equal(await evaluate(`document.getElementById(${input}.getAttribute('aria-describedby')).textContent`), 'Choose a date in 2024.');
  assert.ok(await evaluate(`${input}.validity.valueMissing`));
  const changeDate = date => evaluate(`${input}.value = ${JSON.stringify(date)}; ${input}.dispatchEvent(new Event('change', {bubbles:true}))`);
  for (const date of ['2024-01-01', '2024-12-31']) {
    await changeDate(date);
    await waitFor(`${output} === ${JSON.stringify(date)}`);
    assert.ok(await evaluate(`${input}.validity.valid`));
  }
  for (const [date, flag] of [['2023-12-31', 'rangeUnderflow'], ['2025-01-01', 'rangeOverflow']]) {
    await changeDate(date);
    // Give a wrongly emitted change time to render before checking the controlled value.
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())))');
    assert.ok(await evaluate(`${input}.validity.${flag}`));
    assert.equal(await evaluate(output), '2024-12-31');
  }
  assert.equal(await evaluate(`${input}.getAttribute('aria-invalid')`), null, 'Native rejection waits for commit');
  await evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true, cancelable:true}))`);
  await waitFor(`${input}.getAttribute('aria-invalid') === 'true' && ${input}.value === '2024-12-31'`);
  await evaluate(`${input}.value = '2024-02-29'; ${input}.dispatchEvent(new Event('input', {bubbles:true}))`);
  await waitFor(`${output} === '2024-02-29'`);
  assert.deepEqual(await evaluate(`Array.from(new FormData(${input}.form))`), [['start', '2024-02-29']]);
  const clear = `${input}.form.querySelector('button[aria-label="Clear Start date"]')`;
  assert.equal(await evaluate(`${input}.form.querySelectorAll('.astryx-input-clear-button').length`), 1);
  const toggle = "document.getElementById('date-input-toggle-loading')";
  const spinner = `${input}.closest('.astryx-date-input__entry').querySelector('.astryx-spinner[aria-hidden=true]')`;
  await evaluate(`${input}.focus(); ${toggle}.click()`);
  await waitFor(`${input}.getAttribute('aria-busy') === 'true' && ${spinner} && !${clear}`);
  assert.ok(await evaluate(`${input}.readOnly && !${input}.disabled && document.activeElement === ${input}`));
  assert.deepEqual(await evaluate(`Array.from(new FormData(${input}.form))`), [['start', '2024-02-29']]);
  await evaluate(`${input}.value = '2024-03-01'; ${input}.dispatchEvent(new Event('change', {bubbles:true}))`);
  assert.equal(await evaluate(output), '2024-02-29');
  await evaluate(`${input}.value = '2024-02-29'; ${toggle}.click()`);
  await waitFor(`!${input}.hasAttribute('aria-busy') && !${input}.readOnly && !${spinner} && ${clear}`);
  await evaluate(`window.nativeDateEvents = 0; for (const type of ['input','change']) ${input}.addEventListener(type, () => window.nativeDateEvents++); ${clear}.focus()`);
  for (const type of ['keyDown','keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13, ...(type === 'keyDown' ? {text:'\r'} : {})});
  await waitFor(`${output} === 'No date selected' && document.activeElement === ${input} && !${clear}`);
  assert.ok(await evaluate(`${input}.validity.valueMissing && window.nativeDateEvents === 0`));
  const review = "document.querySelector('#date-input-status-example input')";
  assert.ok(await evaluate(`${review}.validity.valid && ${review}.getAttribute('aria-invalid') === 'true'`));
  assert.deepEqual(await evaluate(`${review}.getAttribute('aria-describedby').split(' ').map(id => document.getElementById(id).textContent.trim())`), ['Choose a working day.', 'This date falls on a weekend.']);
  assert.equal(await evaluate(`document.querySelector('#date-input-status-example .astryx-field-status').dataset.variant`), 'detached');
  const start = "document.getElementById('date-input-start')";
  const booking = "document.getElementById('date-input-booking')";
  const type = (target, text) => evaluate(`${target}.value = ${JSON.stringify(text)}; ${target}.dispatchEvent(new Event('input', {bubbles:true}))`);
  const key = (target, key, altKey = false) => evaluate(`${target}.dispatchEvent(new KeyboardEvent('keydown', ${JSON.stringify({key, altKey, bubbles:true, cancelable:true})}))`);
  await evaluate(`${start}.focus()`);
  await key(start, 'ArrowDown', true);
  await waitFor(`${start}.getAttribute('aria-expanded') === 'true'`);
  assert.ok(await evaluate(`document.activeElement === ${start}`));
  await key(start, 'Escape');
  await waitFor(`${start}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${start}`);

  await evaluate(`${booking}.focus()`);
  await type(booking, 'not a date');
  assert.equal(await evaluate(`${booking}.getAttribute('aria-invalid')`), null);
  await key(booking, 'Enter');
  await waitFor(`${booking}.getAttribute('aria-invalid') === 'true'`);
  await type(booking, '2028-02-29');
  await waitFor(`document.getElementById('date-input-booking-status')?.textContent.includes('allowed range')`);
  await type(booking, '٢٠٢٨-٠٢-١٠');
  await waitFor(`document.getElementById('date-input-booked').textContent === 'Booked: 2028-02-10'`);
  assert.equal(await evaluate(`${booking}.getAttribute('aria-invalid')`), null);
  assert.equal(await evaluate(`${booking}.value`), '٢٠٢٨-٠٢-١٠', 'The acknowledged ISO value must not replace the active draft');
  await key(booking, 'Enter');
  await waitFor(`${booking}.value === 'February 10, 2028'`);

  // :17 — exercise the published optional Clearable example, not the required native fixture.
  const eventDate = `document.getElementById(Array.from(document.querySelectorAll('#date-input-examples label')).find(label => label.textContent.trim() === 'Event date').htmlFor)`;
  const eventExample = `${eventDate}.closest('.astryx-date-input').parentElement`;
  const eventClear = `${eventExample}.querySelector('button[aria-label="Clear Event date"]')`;
  await waitFor(`${eventDate}.value === 'April 6, 2026' && ${eventClear}`);
  assert.equal(await evaluate(`${eventExample}.querySelector('output').textContent`), 'Selected: 2026-04-06');
  assert.equal(await evaluate(`${eventDate}.required`), false, 'Clearable example is optional');
  assert.equal(await evaluate(`document.getElementById(${eventDate}.getAttribute('aria-describedby')).textContent`), 'Pick a date for your event');
  await evaluate(`${eventClear}.focus()`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13, ...(type === 'keyDown' ? {text:'\r'} : {})});
  await waitFor(`${eventDate}.value === '' && !${eventClear} && ${eventExample}.querySelector('output').textContent === 'No date selected' && document.activeElement === ${eventDate}`);
  await type(eventDate, '2028-02-12');
  await key(eventDate, 'Enter');
  await waitFor(`${eventDate}.value === 'February 12, 2028' && ${eventClear} && ${eventExample}.querySelector('output').textContent === 'Selected: 2028-02-12'`);

  // :18 — one single date in an inclusive window, not a pair of range endpoints.
  const booked = "document.getElementById('date-input-booked').textContent";
  for (const date of ['2028-02-10', '2028-02-25']) {
    await type(booking, date);
    await key(booking, 'Enter');
    await waitFor(`${booked} === ${JSON.stringify('Booked: ' + date)} && !${booking}.hasAttribute('aria-invalid')`);
  }
  for (const date of ['2028-02-09', '2028-02-26']) {
    await type(booking, date);
    await key(booking, 'Enter');
    await waitFor(`${booking}.getAttribute('aria-invalid') === 'true'`);
    assert.equal(await evaluate(booked), 'Booked: 2028-02-25', 'Out-of-window typing cannot change the selected single date');
  }
  await type(booking, '2028-02-12');
  await key(booking, 'Enter');
  await waitFor(`${booked} === 'Booked: 2028-02-12'`);
  const picker = target => `document.getElementById(${target}.getAttribute('aria-controls'))`;
  const openPicker = async target => {
    await evaluate(`${target}.closest('.astryx-date-input__entry').querySelector('.astryx-date-input__picker').click()`);
    await waitFor(`${target}.getAttribute('aria-expanded') === 'true' && ${picker(target)}.querySelector('[data-date]')`);
  };
  await openPicker(booking);
  for (const [date, disabled] of [['2028-02-09', true], ['2028-02-10', false], ['2028-02-25', false], ['2028-02-26', true]]) {
    assert.equal(await evaluate(`${picker(booking)}.querySelector('button[data-date="${date}"]').disabled`), disabled, `Booking calendar window: ${date}`);
  }
  await evaluate(`${picker(booking)}.querySelector('button[data-date="2028-02-09"]').click()`);
  assert.equal(await evaluate(booked), 'Booked: 2028-02-12', 'Disabled calendar date does not select');
  await evaluate(`${picker(booking)}.querySelector('button[data-date="2028-02-25"]').click()`);
  await waitFor(`${booked} === 'Booked: 2028-02-25' && ${booking}.value === 'February 25, 2028' && ${booking}.getAttribute('aria-expanded') === 'false'`);

  // :20 — the actual Start date showcase supports both typed and icon/calendar entry.
  await type(start, '2028-02-12');
  assert.equal(await evaluate(`${start}.value`), '2028-02-12', 'Typing keeps the draft unformatted');
  await key(start, 'Enter');
  await waitFor(`${start}.value === 'February 12, 2028'`);
  await openPicker(start);
  await evaluate(`${picker(start)}.querySelector('button[data-date="2028-02-13"]').click()`);
  await waitFor(`${start}.value === 'February 13, 2028' && ${start}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${start}`);
  await evaluate(`${start}.closest('.astryx-date-input__entry').querySelector('button[aria-label="Clear Start date"]').click()`);
  await waitFor(`${start}.value === ''`);

  // :21/:22 — target the published recipes by heading; labels are repeated
  // elsewhere in the showcase and must not accidentally select those fixtures.
  const recipe = name => `Array.from(document.querySelectorAll('#date-input-examples h3')).find(heading => heading.textContent === ${JSON.stringify(name)}).parentElement`;
  const descriptionRecipe = recipe('Description');
  const subscription = `${descriptionRecipe}.querySelector('input:not([type=hidden])')`;
  const helper = `document.getElementById(${subscription}.getAttribute('aria-describedby'))`;
  assert.equal(await evaluate(`${descriptionRecipe}.querySelector('p').textContent`), 'Helper text explains what the field expects');
  assert.equal(await evaluate(`${subscription}.labels[0].textContent.trim()`), 'Start date');
  assert.equal(await evaluate(`${subscription}.placeholder`), 'Select a start date');
  assert.equal(await evaluate(`${subscription}.value`), '', 'Description recipe starts empty');
  assert.equal(await evaluate(`${helper}.textContent`), 'Your subscription begins on this date');
  assert.ok(await evaluate(`!!(${subscription}.labels[0].compareDocumentPosition(${helper}) & Node.DOCUMENT_POSITION_FOLLOWING) && !!(${helper}.compareDocumentPosition(${subscription}) & Node.DOCUMENT_POSITION_FOLLOWING)`), 'Helper follows label and precedes input in reading order (not visual parity)');
  await type(subscription, '2028-02-29');
  await key(subscription, 'Enter');
  await waitFor(`${subscription}.value === 'February 29, 2028'`);
  assert.equal(await evaluate(`${helper}.textContent`), 'Your subscription begins on this date', 'Helper association survives a controlled edit');

  const validationRecipe = recipe('Validation');
  const validationInput = index => `${validationRecipe}.querySelectorAll('input:not([type=hidden])')[${index}]`;
  const validationStates = [
    ['Event date', 'January 25, 2026', 'error', 'This date is already booked'],
    ['Preferred date', 'December 25, 2026', 'warning', 'This date falls on a holiday'],
    ['Start date', 'March 10, 2026', 'success', 'Date confirmed'],
  ];
  assert.equal(await evaluate(`${validationRecipe}.querySelectorAll('input:not([type=hidden])').length`), 3);
  for (const [index, [label, value, severity, message]] of validationStates.entries()) {
    const target = validationInput(index);
    const status = `document.getElementById(${target}.getAttribute('aria-describedby'))`;
    assert.equal(await evaluate(`${target}.labels[0].textContent.trim()`), label);
    assert.equal(await evaluate(`${target}.value`), value, `${severity}: pinned initial value`);
    assert.equal(await evaluate(`${target}.closest('.astryx-date-input__entry').dataset.status`), severity);
    assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), severity === 'error' ? 'true' : null);
    assert.equal(await evaluate(`${status}.textContent.trim()`), message, `${severity}: associated caller message`);
    assert.equal(await evaluate(`${status}.dataset.variant`), 'attached');
  }
  // These statuses are caller-owned, not a booking/holiday validator. Editing
  // one independent controlled date must not mutate its status or its siblings.
  for (let index = 0; index < validationStates.length; index++) {
    const target = validationInput(index);
    await type(target, '2028-02-29');
    await key(target, 'Enter');
    await waitFor(`${target}.value === 'February 29, 2028'`);
    for (const [other, [, initial, severity, message]] of validationStates.entries()) {
      const sibling = validationInput(other);
      assert.equal(await evaluate(`${sibling}.value`), other <= index ? 'February 29, 2028' : initial, 'Validation values are independently controlled');
      assert.equal(await evaluate(`${sibling}.closest('.astryx-date-input__entry').dataset.status`), severity);
      assert.equal(await evaluate(`${sibling}.getAttribute('aria-invalid')`), severity === 'error' ? 'true' : null);
      assert.equal(await evaluate(`document.getElementById(${sibling}.getAttribute('aria-describedby')).textContent.trim()`), message, 'Valid edit preserves caller-owned status');
    }
  }

  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Start date' && node.description?.value === 'Your subscription begins on this date'), 'Description recipe exposes helper text in the accessibility tree');
  for (const [label, , , message] of validationStates) {
    assert.ok(nodes.some(node => !node.ignored && node.name?.value === label && node.description?.value === message), `${label}: validation message reaches accessibility tree`);
  }
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Review date' && node.description?.value.includes('This date falls on a weekend.')));
  assert.deepEqual(exceptions, []);
  console.log('DateInput: native and typed entry, bounds, keyboard picker, clearing and disabled form exclusion passed');
});
