import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral checks only. This suite is not a pinned raster comparison or an AT pass.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const root = "document.getElementById('use-imperative-alert-dialog-example')";
  const trigger = "document.getElementById('imperative-alert-delete')";
  const modal = `${root}.querySelector('dialog:modal')`;
  const actions = `${modal}.querySelector('.astryx-alert-dialog__actions')`;
  const confirm = `${actions}.querySelector('.astryx-alert-dialog__confirm')`;
  const cancel = `${actions}.querySelector('[data-autofocus]')`;
  const body = `${modal}.querySelector('.astryx-alert-dialog__body')`;
  const status = "document.getElementById('imperative-alert-status').textContent";
  const viewport = width => send('Emulation.setDeviceMetricsOverride', {
    width, height: 800, deviceScaleFactor: 1, mobile: false,
  });
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    }
  };
  const open = async () => {
    await evaluate(`${trigger}.focus(); ${trigger}.click()`);
    await waitFor(`${modal} && document.activeElement === ${cancel}`);
  };
  const closed = () => waitFor(`!${modal} && document.activeElement === ${trigger}`);

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  await viewport(900);
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8242'});
  await waitFor(trigger);
  await evaluate(`(() => {
    const nativeAnimate = Element.prototype.animate;
    window.mouseImperativeMotions = [];
    Element.prototype.animate = function (frames, options) {
      if (this.matches('dialog.astryx-alert-dialog')) window.mouseImperativeMotions.push(frames);
      return nativeAnimate.call(this, frames, options);
    };
  })()`);
  assert.equal(await evaluate(status), 'Ready');
  assert.equal(await evaluate(`${root}.querySelector('dialog') === null`), true);
  await open();
  assert.equal(await evaluate(`${modal}.getAttribute('aria-label')`), 'Delete item?');
  assert.equal(await evaluate(`${body}.querySelector('p').textContent`), 'This action cannot be undone.');
  assert.equal(await evaluate(`${confirm}.textContent.trim()`), 'Delete');
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'astryx-alert-dialog-theme-enter');

  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, x: 2, y: 2, button: 'left', clickCount: 1});
  }
  assert.equal(await evaluate(`${modal} !== null`), true, 'backdrop must not dismiss hook-owned dialog');
  assert.equal(await evaluate(status), 'Ready');
  await viewport(641);
  assert.equal(await evaluate(`${cancel}.offsetTop === ${confirm}.offsetTop`), true);
  assert.equal(await evaluate(`getComputedStyle(${actions}).flexWrap`), 'wrap');
  await viewport(640);
  await waitFor(`${actions}.firstElementChild === ${confirm}`);
  assert.equal(await evaluate(`${confirm}.offsetTop < ${cancel}.offsetTop
    && ${confirm}.offsetWidth === ${actions}.clientWidth
    && ${cancel}.offsetWidth === ${actions}.clientWidth`), true);
  await evaluate(`${body}.querySelector('p').append(' Long consequence.'.repeat(500))`);
  assert.equal(await evaluate(`${body}.scrollHeight > ${body}.clientHeight
    && ${modal}.scrollHeight <= ${modal}.clientHeight + 1`), true);
  assert.equal(await evaluate(`${body}.scrollTop = 100; ${body}.scrollTop > 0`), true);
  await escape();
  await closed();
  assert.equal(await evaluate(status), 'Ready', 'Escape cancels without deletion');
  assert.deepEqual(await evaluate('window.mouseImperativeMotions'), [], 'mouse closes without a held touch exit');
  await open();
  await evaluate(`${cancel}.click()`);
  await closed();
  assert.equal(await evaluate(status), 'Ready');

  // Hold only the caller's deletion stand-in, not UI timers. Explicitly release
  // its promise to prove await-before-hide without a timing-dependent sleep.
  await evaluate(`(() => {
    const nativeTimeout = window.setTimeout;
    window.setTimeout = function (callback, delay, ...args) {
      if (delay === 500 && String(callback).includes('resolve(true)')) {
        window.finishImperativeDeletion = () => callback(...args);
        return nativeTimeout(() => {}, 60000);
      }
      return nativeTimeout(callback, delay, ...args);
    };
  })()`);
  await open();
  await evaluate(`${confirm}.click()`); // Pointerless click path, not a spoken-output claim.
  await waitFor(`${status} === 'Deleting' && typeof window.finishImperativeDeletion === 'function'`);
  assert.equal(await evaluate(`${modal} !== null`), true, 'onAction must not auto-close before deletion resolves');
  await evaluate('window.finishImperativeDeletion()');
  await closed();
  assert.equal(await evaluate(status), 'Deleted', 'caller marks deletion complete before hide');
  assert.deepEqual(exceptions, []);
  console.log('useImperativeAlertDialog: hook-owned dismissal, responsive actions/scroll, and awaited Delete example passed');
});
