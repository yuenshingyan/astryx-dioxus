import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Complements banner.browser: these published Dismiss examples omit on_dismiss.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8218'});
  // Navigation can return before the Banner mounts; keep the readiness probe null-safe.
  const button = `document.querySelector('#banner-dismiss .astryx-banner-root .astryx-banner-dismiss')`;
  await waitFor(`${button}?.getAttribute('aria-label') === 'Dismiss Deployment complete'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`document.querySelectorAll('#banner-dismiss .astryx-banner-root').length`), 3);
  await evaluate(`${button}.focus()`);
  const tooltip = `document.getElementById(${button}.dataset.astryxButtonId + '-tooltip')`;
  await waitFor(`${tooltip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${tooltip}.textContent`), 'Dismiss');
  // Native keyboard activation, not a synthetic click; no callback removes this banner.
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`document.querySelectorAll('#banner-dismiss .astryx-banner-root').length === 2`);
  assert.equal(await evaluate(`document.getElementById('banner-dismiss').textContent.includes('Deployment complete')`), false);
  assert.equal(await evaluate(`${button}.getAttribute('aria-label')`), 'Dismiss Scheduled maintenance tonight');
  assert.deepEqual(exceptions, []);
  console.log('Banner closure: default dismiss tooltip and callback-free keyboard dismissal passed');
});
