import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8305'});
  const scroller = `document.querySelector('[aria-label="Onboarding"][role="region"] > .astryx-carousel__scroller')`;
  const plain = `document.querySelector('[aria-label="Feature cards"][role="region"] > .astryx-carousel__scroller')`;
  const toggle = `document.querySelector('#carousel-examples input[role="switch"]')`;
  await waitFor(`${scroller}?.hasAttribute('data-snap-paging-ready') && ${scroller}.tabIndex === 0`);
  assert.match(await evaluate(`document.querySelector('#carousel-examples').textContent`), /useSnapPaging — Onboarding Pages/);
  assert.equal(await evaluate(`${scroller}.dataset.snapPaging`), 'view');
  assert.equal(await evaluate(`${scroller}.children.length`), 5);
  assert.equal(await evaluate(`${plain}.dataset.snapPagingModule === undefined`), true);
  assert.equal(await evaluate(`${plain}.dataset.snapPagingReady === undefined`), true);
  assert.equal(await evaluate(`performance.getEntriesByName(new URL(${scroller}.dataset.snapPagingModule, document.baseURI).href).length`), 1);

  await evaluate(`window.pagingScroller = ${scroller}; pagingScroller.style.width = '490px'; pagingScroller.scrollIntoView({block: 'center'})`);
  const at = index => `Math.abs(pagingScroller.children[${index}].getBoundingClientRect().left - pagingScroller.getBoundingClientRect().left) <= 1`;
  const idle = `pagingScroller.style.scrollSnapType === ''`;
  const waitAt = index => waitFor(`${idle} && ${at(index)}`);
  const reset = async () => {
    await evaluate(`pagingScroller.scrollTo({left: 0, behavior: 'instant'})`);
    await waitAt(0);
  };
  const wheel = (target, deltaX, {deltaMode = 0, legacy = -3 * deltaX} = {}) => `(() => {
    const e = new WheelEvent('wheel', {deltaX: ${deltaX}, deltaMode: ${deltaMode}, bubbles: true, cancelable: true});
    Object.defineProperties(e, {wheelDeltaX: {value: ${legacy}}, wheelDeltaY: {value: 0}});
    (${target}).dispatchEvent(e);
    return e.defaultPrevented;
  })()`;
  await reset();
  // The mode is chosen when the burst begins, not when it settles.
  assert.equal(await evaluate(`${wheel('pagingScroller', 900)} && (${toggle}.click(), true)`), true);
  await waitAt(2);
  await waitFor(`${scroller}.dataset.snapPaging === 'item'`);
  assert.equal(await evaluate(`pagingScroller === ${scroller}`), true);
  await reset();
  assert.equal(await evaluate(wheel('pagingScroller', 900)), true);
  await waitAt(1);
  assert.equal(await evaluate(wheel('pagingScroller', -900)), true);
  await waitAt(0);
  assert.equal(await evaluate(wheel('pagingScroller', 40)), false, 'notched wheel is not captured');
  assert.equal(await evaluate(wheel('pagingScroller', 15, {deltaMode: 1})), false, 'line wheel is not captured');
  assert.equal(await evaluate(wheel(plain, 900)), false, 'plain snap does not capture a trackpad burst');
  assert.equal(await evaluate(`getComputedStyle(pagingScroller).scrollSnapType`), 'inline mandatory');
  await evaluate(`pagingScroller.dispatchEvent(new WheelEvent('wheel', {
    deltaY: 226, shiftKey: true, bubbles: true, cancelable: true,
  }))`);
  await waitAt(1);
  await reset();

  // A CDP touch starting on a slide transfers implicit capture to the scroller.
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await evaluate(`pagingScroller.scrollIntoView({block: 'center', behavior: 'instant'})`);
  const {x, y} = await evaluate(`(() => {
    const box = pagingScroller.getBoundingClientRect();
    return {x: Math.round(box.left + 370), y: Math.round(box.top + box.height / 2 - 25)};
  })()`);
  assert.equal(await evaluate(`document.elementFromPoint(${x}, ${y})?.closest('.astryx-carousel__slide')?.parentElement === pagingScroller`), true, 'touch starts on a slide');
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x, y, id: 1}]});
  await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [{x: x - 40, y, id: 1}]});
  await waitFor(`!(${idle})`);
  // The next move delivers the slide's lostpointercapture before pointermove.
  await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [{x: x - 320, y, id: 1}]});
  await waitFor(`!(${idle}) && ${at(1)}`);
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitAt(1);
  await reset();
  await evaluate(`${toggle}.click()`);
  await waitFor(`${scroller}.dataset.snapPaging === 'view'`);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x, y, id: 2}]});
  await send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: [{x: x - 320, y, id: 2}]});
  await waitFor(`!(${idle})`);
  await send('Input.dispatchTouchEvent', {type: 'touchCancel', touchPoints: []});
  await waitAt(0);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  // Logical forward in RTL is a negative physical delta; the stop is padded.
  await evaluate(`pagingScroller.parentElement.dir = 'rtl';
    pagingScroller.parentElement.style.setProperty('--_carousel-padding', '12px');
    pagingScroller.scrollTo({left: 0, behavior: 'instant'});`);
  assert.equal(await evaluate(wheel('pagingScroller', -900)), true);
  await waitFor(`${idle} && pagingScroller.scrollLeft < 0 &&
    Math.abs(pagingScroller.getBoundingClientRect().right - pagingScroller.children[2].getBoundingClientRect().right - 12) <= 1`);
  assert.deepEqual(exceptions, []);
  console.log('useSnapPaging: opt-in loading, view and item stops, swipe cancellation, live mode changes, wheel and native snap separation');
});
