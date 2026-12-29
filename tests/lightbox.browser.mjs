import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {installLightboxMotionHelpers} from './lightbox_motion_helpers.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await installLightboxMotionHelpers(send);
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8254'});
  const trigger = "document.getElementById('lightbox-trigger')";
  const panel = "document.querySelector('#lightbox-examples dialog:modal')";
  const close = `${panel}.querySelector('button')`;
  const image = `${panel}.querySelector('img')`;
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${panel} && ${image}?.naturalWidth > 0 && document.activeElement === ${close}`);
  assert.deepEqual(await evaluate(`(() => { const r = ${panel}.getBoundingClientRect(); return [r.left,r.top,r.width,r.height]; })()`), await evaluate('[0,0,innerWidth,innerHeight]'));
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [role, name] of [['dialog', 'Media viewer'], ['image', 'Coastal shoreline with ocean waves'], ['button', 'Close']]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name), name);
  }
  assert.match(await evaluate(`${panel}.querySelector('figcaption').textContent`), /scenic coastline/);
  assert.equal(await evaluate(`${panel}.querySelector('figcaption button').getClientRects().length`), 0);
  const press = async (key, windowsVirtualKeyCode) => {
    const code = key === ' ' ? 'Space' : key;
    await send('Input.dispatchKeyEvent', {
      type: 'keyDown', key, code, windowsVirtualKeyCode, ...(key === 'Enter' && {text: '\r'}),
    });
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
    await evaluate(`lightboxSettled((${panel})?.querySelector('img'))`);
  };
  await press('Escape', 27);
  const closed = `!${panel} && document.activeElement === ${trigger}`;
  await waitFor(closed);
  await evaluate(`${trigger}.click()`);
  await waitFor(panel);
  await evaluate(`${close}.click()`);
  await waitFor(closed);
  const longTrigger = "document.getElementById('lightbox-long-caption-trigger')";
  const toggle = `${panel}.querySelector('figcaption button')`;
  const caption = `${panel}.querySelector('figcaption .astryx-text')`;
  const rect = element => `JSON.stringify(${element}.getBoundingClientRect().toJSON())`;
  await send('Emulation.setDeviceMetricsOverride', {width: 380, height: 390, deviceScaleFactor: 1, mobile: false});
  await evaluate(`${longTrigger}.focus(); ${longTrigger}.click()`);
  await waitFor(`${panel} && ${image}?.naturalWidth > 0 && ${toggle}?.getClientRects().length > 0`);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${toggle}.textContent.trim()`), 'more');
  assert.equal(await evaluate(`getComputedStyle(${caption}).webkitLineClamp`), '2');
  const fitted = await evaluate(rect(image));
  const {nodes: collapsedTree} = await send('Accessibility.getFullAXTree');
  const description = collapsedTree.find(node => !node.ignored && node.role?.value === 'dialog')?.description?.value;
  assert.match(description, /rise and fall of the tide/);
  await evaluate(`${toggle}.focus()`);
  await press('Enter', 13);
  await waitFor(`${toggle}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${toggle}.textContent.trim()`), 'less');
  assert.equal(await evaluate(`getComputedStyle(${caption}).webkitLineClamp`), 'none');
  assert.equal(await evaluate(`document.activeElement === ${toggle}`), true);
  assert.equal(await evaluate(rect(image)), fitted);
  assert.equal(await evaluate(`(() => {
    const text = document.getElementById(${toggle}.getAttribute('aria-controls'));
    text.scrollTop = text.scrollHeight;
    return text.scrollTop > 0 && ${toggle}.getBoundingClientRect().bottom <= innerHeight;
  })()`), true);
  await press('Enter', 13);
  await waitFor(`${toggle}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`document.activeElement === ${toggle}`), true);
  assert.equal(await evaluate(rect(image)), fitted);
  await press('Enter', 13);
  await waitFor(`${toggle}.getAttribute('aria-expanded') === 'true'`);
  await press('Escape', 27);
  await waitFor(`!${panel} && document.activeElement === ${longTrigger}`);
  await evaluate(`${longTrigger}.click()`);
  await waitFor(`${panel} && ${toggle}?.getClientRects().length > 0`);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${close}.click()`);
  await waitFor(`!${panel} && document.activeElement === ${longTrigger}`);

  const stage = `${panel}.querySelector('.astryx-lightbox__stage')`;
  // Buttons also contain an empty role=status indicator; select the pager itself.
  const counter = `${panel}.querySelector('.astryx-lightbox__navigation > [role="status"]')`;
  const previous = `${panel}.querySelector('.astryx-lightbox__navigation button:first-child')`;
  const next = `${panel}.querySelector('.astryx-lightbox__navigation button:last-child')`;
  const select = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const openBy = async element => {
    await evaluate(`${element}.focus(); ${element}.click()`);
    await waitFor(panel);
    // A cached image can load while the entrance still holds touch input.
    // These cases test gestures after entry, not the separate entrance guard.
    await waitFor(`${panel}.getAnimations().every(animation => animation.playState === 'finished' || animation.playState === 'idle')`);
  };
  const waitForItem = async (alt, position) => {
    try {
      await waitFor(`${panel} && ${image}?.naturalWidth > 0 &&
        ${image}.alt === ${JSON.stringify(alt)} && ${counter}?.textContent.trim() === '${position}'`);
    } catch (cause) {
      // Preserve the failing contract and expose which part failed, rather than
      // guessing at a state or asset-loading repair from a compound timeout.
      const actual = await evaluate(`(() => {
        const dialog = ${panel};
        const img = dialog?.querySelector('img');
        return {
          expected: ${JSON.stringify({alt, position})},
          dialogs: [...document.querySelectorAll('#lightbox-examples dialog')].map(node => ({
            open: node.open, requestedOpen: node.dataset.open,
            modal: node.matches(':modal'), text: node.textContent,
          })),
          image: img ? {
            alt: img.alt, src: img.src, currentSrc: img.currentSrc,
            complete: img.complete, naturalWidth: img.naturalWidth,
          } : null,
          counter: dialog?.querySelector('.astryx-lightbox__navigation > [role="status"]')?.textContent,
          focused: document.activeElement?.outerHTML,
        };
      })()`);
      throw new Error(`Lightbox gallery contract failed: ${JSON.stringify(actual)}`, {cause});
    }
  };
  const center = element => evaluate(`(() => {
    const r = ${element}.getBoundingClientRect();
    return {x: Math.round(r.x + r.width / 2), y: Math.round(r.y + r.height / 2)};
  })()`);
  const mouse = (type, at, options = {}) => send('Input.dispatchMouseEvent', {type, ...at, ...options});
  const clickAt = async (at, clickCount = 1) => {
    await mouse('mousePressed', at, {button: 'left', buttons: 1, clickCount});
    await mouse('mouseReleased', at, {button: 'left', buttons: 0, clickCount});
  };
  const touch = (type, ...touchPoints) => send('Input.dispatchTouchEvent', {type, touchPoints});

  await send('Emulation.setDeviceMetricsOverride', {width: 720, height: 580, deviceScaleFactor: 1, mobile: false});
  const galleryTrigger = select('#lightbox-gallery-grid button[aria-label="Open Modern building"]');
  await openBy(galleryTrigger);
  await waitForItem('Modern building', '2 / 4');
  await evaluate(`${next}.click()`);
  await waitForItem('Coastal shoreline with ocean waves', '3 / 4');
  await press('ArrowRight', 39);
  await waitForItem('Illustrated lakeside landscape at sunset', '4 / 4');
  assert.equal(await evaluate(`${next}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${previous}.click()`);
  await waitForItem('Coastal shoreline with ocean waves', '3 / 4');
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 2});
  const galleryCenter = await center(stage);
  await touch('touchStart', {...galleryCenter, id: 1});
  await touch('touchMove', {...galleryCenter, x: galleryCenter.x + 130, id: 1});
  await touch('touchEnd');
  await waitForItem('Modern building', '2 / 4');
  await touch('touchStart', {x: 2, y: 2, id: 1});
  await touch('touchEnd');
  await waitFor(`!${panel} && document.activeElement === ${galleryTrigger}`);

  await openBy(trigger);
  await waitFor(`${image}?.naturalWidth > 0`);
  const coastCenter = await center(stage);
  await touch('touchStart', {...coastCenter, id: 1});
  await touch('touchMove', {...coastCenter, y: coastCenter.y + 125, id: 1});
  await touch('touchEnd');
  await waitFor(closed);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  const hookTrigger = select('#lightbox-hook-grid img[alt="Headphones"]');
  assert.deepEqual(await evaluate(`[
    ${hookTrigger}.getAttribute('role'), ${hookTrigger}.tabIndex,
    ${hookTrigger}.getAttribute('aria-haspopup'), ${hookTrigger}.getAttribute('aria-expanded'),
  ]`), ['button', 0, 'dialog', 'false']);
  await evaluate(`${hookTrigger}.focus()`);
  await press(' ', 32);
  await waitForItem('Headphones', '3 / 6');
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-expanded')`), 'true');
  await press('Escape', 27);
  await waitFor(`!${panel} && document.activeElement === ${hookTrigger}`);
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-expanded')`), 'false');
  await press('Enter', 13);
  await waitForItem('Headphones', '3 / 6');
  await clickAt({x: 2, y: 2});
  await waitFor(`!${panel} && document.activeElement === ${hookTrigger}`);

  const videoTrigger = select('#lightbox-video-trigger');
  const video = `${panel}.querySelector('video')`;
  await openBy(videoTrigger);
  await waitFor(`${video}?.readyState >= HTMLMediaElement.HAVE_METADATA`);
  assert.deepEqual(await evaluate(`[
    ${video}.controls, ${video}.autoplay, ${video}.paused,
    ${video}.getAttribute('aria-label'), ${stage}.hasAttribute('aria-pressed'),
  ]`), [true, false, true, 'Flower blooming in time-lapse', false]);
  const play = await send('Runtime.evaluate', {expression: `${video}.play()`, userGesture: true, awaitPromise: true});
  assert.equal(play.exceptionDetails, undefined);
  await waitFor(`${video}.currentTime > 0`);
  assert.equal(await evaluate(`${video}.dispatchEvent(new WheelEvent('wheel', {
    bubbles: true, cancelable: true, ctrlKey: true, deltaY: -80,
  }))`), true, 'the viewer does not claim video zoom input');
  assert.equal(await evaluate(`getComputedStyle(${video}).transform`), 'none');
  assert.equal(await evaluate(`lightboxPose(${video}).isIdentity`), true, 'video has no individual translation or scale');
  await evaluate(`${close}.click()`);
  await waitFor(`!${panel} && document.activeElement === ${videoTrigger}`);

  const zoomTrigger = select('#lightbox-zoom-thumbnail button');
  await openBy(zoomTrigger);
  await waitFor(`${image}?.naturalWidth > 0 && ${stage}.getAttribute('aria-pressed') === 'false'`);
  const zoomed = `${stage}.getAttribute('aria-pressed') === 'true'`;
  const offsetX = `lightboxPose(${image}).m41`;
  const scale = `lightboxPose(${image}).a`;
  const transform = () => evaluate(`(() => {
    const m = lightboxPose(${image});
    return [m.a, m.b, m.c, m.d, m.e, m.f];
  })()`);
  const zoomCenter = await center(stage);
  const zoomPoint = {...zoomCenter, x: zoomCenter.x + 30};
  const doubleClickAt = async at => {
    await clickAt(at);
    await clickAt(at, 2);
    await evaluate(`lightboxSettled(${image})`);
  };
  await doubleClickAt(zoomPoint);
  await waitFor(zoomed);
  assert.equal(await evaluate(scale), 2);
  assert.ok(await evaluate(offsetX) < 0, 'off-center double click anchors at the pointer');
  const beforeDrag = await evaluate(offsetX);
  await mouse('mousePressed', zoomCenter, {button: 'left', buttons: 1, clickCount: 1});
  await mouse('mouseMoved', {...zoomCenter, x: zoomCenter.x + 80}, {buttons: 1});
  await mouse('mouseReleased', {...zoomCenter, x: zoomCenter.x + 80}, {button: 'left', clickCount: 1});
  assert.ok(await evaluate(offsetX) > beforeDrag, 'drag pans the image');
  assert.equal(await evaluate(scale), 2, 'mouse drag preserves zoom scale');
  assert.equal(await evaluate(`Boolean(${panel})`), true, 'pan keeps the viewer open');
  await doubleClickAt(zoomPoint);
  await waitFor(`!(${zoomed})`);
  assert.deepEqual(await transform(), [1, 0, 0, 1, 0, 0],
    'double-click after pan resets scale and both translations');
  // Close directly from a mouse-zoomed state, not only after keyboard/touch input.
  await doubleClickAt(zoomPoint);
  await waitFor(zoomed);
  await evaluate(`${close}.click()`);
  await waitFor(`!${panel} && document.activeElement === ${zoomTrigger}`);
  assert.equal(await evaluate("document.querySelector('#lightbox-examples dialog:modal')"), null,
    'Close exits the Zoom recipe viewer');
  await openBy(zoomTrigger);
  await waitFor(`${image}?.naturalWidth > 0 && ${stage}.getAttribute('aria-pressed') === 'false'`);
  assert.deepEqual(await transform(), [1, 0, 0, 1, 0, 0],
    'reopening starts fitted without stale zoom or pan');
  await evaluate(`${stage}.focus()`);
  await press('Enter', 13);
  await waitFor(zoomed);
  await press('ArrowRight', 39);
  assert.ok(await evaluate(offsetX) < 0, 'arrow pans instead of paging');
  const beforeWheel = await evaluate(offsetX);
  await mouse('mouseWheel', zoomCenter, {deltaX: -40, deltaY: 0});
  await waitFor(`${offsetX} > ${beforeWheel}`);
  await press('0', 48);
  await waitFor(`!(${zoomed})`);
  await press(' ', 32);
  await waitFor(zoomed);
  await press('-', 189);
  await waitFor(`!(${zoomed})`);
  await press('+', 187);
  await waitFor(zoomed);
  await press('0', 48);
  await mouse('mouseWheel', zoomCenter, {modifiers: 2, deltaX: 0, deltaY: -80});
  await waitFor(zoomed);
  assert.ok(await evaluate(scale) > 1 && await evaluate(scale) < 2, 'ctrl-wheel zooms continuously');
  await press('0', 48);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 2});
  const finger = (dx, id) => ({...zoomCenter, x: zoomCenter.x + dx, id});
  await touch('touchStart', finger(-30, 1), finger(30, 2));
  await touch('touchMove', finger(-90, 1), finger(90, 2));
  await touch('touchEnd');
  await waitFor(zoomed);
  await evaluate(`${close}.click()`);
  await waitFor(`!${panel} && document.activeElement === ${zoomTrigger}`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  // Phone and tablet are emulated input/viewport contracts, not physical-device evidence.
  for (const [width, height] of [[390, 844], [820, 1180]]) {
    await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: true});
    await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 2});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
    await openBy(galleryTrigger);
    await waitForItem('Modern building', '2 / 4');
    const at = await center(stage);
    const swipe = async dx => {
      await touch('touchStart', {...at, id: 1});
      await touch('touchMove', {...at, x: at.x + dx, id: 1});
      await touch('touchEnd');
    };
    await swipe(-100);
    await waitForItem('Coastal shoreline with ocean waves', '3 / 4');
    await swipe(100);
    await waitForItem('Modern building', '2 / 4');
    await touch('touchStart', {x: 2, y: 2, id: 1});
    await touch('touchEnd');
    await waitFor(`!${panel}`);

    await openBy(zoomTrigger);
    await waitFor(`${image}?.naturalWidth > 0 && !(${zoomed})`);
    const c = await center(stage);
    const p = {...c, x: c.x + 24, id: 1};
    const tap = async point => {
      await touch('touchStart', point);
      await touch('touchEnd');
      await evaluate(`lightboxSettled(${image})`);
    };
    await tap(p);
    await tap(p);
    await waitFor(zoomed);
    assert.equal(await evaluate(scale), 2, `${width}: double tap zooms`);
    assert.ok(await evaluate(offsetX) < -1, `${width}: double tap anchors off-center`);
    await tap(p);
    await tap(p);
    await waitFor(`!(${zoomed}) && ${scale} === 1`);
    await evaluate(`${stage}.focus()`);
    await press('0', 48);
    await waitFor(`!(${zoomed}) && ${scale} === 1 && ${offsetX} === 0`);
    // Each keyboard activation toggles exactly 2x about the stage center, both ways.
    for (const [key, code] of [['Enter', 13], [' ', 32], ['+', 187], ['-', 189]]) {
      await press(key, code);
      await waitFor(`${scale} === 2`);
      if (await evaluate(offsetX) !== 0) console.log('Centering diagnostic', await evaluate(`(() => { const s=getComputedStyle(${image}); const m=lightboxPose(${image}); return {translate:s.translate,scale:s.scale,transform:s.transform,width:s.width,height:s.height,origin:s.transformOrigin,matrix:[m.a,m.d,m.e,m.f]}; })()`));
      assert.equal(await evaluate(offsetX), 0, `${width}: ${key} centers zoom`);
      assert.equal(await evaluate(`lightboxPose(${image}).m42`), 0);
      await press(key, code);
      await waitFor(`!(${zoomed}) && ${scale} === 1`);
    }

    const finger = (dx, id) => ({...c, x: c.x + dx, id});
    // CDP contact IDs are not DOM pointer IDs. Record the second pointer so the
    // selective-release bridge below addresses the pointer tracked by the viewer.
    await evaluate(`(() => {
      const surface = ${stage};
      const ids = [];
      surface.addEventListener('pointerdown', function record(event) {
        ids.push(event.pointerId);
        if (ids.length === 2) {
          surface.dataset.closureSecondPointer = String(event.pointerId);
          surface.removeEventListener('pointerdown', record);
        }
      });
    })()`);
    await touch('touchStart', finger(-30, 1), finger(30, 2));
    await touch('touchMove', finger(-90, 1), finger(90, 2));
    await waitFor(`${scale} > 2`);
    const pinchScale = await evaluate(scale);
    // CDP touchMove updates contacts; omission does NOT lift the other finger.
    // touchEnd requires an empty list and lifts both. Explicitly exercise the
    // viewer's selective pointerup transition, then continue with native CDP moves.
    // This bridge is synthetic pointer coverage, not a native one-finger-lift test.
    await evaluate(`(() => {
      const surface = ${stage};
      const pointerId = Number(surface.dataset.closureSecondPointer);
      if (!pointerId) throw new Error('Missing second pinch pointer');
      surface.dispatchEvent(new PointerEvent('pointerup', {
        bubbles: true, pointerId, pointerType: 'touch', button: 0,
        clientX: ${c.x + 90}, clientY: ${c.y},
      }));
      delete surface.dataset.closureSecondPointer;
    })()`);
    assert.equal(await evaluate(scale), pinchScale, 'lifting one pointer preserves pinch scale');
    const panStart = await evaluate(offsetX);
    // Fixed event spacing makes release velocity independent of CDP round-trip latency.
    const time = Date.now() / 1000;
    await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [finger(-70, 1)], timestamp: time});
    await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [finger(-50, 1)], timestamp: time + 0.016});
    const beforeRelease = await evaluate(offsetX);
    assert.ok(beforeRelease > panStart + 1, `${width}: pinch survivor pans`);
    assert.equal(await evaluate(scale), pinchScale, 'continuation does not change zoom');
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: [], timestamp: time + 0.032});
    await waitFor(`${offsetX} > ${beforeRelease + 1}`);
    assert.equal(await evaluate(`Boolean(${panel})`), true, `${width}: zoomed pan does not dismiss`);
    // Reset cancels any remaining momentum before testing fitted-photo dismissal.
    await press('0', 48);
    await waitFor(`${scale} === 1 && ${offsetX} === 0`);
    await touch('touchStart', {...c, id: 1});
    await touch('touchMove', {...c, y: c.y + 30, id: 1});
    await touch('touchEnd');
    assert.equal(await evaluate(`Boolean(${panel})`), true, `${width}: short downward drag does not dismiss`);
    await touch('touchStart', {...c, id: 1});
    await touch('touchMove', {...c, y: c.y + 130, id: 1});
    await touch('touchEnd');
    await waitFor(`!${panel} && document.activeElement === ${zoomTrigger}`);
  }
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.clearDeviceMetricsOverride');
  await send('Emulation.setEmulatedMedia', {features: []});
  assert.deepEqual(exceptions, []);
  console.log('Lightbox: fullscreen, caption disclosure, gallery, hook triggers, video, zoom, phone/tablet gestures and momentum passed');
});
