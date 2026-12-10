import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only. No raster reference or spoken-output claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8322'});
  await waitFor(`document.getElementById('description-area')?.value === 'Initial description'`);
  const showcase = `Array.from(document.querySelectorAll('#text-area-examples h3')).find(node => node.textContent === 'Text Area').nextElementSibling.querySelector('textarea')`;
  assert.deepEqual(await evaluate(`(() => {
    const control = ${showcase};
    return [control.value, control.placeholder, control.labels[0].textContent.trim(),
      control.rows, control.hasAttribute('maxlength')];
  })()`), ['', 'Enter a description...', 'Description', 3, false]);
  await evaluate(`(${showcase}).focus()`);
  await send('Input.insertText', {text: 'A description 😀🇺🇸'});
  await waitFor(`(${showcase}).value === 'A description 😀🇺🇸'`);
  // A placeholder is not the accessible name and disappears independently of it.
  assert.equal(await evaluate(`(${showcase}).matches(':placeholder-shown')`), false);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'textbox'
    && node.name?.value === 'Description' && node.value?.value === 'A description 😀🇺🇸'));
  const iconField = `Array.from(document.querySelectorAll('#text-area-examples textarea')).find(control => control.labels[0]?.textContent.trim() === 'Meeting notes')`;
  assert.deepEqual(await evaluate(`(() => {
    const control = ${iconField};
    const description = document.getElementById(control.getAttribute('aria-describedby'));
    const icon = control.parentElement.querySelector('.astryx-text-area__icon');
    return [control.placeholder, description.textContent, icon.getAttribute('aria-hidden'),
      !!icon.querySelector('svg'), control.contains(icon)];
  })()`), ['What was discussed?', 'Capture key decisions and action items.', 'true', true, false]);
  assert.deepEqual(exceptions, []);
  console.log('TextArea closure: named placeholder example, controlled editing, native accessible label and leading icon assertions passed');
});
