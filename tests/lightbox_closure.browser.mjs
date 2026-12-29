import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {installLightboxMotionHelpers} from './lightbox_motion_helpers.mjs';

// State ownership and named recipe regressions; no screenshot or visual-parity claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await installLightboxMotionHelpers(send);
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
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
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
  assert.equal(await evaluate(`lightboxPose(${video}).isIdentity`), true);
  // Autoplay is requested, not guaranteed: playback remains browser-policy owned.
  await evaluate(`${autoplayPanel}.querySelector('.astryx-lightbox__toolbar button').click()`);
  await waitFor(`!${autoplayPanel}`);
  // Lightbox:09: each thumbnail opens its own index; browsing retains the modal session.
  const recipePanel = "document.querySelector('#lightbox-examples dialog:modal')";
  const recipeImage = `${recipePanel}?.querySelector('img')`;
  const recipeCounter = `${recipePanel}?.querySelector('.astryx-lightbox__navigation > [role="status"]')`;
  const galleryAlts = ['Backpack', 'Modern building', 'Coastal shoreline with ocean waves',
    'Illustrated lakeside landscape at sunset'];
  const galleryItem = async index => waitFor(`${recipeImage}?.naturalWidth > 0 &&
    ${recipeImage}.alt === ${JSON.stringify(galleryAlts[index])} &&
    ${recipeCounter}?.textContent.trim() === '${index + 1} / 4'`);
  const closeRecipe = async () => {
    await evaluate(`${recipePanel}.querySelector('.astryx-lightbox__toolbar button').click()`);
    await waitFor(`!${recipePanel}`);
  };
  assert.equal(await evaluate("document.querySelectorAll('#lightbox-gallery-grid button').length"), 4);
  for (let index = 0; index < galleryAlts.length; index++) {
    await evaluate(`document.querySelectorAll('#lightbox-gallery-grid button')[${index}].click()`);
    await galleryItem(index);
    await evaluate(`(() => {
      const dialog = ${recipePanel};
      dialog.dataset.recipeSession = 'retained';
      dialog.dataset.recipeCloses = '0';
      dialog.addEventListener('close', () => {
        dialog.dataset.recipeCloses = String(Number(dialog.dataset.recipeCloses) + 1);
      }, {once: true});
    })()`);
    const target = index === 3 ? 2 : index + 1;
    const direction = index === 3 ? 'first' : 'last';
    await evaluate(`${recipePanel}.querySelector('.astryx-lightbox__navigation button:${direction}-child').click()`);
    await galleryItem(target);
    assert.deepEqual(await evaluate(`[${recipePanel}.dataset.recipeSession,
      ${recipePanel}.dataset.recipeCloses]`), ['retained', '0'], 'browse without closing or replacing the dialog');
    await closeRecipe();
  }

  // Lightbox:10: all hook-generated triggers, both keys, click, and active visibility.
  const hookGrid = "document.getElementById('lightbox-hook-grid')";
  const hookAlts = ['Backpack', 'Blanket', 'Headphones', 'Tumbler', 'Wallet', 'Watch'];
  assert.deepEqual(await evaluate(`[...${hookGrid}.querySelectorAll('img')].map(node =>
    [node.alt, node.getAttribute('role'), node.tabIndex, node.getAttribute('aria-haspopup'),
      node.getAttribute('aria-expanded')])`),
  hookAlts.map(alt => [alt, 'button', 0, 'dialog', 'false']));
  const press = async (key, code, windowsVirtualKeyCode) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  for (let index = 0; index < hookAlts.length; index++) {
    const trigger = `${hookGrid}.querySelectorAll('img')[${index}]`;
    await evaluate(`${trigger}.scrollIntoView({block: 'center'}); ${trigger}.focus()`);
    await press('x', 'KeyX', 88);
    assert.equal(await evaluate(`Boolean(${recipePanel})`), false, 'unrelated key does not open');
    if (index % 3 === 0) await evaluate(`${trigger}.click()`);
    else if (index % 3 === 1) await press('Enter', 'Enter', 13);
    else await press(' ', 'Space', 32);
    await waitFor(`${recipeImage}?.naturalWidth > 0 &&
      ${recipeImage}.alt === ${JSON.stringify(hookAlts[index])} &&
      ${recipeCounter}?.textContent.trim() === '${index + 1} / 6'`);
    assert.deepEqual(await evaluate(`[...${hookGrid}.querySelectorAll('img')].map(node =>
      node.getAttribute('aria-expanded'))`), hookAlts.map((_, i) => String(i === index)));
    await press('Escape', 'Escape', 27);
    await waitFor(`!${recipePanel} && document.activeElement === ${trigger}`);
    assert.deepEqual(await evaluate(`[...${hookGrid}.querySelectorAll('img')].map(node =>
      node.getAttribute('aria-expanded'))`), hookAlts.map(() => 'false'));
  }

  // Lightbox:11: viewport coverage and exact active caption, not a paint comparison.
  await click('lightbox-trigger');
  await waitFor(`${recipeImage}?.naturalWidth > 0`);
  assert.deepEqual(await evaluate(`(() => {
    const r = ${recipePanel}.getBoundingClientRect();
    return [r.left, r.top, r.width, r.height];
  })()`), await evaluate('[0, 0, innerWidth, innerHeight]'));
  assert.equal(await evaluate(`${recipeImage}.alt`), 'Coastal shoreline with ocean waves');
  assert.equal(await evaluate(`${recipePanel}.querySelector('.astryx-lightbox__caption-text').textContent.trim()`),
    'A scenic coastline with waves rolling onto a sandy beach beneath a clear sky.');
  await closeRecipe();

  // Lightbox:12: synthetic regression for unclaimed video zoom/pan input even when requested.
  // Native playback/default controls are exercised by lightbox.browser.
  await click('use-lightbox-autoplay');
  await waitFor(`${video}?.readyState >= HTMLMediaElement.HAVE_METADATA`);
  assert.deepEqual(await evaluate(`(() => {
    const video = ${video};
    return [video.controls, video.playsInline,
      ${autoplayPanel}.querySelector('.astryx-lightbox__stage').dataset.zoom,
      ...['+', '-', '0', 'ArrowUp', 'ArrowDown', 'Enter', ' '].map(key =>
        video.dispatchEvent(new KeyboardEvent('keydown', {key, bubbles: true, cancelable: true}))),
      video.dispatchEvent(new WheelEvent('wheel', {deltaX: 40, deltaY: 60, bubbles: true, cancelable: true})),
      video.dispatchEvent(new MouseEvent('dblclick', {bubbles: true, cancelable: true}))];
  })()`), [true, true, 'false', ...Array(9).fill(true)]);
  await evaluate(`(() => {
    const video = ${video};
    const r = video.getBoundingClientRect();
    for (const [type, dx, buttons] of [['pointerdown', 0, 1], ['pointermove', 50, 1], ['pointerup', 50, 0]]) {
      video.dispatchEvent(new PointerEvent(type, {pointerId: 91, pointerType: 'mouse',
        clientX: r.x + r.width / 2 + dx, clientY: r.y + r.height / 2,
        button: 0, buttons, bubbles: true, cancelable: true}));
    }
  })()`);
  assert.equal(await evaluate(`getComputedStyle(${video}).transform`), 'none', 'video does not zoom or pan');
  assert.equal(await evaluate(`lightboxPose(${video}).isIdentity`), true);
  assert.equal(await evaluate(`${autoplayPanel}.querySelector('.astryx-lightbox__stage').hasAttribute('aria-pressed')`), false);
  await closeRecipe();
  assert.deepEqual(exceptions, []);
  console.log('Lightbox closure: ownership and four named recipe contracts passed');
});
