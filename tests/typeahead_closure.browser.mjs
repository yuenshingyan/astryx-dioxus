import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8272'});
  const office = `document.querySelector('#typeahead-examples input[placeholder="Search offices..."]')`;
  const menu = `document.getElementById(${office}.getAttribute('aria-controls'))`;
  const press = async (key, keyCode) => {
    const event = {key, code: key, windowsVirtualKeyCode: keyCode};
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const assertOfficeError = async () => {
    assert.equal(await evaluate(`${office}.labels[0].textContent.trim()`), 'Office');
    assert.equal(await evaluate(`${office}.getAttribute('aria-invalid')`), 'true');
    assert.deepEqual(await evaluate(`(() => {
      const ids = ${office}.getAttribute('aria-describedby').trim().split(/\\s+/);
      return ids.map(id => {
        const message = document.getElementById(id);
        return {text: message?.textContent.trim(), visible: Boolean(message?.getClientRects().length),
          inline: Boolean(message?.closest('.astryx-field-status'))};
      });
    })()`), [{text: 'Please select an office location', visible: true, inline: true}]);
  };

  await waitFor(office);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  // Caller-owned validation must persist through filtering, selection and clear.
  await assertOfficeError();
  await evaluate(`${office}.focus()`);
  await waitFor(`document.activeElement === ${office}`);
  await send('Input.insertText', {text: 'Lon'});
  await waitFor(`${menu}?.querySelectorAll('[role=option]').length === 1`);
  assert.equal(await evaluate(`${menu}.querySelector('[role=option]').textContent.trim()`), 'London');
  await assertOfficeError();
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${office}.value === 'London' && ${office}.getAttribute('aria-expanded') === 'false'`);
  await assertOfficeError();
  await evaluate(`document.querySelector('#typeahead-examples button[aria-label="Clear Office selection"]').click()`);
  await waitFor(`${office}.value === ''`);
  await assertOfficeError();
  assert.deepEqual(exceptions, []);
  console.log('Typeahead With Validation: inline error and description persist through filtering, selection and clear');
});
