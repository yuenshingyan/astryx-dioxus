// Runs the production eval body in the browser against a scrollable document.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const sources = ['root_scroll_styles', 'scrollbar_gutter', 'scroll_lock_touch_guard', 'use_scroll_lock'];
const source = (await Promise.all(sources.map(name =>
  readFile(new URL(`../src/hooks/${name}.js`, import.meta.url), 'utf8')))).join('\n');

await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const setTouchMode = async isEnabled => {
    // Synthetic pans must follow the queued media-change listeners, not only
    // the immediately updated matches property.
    await evaluate(`(() => {
      window.scrollLockPointerReady = new Promise(resolve => {
        const pointer = matchMedia('(pointer: coarse)');
        if (pointer.matches === ${isEnabled}) return resolve();
        pointer.addEventListener('change', () => requestAnimationFrame(resolve), {once:true});
      });
    })()`);
    await send('Emulation.setTouchEmulationEnabled', isEnabled
      ? {enabled:true, maxTouchPoints:2} : {enabled:false});
    await evaluate('window.scrollLockPointerReady');
    await waitFor(`matchMedia('(pointer: coarse)').matches === ${isEnabled}`);
  };
  await evaluate(`(() => {
    const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
    window.acquire = () => {
      let release;
      const command = new Promise(resolve => { release = resolve; });
      const done = new AsyncFunction('dioxus', ${JSON.stringify(source)})({recv: () => command});
      return async () => { release(); await done; };
    };
    document.head.innerHTML = '<meta name="viewport" content="width=device-width, initial-scale=1"><style>' +
      'body { margin: 0 } main { height: 6000px } header { position: fixed; inset: 0 0 auto; height: 10px }' +
      '.scroll { width: 200px; height: 100px; overflow: auto } .scroll > div { height: 500px }' +
      '.fixed { position: fixed }' +
      '</style>';
    document.body.innerHTML = '<header></header><main>Page content</main>';
    window.root = document.documentElement;
    window.boxes = () => ['main', 'header'].map(selector => {
      const {left, right} = document.querySelector(selector).getBoundingClientRect();
      return [left, right];
    });
  })()`);

  const wheel = () => send('Input.dispatchMouseEvent', {
    type: 'mouseWheel', x: 100, y: 110, deltaY: 300, deltaX: 0,
  });
  const pageDown = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'PageDown', code: 'PageDown', windowsVirtualKeyCode: 34});
    }
  };
  const trackClick = async x => {
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y: 1450, button: 'left', clickCount: 1});
    }
  };

  const gutterWidth = await evaluate('innerWidth - root.clientWidth');
  if (process.env.REQUIRE_CLASSIC_SCROLLBAR === '1') {
    assert.ok(gutterWidth > 0, 'the browser must use native classic scrollbars for this run');
  }
  const desktopInputs = [wheel, pageDown];
  if (gutterWidth > 0) {
    const trackX = await evaluate('innerWidth') - gutterWidth / 2;
    desktopInputs.push(() => trackClick(trackX));
  }
  for (const input of desktopInputs) {
    await evaluate('scrollTo(0, 400)');
    await input();
    await waitFor('scrollY > 400');
    await pause(350); // Let asynchronous keyboard/wheel scrolling finish before resetting.
  }

  for (const owner of ['root', 'body']) {
    const setup = owner === 'root' ? `root.style.cssText = 'overflow-x: hidden !important; overflow-y: scroll'` :
      `root.style.cssText = ''; document.body.style.overflow = 'auto'`;
    await evaluate(`(() => {
      ${setup};
      root.style.overscrollBehaviorY = 'contain';
      document.body.style.overscrollBehaviorY = 'auto';
      scrollTo(0, 400);
    })()`);
    const before = await evaluate('boxes()');
    await evaluate('window.releaseFirst = acquire(); window.releaseSecond = acquire();');
    const overflow = await evaluate('[getComputedStyle(root).overflowY, getComputedStyle(document.body).overflowY]');
    assert.deepEqual(overflow, owner === 'root' ? ['hidden', 'visible'] : ['visible', 'hidden']);
    assert.deepEqual(await evaluate('[root.style.overscrollBehaviorY, document.body.style.overscrollBehaviorY, root.style.scrollbarGutter]'),
      ['none', 'none', gutterWidth > 0 ? 'stable' : '']);
    assert.equal(await evaluate('scrollY'), 400, `${owner}: locking preserves scroll offset`);
    assert.deepEqual(await evaluate('boxes()'), before, `${owner}: content and fixed chrome preserve their widths`);

    await evaluate('releaseFirst()');
    for (const input of desktopInputs) {
      await input();
      await pause(350);
      assert.equal(await evaluate('scrollY'), 400, `${owner}: the remaining owner blocks page input`);
    }
    await evaluate('releaseSecond()');
    assert.equal(await evaluate('scrollY'), 400, `${owner}: unlocking preserves scroll offset`);
    assert.deepEqual(await evaluate('boxes()'), before);
    assert.deepEqual(await evaluate(`[
      root.style.overflowX, root.style.getPropertyPriority('overflow-x'), root.style.overflowY,
      document.body.style.overflow, root.style.overscrollBehaviorY, document.body.style.overscrollBehaviorY,
      root.style.scrollbarGutter,
    ]`), owner === 'root' ? ['hidden', 'important', 'scroll', '', 'contain', 'auto', ''] :
      ['', '', '', 'auto', 'contain', 'auto', '']);
  }
  await wheel();
  await waitFor('scrollY > 400');
  await pause(350);

  if (gutterWidth === 0) {
    console.log('Native overlay scrollbars: classic gutter geometry requires a classic-scrollbar run');
    // A legacy pseudo-scrollbar gives us a clickable track on macOS, but
    // Chromium's overlay theme does not reserve its width via scrollbar-gutter.
    await evaluate(`(() => {
      root.removeAttribute('style');
      document.body.removeAttribute('style');
      const style = document.createElement('style');
      style.id = 'classic-track';
      style.textContent = '::-webkit-scrollbar { width: 20px; background: #ddd }' +
        '::-webkit-scrollbar-thumb { background: #666 }';
      document.head.append(style);
      scrollTo(0, 400);
    })()`);
    const customWidth = await evaluate('innerWidth - root.clientWidth');
    assert.ok(customWidth > 0, 'the track fixture has a clickable scrollbar');
    const trackX = await evaluate('innerWidth') - customWidth / 2;
    await trackClick(trackX);
    await waitFor('scrollY > 400');
    await pause(350);
    await evaluate('scrollTo(0, 400); window.releaseTrack = acquire();');
    await trackClick(trackX);
    await pause(350);
    assert.equal(await evaluate('scrollY'), 400, 'locking disables scrollbar track input');
    await evaluate("releaseTrack().then(() => document.querySelector('#classic-track').remove())");
  }

  await send('Emulation.setDeviceMetricsOverride', {width: 390, height: 844, deviceScaleFactor: 1, mobile: true});
  await setTouchMode(true);
  await evaluate(`(() => {
    root.removeAttribute('style');
    document.body.removeAttribute('style');
    document.body.insertAdjacentHTML('beforeend', \`
      <div id="scrim"></div>
      <div class="scroll" id="outer"><div>
        <dialog id="menu"><div class="scroll" id="list"><div>Long content</div></div>
        <div id="strip" style="overflow:auto; width:100px; height:40px"><div style="width:500px; height:20px"></div></div>
        <div id="fits" style="overflow:auto; overscroll-behavior:contain; height:40px">Short</div>
        <input id="slider" type="range"><div id="shadow"></div></dialog>
        <div id="fixed" class="fixed"></div>
      </div></div>\`);
    document.querySelector('#outer').scrollTop = 100;
    document.querySelector('#menu').showModal();
    document.querySelector('#shadow').attachShadow({mode: 'open'}).innerHTML =
      '<div style="overflow:auto; width:100px; height:40px"><div style="height:200px">Inside shadow</div></div>';
    window.releaseTouch = acquire();
    window.touch = (selector, type, points) => {
      const target = typeof selector === 'string' ? document.querySelector(selector) : selector;
      const touches = points.map(([clientX, clientY], identifier) => new Touch({identifier, target, clientX, clientY}));
      const event = new TouchEvent(type, {bubbles: true, composed: true, cancelable: true, touches});
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
    window.pan = (target, first = [[100, 200]], last = [[100, 150]]) => {
      touch(target, 'touchstart', first);
      const prevented = touch(target, 'touchmove', last);
      touch(target, 'touchend', []);
      return prevented;
    };
  })()`);

  assert.equal(await evaluate(`pan('#scrim')`), true, 'cancel a coarse page pan');
  assert.equal(await evaluate(`pan('#menu')`), true, 'a modal cannot chain into its scrolling DOM ancestor');
  assert.equal(await evaluate(`pan('#fixed')`), true, 'a fixed overlay does not chain into its DOM ancestor');
  assert.equal(await evaluate(`pan('#list')`), false, 'allow a modal scroller that can consume the pan');
  assert.equal(await evaluate(`pan('#list', [[100, 150]], [[100, 200]])`), true, 'cancel outward pans at a scroll boundary');
  assert.equal(await evaluate(`(() => {
    const list = document.querySelector('#list');
    list.scrollTop = list.scrollHeight;
    return pan(list);
  })()`), true, 'cancel outward pans at the bottom boundary too');
  assert.deepEqual(await evaluate(`(() => {
    const list = document.querySelector('#list');
    list.scrollTop = 100;
    touch(list, 'touchstart', [[100, 200]]);
    const first = touch(list, 'touchmove', [[100, 150]]);
    list.scrollTop = list.scrollHeight;
    const atEnd = touch(list, 'touchmove', [[100, 100]]);
    touch(list, 'touchend', []);
    touch('#scrim', 'touchstart', [[100, 200]]);
    const blocked = touch('#scrim', 'touchmove', [[100, 150]]);
    touch('#scrim', 'touchcancel', []);
    return [first, atEnd, blocked, touch('#scrim', 'touchmove', [[100, 100]])];
  })()`), [false, false, true, false], 'keep the chosen scroller for a gesture and clear a blocked pan on touchcancel');
  assert.equal(await evaluate(`document.querySelector('#list').scrollTop = 0;
    document.querySelector('#list').style.overscrollBehavior = 'contain';
    pan('#list', [[100, 150]], [[100, 200]])`), false, 'allow a scroller that contains its own overscroll');
  assert.equal(await evaluate(`pan(document.querySelector('#shadow').shadowRoot.querySelector('div div'))`),
    false, 'recognize a scroller in the composed path');
  assert.equal(await evaluate(`pan('#fits')`), true, 'fitting content cannot absorb a pan even with overscroll containment');
  assert.deepEqual(await evaluate(`(() => {
    const strip = document.querySelector('#strip');
    strip.scrollLeft = 100;
    touch(strip, 'touchstart', [[100, 200]]);
    const wobble = touch(strip, 'touchmove', [[102, 202]]);
    const swipe = touch(strip, 'touchmove', [[60, 203]]);
    touch(strip, 'touchend', []);
    strip.scrollLeft = 0;
    return [wobble, swipe, pan(strip, [[100, 200]], [[150, 200]])];
  })()`), [false, false, true], 'horizontal overlay scrolling survives initial wobble but outward edge pans are blocked');
  assert.equal(await evaluate(`pan('#slider', [[100, 150]], [[160, 150]])`), false, 'allow native range dragging');
  assert.equal(await evaluate(`document.querySelector('#slider').disabled = true; pan('#slider')`),
    true, 'a disabled range does not consume a drag');
  assert.deepEqual(await evaluate(`(() => {
    touch('#scrim', 'touchstart', [[100, 200]]);
    const wobble = touch('#scrim', 'touchmove', [[102, 202]]);
    const pan = touch('#scrim', 'touchmove', [[100, 160]]);
    touch('#scrim', 'touchstart', [[100, 160], [125, 160]]);
    const pinch = touch('#scrim', 'touchmove', [[90, 160], [140, 160]]);
    touch('#scrim', 'touchend', []);
    return [wobble, pan, pinch];
  })()`), [false, true, false], 'a pinch is never cancelled, including after a blocked one-finger pan');

  await send('Emulation.setPageScaleFactor', {pageScaleFactor: 2});
  await waitFor('visualViewport.scale > 1');
  assert.equal(await evaluate(`pan('#scrim')`), false, 'allow visual-viewport panning while zoomed');
  await send('Emulation.setPageScaleFactor', {pageScaleFactor: 1});
  await waitFor('visualViewport.scale === 1');
  assert.equal(await evaluate(`pan('#scrim')`), true, 'guard page pans again at normal zoom');
  await setTouchMode(false);
  assert.equal(await evaluate(`pan('#scrim')`), false, 'do not intercept touch with a fine primary pointer');
  assert.equal(await evaluate('getComputedStyle(root).overflowY'), 'hidden', 'fine pointer still keeps the page locked');
  await setTouchMode(true);
  assert.equal(await evaluate(`pan('#scrim')`), true, 'resume coarse-pointer interception during the same lock');
  await evaluate('releaseTouch()');
  assert.equal(await evaluate(`pan('#scrim')`), false, 'remove touch interception after the last release');
  await setTouchMode(false);
  await setTouchMode(true);
  assert.equal(await evaluate(`pan('#scrim')`), false, 'a pointer change after release must not resurrect the guard');
  assert.deepEqual(exceptions, []);
});
console.log('useScrollLock document and gesture behavior verified');
