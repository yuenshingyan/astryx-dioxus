import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// State ownership regression; no screenshot or visual-parity claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8254'});
  const root = "document.getElementById('lightbox-state-ownership')";
  const panel = `${root}.querySelector('dialog:modal')`;
  const image = `${panel}?.querySelector('img')`;
  const counter = `${panel}?.querySelector('.astryx-lightbox__navigation > [role="status"]')`;
  const click = async id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const position = async (alt, text) => {
    await waitFor(`${image}?.alt === ${JSON.stringify(alt)} && ${counter}?.textContent.trim() === ${JSON.stringify(text)}`);
  };
  const navigate = async direction => evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:${direction === 'next' ? 'last' : 'first'}-child').click()`);
  await waitFor(root);
  assert.equal(await evaluate(`Boolean(${panel})`), false);
  await click('lightbox-controlled-open');
  await position('Ownership building', '2 / 3');
  await navigate('next');
  await waitFor("document.getElementById('lightbox-requested-index').textContent === 'Some(2)'");
  await position('Ownership building', '2 / 3'); // Callback alone cannot advance controlled index.
  await click('lightbox-accept-index');
  await position('Ownership coast', '3 / 3');
  assert.equal(await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:last-child').getAttribute('aria-disabled')`), 'true');
  await evaluate(`${panel}.querySelector('.astryx-lightbox__toolbar button').click()`);
  await waitFor("document.getElementById('lightbox-close-requests').textContent === '1'");
  assert.equal(await evaluate(`Boolean(${panel})`), true, 'close request must not mutate caller-owned is_open');
  await click('lightbox-accept-close');
  await waitFor(`!${panel}`);

  await click('lightbox-uncontrolled-open');
  await position('Ownership building', '2 / 3');
  await navigate('previous');
  await position('Ownership backpack', '1 / 3');
  assert.equal(await evaluate("document.getElementById('lightbox-requested-index').textContent"), 'Some(0)');
  assert.equal(await evaluate(`${panel}.querySelector('figcaption strong')`), null);
  assert.match(await evaluate(`${panel}.querySelector('figcaption').textContent`), /<strong>Plain caption<\/strong>/);
  assert.equal(await evaluate(`${panel}.querySelector('.astryx-lightbox__caption-text').querySelector(
    'a, button, input, select, textarea, [tabindex], [contenteditable]')`), null,
  'configured caller caption content has no interactive descendants (disclosure is separate)');
  assert.equal(await evaluate(`${image}.alt`), 'Ownership backpack');
  assert.equal(await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:first-child').getAttribute('aria-disabled')`), 'true');
  await navigate('next');
  await position('Ownership building', '2 / 3');
  await click('lightbox-accept-close');
  await waitFor(`!${panel}`);
  await click('lightbox-uncontrolled-open');
  await position('Ownership building', '2 / 3'); // default_index applies on a fresh mount.
  await click('lightbox-accept-close');
  await waitFor(`!${panel}`);
  await click('use-lightbox-autoplay');
  const autoplayPanel = "document.querySelector('#lightbox-examples dialog:modal')";
  const video = `${autoplayPanel}?.querySelector('video')`;
  await waitFor(`${video}?.readyState >= HTMLMediaElement.HAVE_METADATA`);
  assert.deepEqual(await evaluate(`[${video}.controls, ${video}.autoplay,
    ${autoplayPanel}.querySelector('.astryx-lightbox__stage').dataset.zoom]`), [true, true, 'false']);
  assert.equal(await evaluate(`${video}.dispatchEvent(new WheelEvent('wheel', {
    bubbles: true, cancelable: true, ctrlKey: true, deltaY: -100,
  }))`), true, 'video does not capture zoom wheel input even with has_zoom enabled');
  assert.equal(await evaluate(`getComputedStyle(${video}).transform`), 'none');
  // Autoplay is requested, not guaranteed: playback remains browser-policy owned.
  await evaluate(`${autoplayPanel}.querySelector('.astryx-lightbox__toolbar button').click()`);
  await waitFor(`!${autoplayPanel}`);
  assert.deepEqual(exceptions, []);
  console.log('Lightbox closure: controlled requests and uncontrolled navigation passed');
});
