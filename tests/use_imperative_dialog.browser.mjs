import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8241'});
  const section = `document.getElementById('imperative-dialog-source-examples')`;
  const trigger = `document.getElementById('imperative-dialog-open')`;
  const output = `document.getElementById('imperative-dialog-output')`;
  const modal = `${section}.querySelector('dialog:modal')`;
  const done = `document.getElementById('imperative-dialog-done')`;
  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      // Chromium's native Enter activation needs the character on CDP keydown.
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {})});
    }
  };
  const clickAt = async (x, y) => {
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  const open = async (element = trigger) => {
    await evaluate(`${element}.focus(); ${element}.click()`);
    await waitFor(modal);
  };
  const closed = (element = trigger) => waitFor(`!${modal} && document.activeElement === ${element}`);
  const motion = features => send('Emulation.setEmulatedMedia', {features});

  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${section}.dataset.open`), 'false');
  assert.equal(await evaluate(modal), null);
  await evaluate(`${section}.style.cssText = 'font: italic 900 32px/2 serif; text-align:right; white-space:nowrap; text-transform:uppercase; --font-family-body:monospace; --text-body-size:18px; --text-body-weight:400; --text-body-leading:1.5; --step-connector-gap:30px; --_astryx-text-overflow-wrap:anywhere'`);
  await evaluate(`${trigger}.focus()`);
  await key('Enter', 13);
  await waitFor(modal);
  assert.equal(await evaluate(`${section}.dataset.open`), 'true');
  assert.ok(await evaluate(`(() => {
    const title = ${modal}.querySelector('h2');
    return title === document.activeElement && title.id && title.id === ${modal}.getAttribute('aria-labelledby');
  })()`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Workspace details'));
  const titleId = await evaluate(`${modal}.querySelector('h2').id`);
  await evaluate(`${modal}.querySelector('h2').removeAttribute('id')`);
  await waitFor(`!${modal}.hasAttribute('aria-labelledby')`);
  await evaluate(`${modal}.querySelector('h2').id = ${JSON.stringify(titleId)}`);
  await waitFor(`${modal}.getAttribute('aria-labelledby') === ${JSON.stringify(titleId)}`);
  assert.deepEqual(await evaluate(`(() => {
    const s = getComputedStyle(${modal}.querySelector('p'));
    return [s.fontFamily, s.fontSize, s.fontWeight, s.lineHeight, s.fontStyle,
      s.textAlign, s.whiteSpace, s.textTransform, s.getPropertyValue('--step-connector-gap'),
      s.getPropertyValue('--_astryx-text-overflow-wrap')];
  })()`), ['monospace', '18px', '400', '27px', 'normal', 'start', 'normal', 'none', '', '']);
  await evaluate(`${output}.focus()`);
  assert.ok(await evaluate(`${modal}.contains(document.activeElement)`), 'background is inert');
  await key('Escape', 27);
  await closed();
  assert.equal(await evaluate(`${section}.dataset.open`), 'false');

  const reduced = [{name: 'prefers-reduced-motion', value: 'reduce'}];
  await motion(reduced);
  await open();
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'none');
  assert.ok(await evaluate(`Math.abs(${modal}.getBoundingClientRect().left - (innerWidth - ${modal}.offsetWidth) / 2) < 1`));
  await clickAt(4, 4);
  await closed();
  await open();
  await evaluate(`${modal}.querySelector('button[aria-label="Close"]').click()`);
  await closed();

  await send('Emulation.setDeviceMetricsOverride', {width: 320, height: 800, deviceScaleFactor: 1, mobile: false});
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${section}.dir = ${JSON.stringify(direction)}`);
    await open(output);
    assert.deepEqual(await evaluate(`[${section}.dataset.open,${section}.dataset.outputOpen]`),['false','true']);
    assert.equal(await evaluate(`${modal}.querySelector('h2').textContent.trim()`),'Command output');
    assert.equal(await evaluate(`${modal}.getAttribute('aria-labelledby')`),await evaluate(`${modal}.querySelector('h2').id`));
    assert.ok(await evaluate(`${modal}.textContent.includes('Formatting is up to date.')`));
    assert.ok(await evaluate(`${modal}.textContent.toLowerCase().includes('bash')`));
    const box = await evaluate(`(() => {
      const rect = ${modal}.getBoundingClientRect();
      const gutter = parseFloat(getComputedStyle(${modal}).insetInlineStart);
      return {edge: ${JSON.stringify(direction)} === 'ltr' ? rect.left : innerWidth - rect.right,
        gutter, width: rect.width, height: innerHeight, top: rect.top};
    })()`);
    assert.ok(box.gutter > 0 && Math.abs(box.edge - box.gutter) < 1);
    assert.ok(box.width <= 320 - 2 * box.gutter + 1);
    assert.ok(Math.abs(box.top - box.height * 0.1) < 1);
    await key('Escape', 27);
    await closed(output);
    assert.deepEqual(await evaluate(`[${section}.dataset.open,${section}.dataset.outputOpen]`),['false','false']);
  }

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse)').matches`);
  await send('Animation.enable');
  // Slow the animation clock so the test can interact during a 200ms CSS
  // fade deterministically. Finishing it below exercises normal release.
  await send('Animation.setPlaybackRate', {playbackRate: 0.01});
  await evaluate(`window.dialogPointer = (target, type, pointerType, pointerId, buttons = 0) =>
    target.dispatchEvent(new PointerEvent(type, {bubbles: true, cancelable: true, pointerType, pointerId, buttons}));
    window.recipeEvents = [];
    for (const type of ['pointerdown','pointerup','click']) ${section}.addEventListener(type, event => {
      if (event.target.closest('button')?.id === 'imperative-dialog-done') {
        recipeEvents.push([type,event.isTrusted,event.detail]);
      }
    }, true);`);
  const point = element => evaluate(`(() => {
    const r = ${element}.getBoundingClientRect();
    return {x:r.x+r.width/2,y:r.y+r.height/2};
  })()`);
  const touch = (type, at) => send('Input.dispatchTouchEvent', {
    type, touchPoints: at ? [{...at,id:1}] : [],
  });
  const mouse = (type, at, buttons = 0) => send('Input.dispatchMouseEvent', {
    type,...at,button:type === 'mouseMoved' ? 'none' : 'left',buttons,clickCount:1,
  });
  const hit = at => evaluate(`document.elementFromPoint(${at.x},${at.y})?.closest('button')?.id ?? null`);
  const openByTouch = async () => {
    await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
    const at = await point(trigger);
    assert.equal(await hit(at),'imperative-dialog-open');
    await touch('touchStart',at); await touch('touchEnd');
    await waitFor(`${modal}?.querySelector(':scope > [popover="manual"][aria-hidden="true"]')`);
  };
  await openByTouch();
  assert.deepEqual(await evaluate(`(() => {
    const s = getComputedStyle(${modal});
    return [s.animationName, s.animationDuration, s.transform];
  })()`), ['astryx-dialog-fade', '0.2s', 'none']);
  const stationary = await point(done);
  assert.equal(await evaluate(`document.elementFromPoint(${stationary.x},${stationary.y}) === ${modal}.querySelector(':scope > [popover="manual"][aria-hidden="true"]')`),true,
    'stationary mouse starts behind the actual touch entrance shield');
  await mouse('mousePressed',stationary,1); await mouse('mouseReleased',stationary);
  assert.deepEqual(await evaluate('recipeEvents'),[], 'held native mouse down/up and compatibility click never reach Done');
  assert.ok(await evaluate(modal),'held mouse release does not activate Done');
  await mouse('mouseMoved',{...stationary,x:stationary.x+1});
  await mouse('mouseMoved',stationary);
  assert.equal(await hit(stationary),'imperative-dialog-done','moving mouse regains input');
  await mouse('mousePressed',stationary,1);
  assert.deepEqual(await evaluate('recipeEvents'),[['pointerdown',true,0]],'moving native mouse down reaches Done');
  // Cancel this mouse activation by releasing over the body. Then prove the
  // saved keyboard-close contract while the finite entrance is still running.
  const bodyPoint = await point(`${modal}.querySelector('p')`);
  await mouse('mouseMoved',bodyPoint,1); await mouse('mouseReleased',bodyPoint);
  assert.ok(await evaluate(modal));
  await evaluate(`${done}.focus()`);
  assert.equal(await evaluate(`${modal}.getAnimations().some(animation => animation.playState === 'running')`),true,
    'keyboard close is tested during the finite entrance, not after it');
  await key('Enter', 13);
  await closed();

  await open();
  const immediate = await point(done);
  assert.equal(await hit(immediate),'imperative-dialog-done','last mouse input works immediately even after a key');
  await evaluate('recipeEvents = []');
  await mouse('mousePressed',immediate,1); await mouse('mouseReleased',immediate);
  await closed();
  assert.deepEqual(await evaluate('recipeEvents'),[['pointerdown',true,0],['pointerup',true,0],['click',true,1]]);

  await openByTouch();
  const [x, y] = await evaluate(`(() => {
    const {x, y, width, height} = ${done}.getBoundingClientRect();
    return [x + width / 2, y + height / 2];
  })()`);
  await evaluate(`window.dragMoves = 0; ${modal}.addEventListener('touchmove', () => dragMoves++);`);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x, y}]});
  await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [{x: x - 20, y}]});
  assert.equal(await evaluate('dragMoves'), 0, 'a physical drag does not reach dialog content');
  assert.equal(await evaluate(`dialogPointer(${done}, 'pointerdown', 'touch', 6, 1)`), false);
  await evaluate(`${modal}.getAnimations().forEach(animation => animation.finish())`);
  await waitFor(`${modal}.getAnimations().every(animation => animation.playState !== 'running')`);
  assert.equal(await evaluate(`dialogPointer(${done}, 'pointerup', 'touch', 6)`), false, 'a held press remains held through release');
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  assert.ok(await evaluate(modal), 'held touch did not activate Done');
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x, y}]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await closed();

  await open();
  await evaluate(`${done}.click()`);
  await closed();
  await send('Animation.setPlaybackRate', {playbackRate: 1});
  assert.deepEqual(exceptions, []);
  console.log('useImperativeDialog: examples, title and focus, boundary, geometry, and entrance input');
});
