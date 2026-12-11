import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8278'});
  const root = "document.getElementById('toast-examples')";
  const info = `${root}?.querySelector('.astryx-toast-surface__body[role=status]')`;
  const error = `${root}?.querySelector('.astryx-toast-surface__body[role=alert]')`;
  const trigger = "document.getElementById('toast-timed-trigger')";
  await waitFor(`${info}?.textContent === 'Document saved successfully'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const hosted = '#toast-patterns + .astryx-toast-viewport .astryx-toast-viewport__row:not([data-exiting])';
  const row = text => `[...document.querySelectorAll('${hosted}')].find(row =>\n    row.querySelector('.astryx-hosted-toast__body')?.textContent.trim() === ${JSON.stringify(text)})`;
  const button = text => `[...document.querySelectorAll('#toast-patterns button')].find(button =>\n    button.textContent.trim() === ${JSON.stringify(text)})`;
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const click = target => evaluate(`(${target}).click()`);
  const dismissRow = text => click(`${row(text)}.querySelector('[aria-label=Dismiss]')`);
  const showcaseToast = row('Document saved successfully');
  await click(`${root}.querySelector('.astryx-toast-surface__actions button:not([aria-label=Dismiss])')`);
  await waitFor(`Boolean(${showcaseToast})`);
  // Toast:08 is an imperative viewport notification, not a second inline preview.
  assert.equal(await evaluate(`document.querySelectorAll('${hosted}').length`), 1);
  assert.equal(await evaluate(`${showcaseToast}.dataset.duration`), '5000');
  assert.equal(await evaluate(`${showcaseToast}.querySelectorAll('[aria-label=Dismiss]').length`), 1);
  assert.equal(await evaluate(`${info}.closest('.astryx-toast-surface').hasAttribute('data-duration')`), false);
  await waitFor(`document.querySelector('[data-astryx-live-region=polite]')?.textContent.includes('Document saved successfully')`);
  // Ignore the dismiss Button's independent loading status, not any toast live region.
  assert.equal(await evaluate(`(() => {
    const row = ${showcaseToast};
    const live = ':is([role=status],[role=alert],[aria-live]):not(.astryx-button__status)';
    return row.matches(live) || Boolean(row.querySelector(live));
  })()`), false);
  await dismissRow('Document saved successfully');
  await waitFor(`!${showcaseToast}`);
  assert.equal(await evaluate(`${info}?.textContent`), 'Document saved successfully');
  await click(`${info}.closest('.astryx-toast-surface').querySelector('[aria-label=Dismiss]')`);
  await waitFor(`!${info}`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${error}?.textContent === 'Could not save document'`);
  const dismiss = `${error}.closest('.astryx-toast-surface').querySelector('[aria-label=Dismiss]')`;
  await evaluate(`${dismiss}.focus()`);
  await new Promise(resolve => setTimeout(resolve, 1750));
  assert.equal(await evaluate(`${error}?.textContent`), 'Could not save document');
  await evaluate(`${trigger}.focus()`);
  await waitFor(`!${error}`);

  const report = "document.querySelector('a[href=\"#toast-example-report\"]')";
  assert.equal(await evaluate(`Boolean(${report} && !${report}.closest('.astryx-toast-surface').hasAttribute('data-duration'))`), true);
  await click(button('Undo'));
  await waitFor(`Boolean(${row('Undo successful')})`);
  await dismissRow('Undo successful');

  await click(button('Offline (ignore)'));
  await waitFor(`Boolean(${row('You are offline')})`);
  const offlineId = await evaluate(`${row('You are offline')}.dataset.toastId`);
  await click(button('Offline (ignore)'));
  await click(button('Progress (overwrite)'));
  await waitFor(`Boolean(${row('Uploading… 17%')})`);
  await click(button('Progress (overwrite)'));
  await waitFor(`Boolean(${row('Uploading… 34%')}) && !${row('Uploading… 17%')}`);
  assert.equal(await evaluate(`${row('You are offline')}.dataset.toastId`), offlineId);
  await dismissRow('You are offline');
  await dismissRow('Uploading… 34%');

  await click(byId('toast-show-upload'));
  await waitFor(`Boolean(${row('Uploading file…')})`);
  await click(button('Dismiss via code'));
  await waitFor(`!${row('Uploading file…')}`);

  const next = byId('toast-show-next');
  await click(next);
  await waitFor(`Boolean(${row('Changes saved.')})`);
  await click(next);
  await waitFor(`Boolean(${row('Failed to upload file.')})`);
  await send('Emulation.setDeviceMetricsOverride', {width: 240, height: 850, deviceScaleFactor: 1, mobile: false});
  await click(next);
  const newest = row('Message sent to Sarah Chen.');
  await waitFor(`Boolean(${newest}) && ${newest}.hasAttribute('data-settled')`);
  assert.equal(await evaluate(`${newest}.dataset.duration`), '5000');
  assert.equal(await evaluate(`${row('Failed to upload file.')}.hasAttribute('data-duration')`), false);
  assert.equal(await evaluate(`${newest}.getBoundingClientRect().top > ${row('Failed to upload file.')}.getBoundingClientRect().top`), true);
  assert.equal(await evaluate(`(() => {
    const row = ${newest};
    const rect = row.getBoundingClientRect();
    const body = row.querySelector('.astryx-hosted-toast__body');
    return rect.left > 0 && rect.right < window.innerWidth
      && getComputedStyle(body).overflowWrap === 'anywhere' && body.scrollWidth === body.clientWidth;
  })()`), true);
  await send('Emulation.setDeviceMetricsOverride', {width: 1200, height: 1600, deviceScaleFactor: 1, mobile: false});
  await dismissRow('Message sent to Sarah Chen.');
  await dismissRow('Failed to upload file.');
  // The first info row may already have timed out.
  await evaluate(`${row('Changes saved.')}?.querySelector('[aria-label=Dismiss]').click()`);
  await waitFor(`!document.querySelector('${hosted}')`);

  for (const [text, duration] of [['Changes saved successfully.', '5000'], ['Failed to save changes.', null]]) {
    await click(`[...document.querySelectorAll('#toast-patterns .astryx-toast-surface__body')]
      .find(body => body.textContent === ${JSON.stringify(text)}).parentElement.querySelector('button')`);
    await waitFor(`Boolean(${row(text)})`);
    assert.equal(await evaluate(`${row(text)}.getAttribute('data-duration')`), duration);
    if (duration) await waitFor(`!${row(text)}`);
    else await dismissRow(text);
  }

  const save = byId('toast-settings-save');
  const fail = byId('toast-settings-fail');
  const name = byId('toast-settings-name');
  const success = row('Settings saved');
  const failure = row('Could not save settings');
  const undo = `${success}.querySelector('button:not([aria-label=Dismiss])')`;
  await evaluate(`(() => {
    const input = ${name};
    input.value = 'Grace Hopper';
    input.dispatchEvent(new Event('input', {bubbles: true}));
  })()`);
  await click(save);
  await waitFor(`Boolean(${success})`);
  await click(save);
  await waitFor(`Boolean(${success})`);
  assert.equal(await evaluate(`document.querySelectorAll('${hosted}').length`), 1);
  await click(undo);
  await waitFor(`${name}.value === 'Ada Lovelace' && !${success}`);

  await evaluate(`${save}.focus()`);
  await click(save);
  await waitFor(`Boolean(${success})`);
  await evaluate(`${undo}.focus()`);
  await click(fail);
  await waitFor(`${fail}.checked`);
  await click(save);
  await waitFor(`Boolean(${failure}) && !${success}`);
  await waitFor(`${failure}.contains(document.activeElement)`);
  await dismissRow('Could not save settings');
  await waitFor(`document.activeElement === ${save}`);

  assert.deepEqual(exceptions, []);
  console.log('Toast: inline timing and dismissal, hosted announcements, seven patterns, and focus handoff passed');
});
