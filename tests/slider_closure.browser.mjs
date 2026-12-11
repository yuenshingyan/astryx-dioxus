import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral evidence only; this suite does not assert pinned visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8298'});
  await waitFor(`document.querySelector('#slider-examples h3')`);
  await evaluate(`window.sliderRecipe = title => Array.from(document.querySelectorAll('#slider-examples h3'))
    .find(heading => heading.textContent === title).nextElementSibling`);
  const marks = `window.sliderRecipe('Slider — With Marks')`;
  const input = `${marks}.querySelector('input[type=range]')`;
  await waitFor(`${input}?.dataset.value === '50'`);
  assert.deepEqual(await evaluate(`Array.from(${marks}.querySelectorAll('.astryx-slider__mark')).map(mark => ({
    tick: mark.querySelector('.astryx-slider__tick').dataset.markValue,
    label: mark.querySelector('.astryx-slider__mark-label').textContent,
    filled: mark.hasAttribute('data-filled')
  }))`), ['0', '25', '50', '75', '100'].map((value, index) => ({tick: value, label: value, filled: index < 3})));
  assert.equal(await evaluate(`${marks}.querySelector('.astryx-slider__marks').getAttribute('aria-hidden')`), 'true');
  // Verify this recipe's own state, not the separate form demo's marks.
  await evaluate(`${input}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'End', code: 'End', windowsVirtualKeyCode: 35});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'End', code: 'End', windowsVirtualKeyCode: 35});
  await waitFor(`${input}.dataset.value === '100'`);
  assert.equal(await evaluate(`${marks}.querySelectorAll('[data-filled]').length`), 5);

  const statuses = `window.sliderRecipe('Slider — Validation States')`;
  assert.deepEqual(await evaluate(`Array.from(${statuses}.querySelectorAll('.astryx-slider')).map(field => {
    const input = field.querySelector('input[type=range]');
    const description = document.getElementById(input.getAttribute('aria-describedby'));
    return {
      label: field.querySelector('label').textContent,
      value: input.getAttribute('aria-valuenow'),
      status: field.querySelector('.astryx-slider__scale').dataset.status,
      invalid: input.getAttribute('aria-invalid'),
      message: description?.textContent.trim(),
      associated: field.contains(description),
      labelAssociated: field.querySelector('label').htmlFor === input.id
    };
  })`), [
    ['CPU Usage', '95', 'error', 'true', 'CPU usage is critically high'],
    ['Memory', '50', 'warning', null, 'Memory usage is moderate'],
    ['Disk', '75', 'success', null, 'Disk usage is healthy'],
  ].map(([label, value, status, invalid, message]) => ({label, value, status, invalid, message, associated: true, labelAssociated: true})));
  assert.deepEqual(exceptions, []);
  console.log('Slider closure: labeled ticks and validation recipe associations passed (not visual parity)');
});
