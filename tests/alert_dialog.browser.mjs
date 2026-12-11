import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const viewport = (width, height) => send('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 1, mobile: false,
  });
  const media = value => send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value}],
  });
  const pointer = (type, point, pointerType = 'mouse') => send('Input.dispatchMouseEvent', {
    ...point, type, pointerType,
    ...(type === 'mouseMoved' ? {buttons: 1} : {button: 'left', clickCount: 1}),
  });
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      // CDP needs Enter's text to dispatch the native button activation, not
      // just key listeners (the same input used by the Button browser suite).
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
      });
    }
  };
  const touch = (type, point) => send('Input.dispatchTouchEvent', {
    type, touchPoints: point ? [{...point, id: 1}] : [],
  });
  const point = expression => evaluate(`(() => {
    const {x, y, width, height} = ${expression}.getBoundingClientRect();
    return {x: Math.round(x + width / 2), y: Math.round(y + height / 2)};
  })()`);
  const trigger = "document.getElementById('alert-preview-trigger')";
  const modal = "document.querySelector('#alert-dialog-examples dialog:modal')";
  const actions = `${modal}.querySelector('.astryx-alert-dialog__actions')`;
  const confirm = `${actions}.querySelector('.astryx-alert-dialog__confirm')`;
  const cancel = `${actions}.querySelector('[data-autofocus]')`;
  const body = `${modal}.querySelector('.astryx-alert-dialog__body')`;
  const requests = "document.getElementById('alert-preview-action').textContent";
  const open = async () => {
    await evaluate(`${trigger}.focus(); ${trigger}.click()`);
    await waitFor(`${modal} && document.activeElement === ${cancel}`);
  };
  const closed = () => waitFor(`!${modal} && document.activeElement === ${trigger}`);
  const count = n => waitFor(`${requests} === 'Requests: ${n}'`);
  const click = async (position, type) => {
    await pointer('mousePressed', position, type);
    await pointer('mouseReleased', position, type);
  };

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await media('no-preference');
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8242'});
  await waitFor(trigger);
  await open();
  assert.equal(await evaluate(`${modal}.offsetWidth`), 400);
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'astryx-alert-dialog-theme-enter');
  const {nodes} = await send('Accessibility.getFullAXTree');
  const alert = nodes.find(node => !node.ignored && node.role?.value === 'alertdialog' && node.name?.value === 'Delete item?');
  assert.match(alert?.description?.value ?? '', /cannot be undone/);
  await click({x: 4, y: 4});
  assert.ok(await evaluate(`${modal} !== null`));
  await evaluate(`${confirm}.click()`);
  await count(1);
  assert.ok(await evaluate(`${modal} !== null`));

  await viewport(641, 800);
  assert.ok(await evaluate(`${cancel}.offsetTop === ${confirm}.offsetTop`));
  assert.equal(await evaluate(`getComputedStyle(${actions}).flexWrap`), 'wrap');
  const loading = "document.querySelector('#alert-loading-example [role=group]')";
  const revoke = `${loading}.querySelector('.astryx-alert-dialog__confirm')`;
  const inlineActions = `${revoke}.parentElement`;
  await evaluate(`${loading}.parentElement.style.width = '110px'`);
  assert.equal(await evaluate(`${loading}.offsetWidth`), 110);
  assert.ok(await evaluate(`${inlineActions}.firstElementChild.offsetTop < ${revoke}.offsetTop`));
  await evaluate(`${loading}.parentElement.style.removeProperty('width')`);

  await viewport(640, 800);
  await waitFor(`${actions}.firstElementChild === ${confirm}`);
  assert.ok(await evaluate(`${confirm}.offsetTop < ${cancel}.offsetTop
    && ${confirm}.offsetWidth === ${actions}.clientWidth && ${cancel}.offsetWidth === ${actions}.clientWidth`));
  assert.equal(await evaluate('document.activeElement.textContent.trim()'), 'Cancel');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  assert.equal(await evaluate(`document.activeElement === ${confirm}`), true);

  await viewport(280, 360);
  await evaluate(`${modal}.style.setProperty('--astryx-dialog-padding-block-end', '48px');
    ${body}.querySelector('p').append(' Long consequence.'.repeat(100))`);
  assert.ok(await evaluate(`${modal}.offsetWidth < innerWidth && ${modal}.offsetWidth < 400`));
  assert.ok(await evaluate(`${body}.scrollHeight > ${body}.clientHeight
    && ${modal}.scrollHeight <= ${modal}.clientHeight + 1`));
  assert.ok(await evaluate(`${body}.scrollTop = 100; ${body}.scrollTop > 0`));
  await evaluate(`${modal}.style.removeProperty('--astryx-dialog-padding-block-end');
    ${body}.querySelector('p').lastChild.remove()`);
  await press('Escape', 27);
  await closed();

  // A paused WAAPI animation makes the input-window assertions independent of
  // CDP round-trip time. Use long test-only durations for the exit backstop.
  await viewport(420, 800);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor("matchMedia('(pointer: coarse)').matches");
  await evaluate(`(() => {
    const nativeAnimate = Element.prototype.animate;
    window.alertPanel = null;
    Element.prototype.animate = function (frames, options) {
      const animation = nativeAnimate.call(this, frames, options);
      if (this.matches('dialog.astryx-alert-dialog') && !options.pseudoElement) {
        animation.pause();
        animation.currentTime = 0;
        window.alertPanel = animation;
      }
      return animation;
    };
    const preview = document.querySelector('#alert-dialog-examples dialog');
    preview.style.setProperty('--duration-medium-max', '10s');
    preview.style.setProperty('--duration-exit', '10s');
  })()`);
  await open();
  await waitFor('window.alertPanel?.playState === "paused"');
  assert.equal(await evaluate(`${modal}.offsetWidth`), 320);
  const requestedWidth = await evaluate(`(() => {
    const style = ${modal}.style;
    const original = style.getPropertyValue('--_dialog-width');
    style.setProperty('--_dialog-width', '365px');
    const width = ${modal}.offsetWidth;
    style.setProperty('--_dialog-width', original);
    return width;
  })()`);
  assert.equal(requestedWidth, 365);
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'none');
  const entrance = await evaluate('window.alertPanel.effect.getKeyframes().map(({opacity, scale}) => [opacity, scale])');
  assert.equal(entrance[0][0], '0');
  assert.ok(Number(entrance[0][1]) > 1);
  assert.deepEqual(entrance[1], ['1', '1']);
  await evaluate('window.alertPanel.currentTime = 5000');
  await evaluate(`${confirm}.focus()`);
  await press('Enter', 13);
  await count(2);
  await evaluate(`${confirm}.click()`); // Pointerless activation, as from AT.
  await count(3);
  await click(await point(confirm));
  await count(4);

  // A touch that starts during entrance must stay blocked after settlement.
  await touch('touchStart', await point(confirm));
  await evaluate('window.alertPanel.finish()');
  await waitFor('window.alertPanel.playState === "idle"');
  await touch('touchEnd');
  assert.equal(await evaluate(requests), 'Requests: 4');
  const from = await point(cancel);
  const to = await point(confirm);
  await touch('touchStart', from);
  assert.ok(await evaluate(`${cancel}.hasAttribute('data-astryx-action-highlight')`));
  await touch('touchMove', to);
  assert.ok(await evaluate(`${confirm}.hasAttribute('data-astryx-action-highlight')
    && !${cancel}.hasAttribute('data-astryx-action-highlight')`));
  await touch('touchEnd');
  await count(5);
  await touch('touchStart', to);
  await touch('touchMove', {x: to.x, y: to.y - 55});
  await touch('touchEnd');
  assert.ok(await evaluate(`${modal} !== null`));
  assert.equal(await evaluate(requests), 'Requests: 5');
  await pointer('mousePressed', from, 'pen');
  await pointer('mouseMoved', to, 'pen');
  await pointer('mouseReleased', to, 'pen');
  await count(6);
  await pointer('mousePressed', to, 'pen');
  assert.ok(await evaluate(`${confirm}.hasAttribute('data-astryx-action-highlight')`));
  await pointer('mouseMoved', from, 'pen');
  assert.ok(await evaluate(`${cancel}.hasAttribute('data-astryx-action-highlight')
    && !${confirm}.hasAttribute('data-astryx-action-highlight')`));
  await pointer('mouseMoved', {x: to.x, y: to.y - 55}, 'pen');
  assert.ok(await evaluate(`!${cancel}.hasAttribute('data-astryx-action-highlight')
    && !${confirm}.hasAttribute('data-astryx-action-highlight')`));
  await pointer('mouseReleased', {x: to.x, y: to.y - 55}, 'pen');
  assert.equal(await evaluate(requests), 'Requests: 6');
  assert.ok(await evaluate(`${modal} !== null`));

  await evaluate(`window.alertCancelRequests = 0;
    ${modal}.addEventListener('cancel', () => window.alertCancelRequests++)`);
  await press('Escape', 27);
  await waitFor(`${modal}?.querySelector('.astryx-alert-dialog__content').inert`);
  assert.equal(await evaluate('window.alertCancelRequests'), 1);
  assert.deepEqual(await evaluate('window.alertPanel.effect.getKeyframes().map(frame => frame.opacity)'), ['1', '0']);
  await touch('touchStart', to);
  await touch('touchEnd');
  await click(to);
  await evaluate(`${confirm}.click()`);
  await press('Enter', 13);
  await press('Escape', 27);
  // Exit must stop Escape before a second native close-watcher request, which
  // Chromium may make uncancelable even though the first cancel was prevented.
  assert.equal(await evaluate('window.alertCancelRequests'), 1);
  assert.ok(await evaluate(`${modal} !== null`));
  assert.equal(await evaluate(requests), 'Requests: 6');
  await evaluate('window.alertPanel.finish()');
  await closed();

  // Settle the short reduced-motion transitions normally, but record their
  // keyframes at construction rather than racing the 200 ms window.
  await media('reduce');
  await evaluate(`(() => {
    const pausedAnimate = Element.prototype.animate;
    window.reducedAlert = [];
    Element.prototype.animate = function (frames, options) {
      const animation = pausedAnimate.call(this, frames, options);
      if (this.matches('dialog.astryx-alert-dialog') && !options.pseudoElement) {
        window.reducedAlert.push([frames, options.duration]);
        animation.play();
      }
      return animation;
    };
  })()`);
  await open();
  await press('Escape', 27);
  await closed();
  const reduced = await evaluate('window.reducedAlert');
  assert.equal(reduced.length, 2);
  for (const [frames, duration] of reduced) {
    assert.ok(duration <= 200);
    assert.ok(frames.every(frame => Object.keys(frame).join(',') === 'opacity'));
  }

  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await viewport(1200, 900);
  await evaluate(`${revoke}.click()`);
  await waitFor(`${revoke}.getAttribute('aria-busy') === 'true'`);
  await waitFor(`!${revoke}.hasAttribute('aria-busy')`);
  const deleteTrigger = "document.querySelector('#alert-delete-example [role=group] .astryx-alert-dialog__confirm')";
  await evaluate(`${deleteTrigger}.focus(); ${deleteTrigger}.click()`);
  await waitFor(`${modal} && document.activeElement === ${cancel}`);
  await evaluate(`${confirm}.click()`);
  await waitFor(`!${modal} && document.activeElement === ${deleteTrigger}`);
  assert.deepEqual(exceptions, []);
  console.log('AlertDialog: responsive sizing/actions, accessibility, touch/pen tracking, motion, and named examples passed');
});
