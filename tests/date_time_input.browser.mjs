import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8327'});
  const form = "document.querySelector('#date-time-input-examples form')";
  const date = `${form}.querySelector('input[type=date]')`;
  const time = `${form}.querySelector('input[type=time]')`;
  const output = "document.getElementById('date-time-input-value').textContent";
  const change = (input, value) => evaluate(`${input}.value = ${JSON.stringify(value)}; ${input}.dispatchEvent(new Event('change', {bubbles:true}))`);
  await waitFor(`${form} && ${date} && ${time}`);
  assert.equal(await evaluate(`${date}.labels[0].textContent`), 'Meeting time');
  assert.equal(await evaluate(`${time}.getAttribute('aria-label')`), 'Time');
  assert.deepEqual(await evaluate(`[${date}.min, ${date}.max, ${time}.min, ${time}.max]`), ['2024-02-29', '2024-03-02', '', '']);
  await change(time, '13:00');
  assert.equal(await evaluate(output), 'No date and time selected');
  await change(date, '2024-02-29');
  await waitFor(`${output} === '2024-02-29T14:25'`);
  assert.deepEqual(await evaluate(`Array.from(new FormData(${form}))`), [['meeting', '2024-02-29T14:25']]);
  assert.deepEqual(await evaluate(`[${time}.min, ${time}.max, ${time}.validity.valid]`), ['14:25', '', true]);
  assert.ok(await evaluate(`${time}.value = '14:24'; ${time}.validity.rangeUnderflow`));
  await evaluate(`${time}.dispatchEvent(new Event('input', {bubbles:true}))`);
  await waitFor(`${time}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(output), '2024-02-29T14:25');
  await change(time, '16:30');
  await waitFor(`${output} === '2024-02-29T16:30' && !${time}.hasAttribute('aria-invalid')`);
  await change(date, '2024-02-28');
  assert.ok(await evaluate(`!${date}.hasAttribute('aria-invalid')`));
  await evaluate(`${date}.dispatchEvent(new KeyboardEvent('keydown', {bubbles:true, key:'Enter'}))`);
  await waitFor(`${date}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(output), '2024-02-29T16:30');
  await change(date, '2024-03-02');
  await waitFor(`${output} === '2024-03-02T15:00' && ${time}.max === '15:00'`);
  assert.deepEqual(await evaluate(`[${time}.min, ${time}.validity.valid]`), ['', true]);
  assert.ok(await evaluate(`${time}.value = '15:01'; ${time}.validity.rangeOverflow`));
  await change(date, '');
  await waitFor(`${output} === 'No date and time selected' && ${time}.value === ''`);
  await change(date, '2024-03-01');
  await waitFor(`${output}.startsWith('2024-03-01T')`);
  assert.match(await evaluate(output), /^2024-03-01T\d{2}:\d{2}$/);
  assert.deepEqual(await evaluate(`[${time}.min, ${time}.max]`), ['', '']);
  const clear = `${form}.querySelector('button[aria-label="Clear Meeting time"]')`;
  await waitFor(clear);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const toggle = "document.getElementById('date-time-input-toggle-loading')";
  const spinner = `${form}.querySelector('.astryx-date-time-input__loading .astryx-spinner[aria-hidden=true]')`;
  const committed = await evaluate(output);
  await evaluate(`${date}.focus(); ${toggle}.click()`);
  await waitFor(`${date}.getAttribute('aria-busy') === 'true' && ${time}.getAttribute('aria-busy') === 'true' && ${spinner} && !${clear}`);
  assert.ok(await evaluate(`${date}.readOnly && ${time}.readOnly && document.activeElement === ${date}`));
  assert.deepEqual(await evaluate(`Array.from(new FormData(${form}))`), [['meeting', committed]]);
  await change(date, '2024-03-02');
  await change(time, committed.endsWith('T10:00') ? '11:00' : '10:00');
  assert.equal(await evaluate(output), committed);
  assert.deepEqual(await evaluate(`Array.from(new FormData(${form}))`), [['meeting', committed]]);
  await evaluate(`${date}.value = ${JSON.stringify(committed.slice(0, 10))}; ${time}.value = ${JSON.stringify(committed.slice(11))}`);
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${date}.readOnly && !${time}.readOnly && !${date}.hasAttribute('aria-busy') && !${time}.hasAttribute('aria-busy') && !${spinner} && ${clear}`);
  await evaluate(`window.segmentEvents = 0; for (const segment of [${date}, ${time}]) for (const type of ['focus','input','change']) segment.addEventListener(type, () => window.segmentEvents++); ${clear}.focus()`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Enter', code:'Enter', windowsVirtualKeyCode:13, ...(type === 'keyDown' ? {text:'\r'} : {})});
  await waitFor(`${output} === 'No date and time selected' && ${date}.value === '' && ${time}.value === '' && !${clear}`);
  assert.equal(await evaluate('window.segmentEvents'), 0);
  assert.deepEqual(await evaluate(`Array.from(new FormData(${form}))`), [['meeting', '']]);
  const example = "document.getElementById('date-time-input-status-example')";
  const descriptions = ['Choose an available review slot.', 'This review slot is already booked.'];
  for (const type of ['date', 'time']) {
    const segment = `${example}.querySelector('input[type=${type}]')`;
    assert.ok(await evaluate(`${segment}.validity.valid && ${segment}.getAttribute('aria-invalid') === 'true'`));
    assert.deepEqual(await evaluate(`${segment}.getAttribute('aria-describedby').split(' ').map(id => document.getElementById(id).textContent.trim())`), descriptions);
  }
  assert.equal(await evaluate(`${example}.querySelectorAll('.astryx-field-status').length`), 1);
  assert.equal(await evaluate(`document.getElementById('review-slot-status').dataset.variant`), 'detached');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Review date', 'Review time']) {
    assert.ok(nodes.some(node => !node.ignored && node.name?.value === name && node.description?.value.includes(descriptions[1])));
  }
  const field = `${form}.querySelector('.astryx-date-time-input')`;
  const segments = `${field}.querySelectorAll('.astryx-date-time-input__segment')`;
  const rows = `Array.from(${segments}, segment => segment.getBoundingClientRect().top)`;
  const viewportWidth = await evaluate('window.innerWidth');
  await evaluate(`${field}.style.width = '400px'`);
  let [dateTop, timeTop] = await evaluate(rows);
  assert.equal(dateTop, timeTop);
  await evaluate(`${field}.style.width = '399px'`);
  [dateTop, timeTop] = await evaluate(rows);
  assert.ok(timeTop > dateTop);
  assert.equal(await evaluate('window.innerWidth'), viewportWidth, 'wrap follows available width, not viewport');
  assert.ok(await evaluate(`Array.from(${segments}).every(segment => Math.abs(segment.getBoundingClientRect().width - ${field}.querySelector('.astryx-date-time-input__segments').getBoundingClientRect().width) < 1)`), 'stacked segments fill the row');
  assert.deepEqual(await evaluate(`Array.from(${field}.querySelectorAll('.astryx-date-time-input__display'), node => node.textContent)`), ['Select a date', 'Select a time']);

  const validation = `Array.from(document.querySelectorAll('#date-time-input-examples h3')).find(node => node.textContent === 'DateTimeInput — Validation').nextElementSibling`;
  assert.equal(await evaluate(`${validation}.querySelectorAll('.astryx-date-time-input').length`), 3);
  for (const [index, label, dateValue, timeValue, severity, message] of [
    [0, 'Meeting time', '2026-01-25', '09:00', 'error', 'This time slot is already booked'],
    [1, 'Preferred time', '2026-12-25', '14:00', 'warning', 'This falls outside business hours'],
    [2, 'Start time', '2026-03-10', '10:30', 'success', 'Time confirmed'],
  ]) {
    const field = `${validation}.querySelectorAll('.astryx-date-time-input')[${index}]`;
    assert.equal(await evaluate(`${field}.querySelector('label').textContent.trim()`), label);
    assert.deepEqual(await evaluate(`Array.from(${field}.querySelectorAll('input'), input => input.value)`), [dateValue, timeValue]);
    assert.equal(await evaluate(`${field}.querySelector('.astryx-field-status').textContent.trim()`), message);
    assert.ok(await evaluate(`Array.from(${field}.querySelectorAll('.astryx-date-time-input__segment')).every(segment => segment.dataset.status === '${severity}')`));
    assert.ok(await evaluate(`Array.from(${field}.querySelectorAll('input')).every(input => input.hasAttribute('aria-invalid') === ${severity === 'error'})`));
    // The recipe is controlled: edits update its segment value without inventing business validation.
    const edited = `${field}.querySelector('input[type=time]')`;
    await change(edited, '15:45');
    await waitFor(`${edited}.value === '15:45'`);
    assert.equal(await evaluate(`${field}.querySelector('.astryx-field-status').textContent.trim()`), message);
  }

  const localeExample = "document.getElementById('date-time-input-native-format')";
  const nativeTimes = `${localeExample}.querySelectorAll('input[type=time]')`;
  await waitFor(`${nativeTimes}[0]?.dataset.hasDisplay && ${nativeTimes}[1]?.dataset.hasDisplay`);
  assert.deepEqual(await evaluate(`Array.from(${nativeTimes}, input => input.nextElementSibling.textContent.replace(/\\s+/g, ' '))`), ['14:30', '2:30 PM']);
  assert.deepEqual(await evaluate(`Array.from(${nativeTimes}, input => input.value)`), ['14:30', '14:30']);
  const disabledDate = `${localeExample}.querySelector('input[type=date]')`;
  const tooltip = `document.getElementById(${disabledDate}.getAttribute('aria-describedby'))`;
  await evaluate(`${disabledDate}.focus()`);
  await waitFor(`document.activeElement === ${disabledDate} && ${tooltip}.matches(':popover-open')`);
  for (let step = 0; step < 5 && await evaluate(`document.activeElement === ${disabledDate}`); step++) {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key:'Tab', code:'Tab', windowsVirtualKeyCode:9});
  }
  await waitFor(`document.activeElement === ${nativeTimes}[0] && ${tooltip}.matches(':popover-open')`);
  for (const input of [disabledDate, `${nativeTimes}[0]`]) {
    assert.ok(await evaluate(`${input}.readOnly && !${input}.disabled`));
    assert.equal(await evaluate(`${input}.getAttribute('aria-describedby')`), await evaluate(`${tooltip}.id`));
    assert.equal(await evaluate(`${tooltip}.textContent`), 'Published schedules cannot be edited.');
  }
  assert.deepEqual(exceptions, []);
  console.log('DateTimeInput: native commits, loading and clearing, intrinsic layout, closed formats, and disabled reason passed');
});
