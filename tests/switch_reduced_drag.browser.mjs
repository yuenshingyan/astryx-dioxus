import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8297';
const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) < .1, `${message}: ${actual} vs ${expected}`);

for (const id of ['notification-switch', 'dark-mode-switch']) {
  for (const isOn of [false, true]) {
    for (const ending of ['touchEnd', 'touchCancel']) {
      await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
        await send('Network.enable');
        await send('Network.setBlockedURLs', {urls:['https://*']});
        await send('Emulation.setTouchEmulationEnabled', {enabled:true,maxTouchPoints:1});
        await send('Emulation.setEmulatedMedia', {features:[{name:'prefers-reduced-motion',value:'reduce'}]});
        await send('Page.navigate', {url});
        await send('Page.bringToFront');
        await waitFor(`document.getElementById(${JSON.stringify(id)})?.role === 'switch'`);
        await evaluate(`(() => {
          window.dragInput = document.getElementById(${JSON.stringify(id)});
          window.dragControl = dragInput.parentElement;
          window.dragRow = dragControl.parentElement;
          window.dragThumb = dragInput.nextElementSibling.firstElementChild;
          if (dragInput.checked !== ${isOn}) dragInput.click();
          dragControl.scrollIntoView({block:'center'});
        })()`);
        await waitFor(`dragInput.checked === ${isOn} && dragInput.dataset.checked === '${isOn}'`);
        // Measure the committed rest, not the preceding value-change fade.
        await waitFor("!dragThumb.getAnimations().some(animation => animation.pending || ['running', 'paused'].includes(animation.playState))");
        const before = await evaluate(`(() => {
          const box = dragThumb.getBoundingClientRect();
          return {x:box.x,y:box.y,width:box.width,height:box.height,
            point:{x:box.x+box.width/2,y:box.y+box.height/2},
            direction:getComputedStyle(dragControl).direction};
        })()`);
        const dx = (before.direction === 'rtl' ? -1 : 1) * (isOn ? -8 : 8);
        const touch = (type, point) => send('Input.dispatchTouchEvent', {type,touchPoints:point?[{...point,id:1}]:[]});
        const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
        const state = () => evaluate(`(() => {
          const box = dragThumb.getBoundingClientRect();
          return {x:box.x,y:box.y,width:box.width,height:box.height,checked:dragInput.checked,
            preview:dragInput.getAttribute('data-switch-preview'),pressed:dragRow.getAttribute('data-astryx-press'),
            animations:dragThumb.getAnimations().flatMap(animation=>animation.effect.getKeyframes().flatMap(frame=>Object.keys(frame)))};
        })()`);
        await touch('touchStart', before.point);
        await touch('touchMove', {x:before.point.x+dx,y:before.point.y});
        await waitFor("dragInput.hasAttribute('data-switch-preview')");
        const held = await state();
        near(held.x - before.x, dx, `${id}/${isOn}/${ending}: reduced-motion thumb follows the finger`);
        near(held.y, before.y, 'reduced motion does not lift the thumb');
        near(held.width, before.width, 'drag does not reshape the thumb');
        near(held.height, before.height, 'drag retains circular geometry');
        assert.equal(held.checked, isOn, 'tracking does not write the controlled value');
        assert.equal(held.pressed, 'on');
        assert.ok(!held.animations.some(key=>/^(translate|transform|scale)$/.test(key)), 'direct manipulation has no autonomous travel animation');
        await frames();
        near((await state()).x, held.x, 'holding the finger does not advance the thumb');
        await touch('touchMove', {x:before.point.x+dx/2,y:before.point.y});
        await frames();
        near((await state()).x - before.x, dx/2, 'the claimed drag follows a return below the claim distance');
        await touch(ending);
        await frames();
        assert.equal(await evaluate("dragControl.style.getPropertyValue('--_switch-drag-x')"), '', 'release/cancel removes owned tracking position');
        const after = await state();
        assert.equal(after.preview, null);
        assert.equal(after.pressed, null);
        assert.equal(after.checked, isOn, 'a non-flipping drag does not toggle at release or cancellation');
        near(after.x, before.x, 'release/cancel returns to the committed rest');
        assert.deepEqual(exceptions, []);
      });
    }
  }
}
console.log('Rust Switch: reduced-motion direct touch tracking, no lift/travel animation, LTR/RTL on/off, release and cancellation');
