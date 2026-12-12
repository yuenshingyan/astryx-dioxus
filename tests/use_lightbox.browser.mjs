import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Public hook fixture in the showcase; no separate caller-owned visibility/index.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8254'});
  const panel = "document.querySelector('#lightbox-examples dialog:modal')";
  const image = `${panel}?.querySelector('img')`;
  const stage = `${panel}?.querySelector('.astryx-lightbox__stage')`;
  // Ignore the nested role=status indicators owned by navigation buttons.
  const counter = `${panel}?.querySelector('.astryx-lightbox__navigation > [role="status"]')`;
  const headphones = "document.querySelector('#lightbox-hook-grid img[alt=\"Headphones\"]')";
  await waitFor(headphones);
  await evaluate(`${headphones}.click()`);
  await waitFor(`${image}?.alt === 'Headphones' && ${counter}?.textContent === '3 / 6'`);
  assert.equal(await evaluate(`${stage}.dataset.zoom`), 'false', 'hook defaults to fitted images');
  await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:last-child').click()`);
  await waitFor(`${image}?.alt === 'Tumbler' && ${counter}?.textContent === '4 / 6'`);
  assert.equal(await evaluate("document.querySelector('#lightbox-hook-grid img[alt=\"Tumbler\"]').getAttribute('aria-expanded')"), 'true', 'navigation updates the hook-owned index');
  await evaluate("document.getElementById('use-lightbox-close').click()");
  await waitFor(`!${panel}`);
  await evaluate("document.getElementById('use-lightbox-open-default').click()");
  await waitFor(`${image}?.alt === 'Backpack' && ${counter}?.textContent === '1 / 6'`);
  await evaluate(`${panel}.querySelector('button').click()`);
  await waitFor(`!${panel}`);
  assert.equal(await evaluate("document.querySelector('#lightbox-hook-grid img[alt=\"Backpack\"]').getAttribute('aria-expanded')"), 'false', 'viewer dismissal updates hook visibility');

  const video = `${panel}?.querySelector('video')`;
  await evaluate("document.getElementById('lightbox-video-trigger').click()");
  await waitFor(`${video}?.readyState >= 1`);
  assert.deepEqual(await evaluate(`[${video}.autoplay, ${video}.paused, ${video}.controls, ${video}.playsInline]`), [false, true, true, true]);
  await evaluate(`${panel}.querySelector('button').click()`);
  await waitFor(`!${panel}`);
  const result = await send('Runtime.evaluate', {
    expression: "document.getElementById('use-lightbox-autoplay').click()", userGesture: true,
  });
  assert.equal(result.exceptionDetails, undefined);
  await waitFor(`${video}?.currentTime > 0 && !${video}.paused`);
  assert.deepEqual(await evaluate(`[${video}.autoplay, ${video}.controls, ${video}.playsInline, ${stage}.dataset.zoom]`), [true, true, true, 'false'], 'autoplay works on opening with user activation; video never zooms');
  await evaluate(`${panel}.querySelector('button').click()`);
  await waitFor(`!${panel}`);
  assert.equal(await evaluate("document.querySelector('#lightbox-examples video')"), null, 'dismissal removes playback media');
  assert.deepEqual(exceptions, []);
});
console.log('useLightbox ownership, media defaults, and autoplay passed');
