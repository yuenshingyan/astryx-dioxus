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
  assert.equal(await evaluate(`document.querySelectorAll('[data-snap-paging-module]').length`), 1);
  assert.equal(await evaluate(`document.querySelectorAll('[data-snap-paging-ready]').length`), 1);
  assert.equal(await evaluate(`getComputedStyle(${plain}).touchAction`), 'auto');
  assert.equal(await evaluate(`performance.getEntriesByName(new URL(${scroller}.dataset.snapPagingModule, document.baseURI).href).length`), 1);

  // The start two items ahead is beyond one viewport but closer to that
  // distance than the adjacent start. View paging must round up.
  await evaluate(`window.pagingScroller = ${scroller}; pagingScroller.style.width = '400px'; pagingScroller.scrollIntoView({block: 'center'})`);
  assert.equal(await evaluate(`(() => {
    const [first, second, third] = [...pagingScroller.children].map(slide => slide.getBoundingClientRect().left);
    const width = pagingScroller.clientWidth;
    return second - first < width && third - first > width && third - first - width < width - (second - first);
  })()`), true, 'fixture requires rounding up to the nearest item start');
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

  // Unlike dispatchEvent, CDP wheel input exercises the browser's default scroll.
  // A large notched delta should land beyond the first item even in item mode.
  const assertNativeWheel = async (target, description) => {
    const {x, y} = await evaluate(`(() => {
      const row = ${target};
      row.style.width = '400px';
      row.scrollTo({left: 0, behavior: 'instant'});
      row.scrollIntoView({block: 'center', behavior: 'instant'});
      const result = window.nativeWheel = {};
      row.addEventListener('wheel', event => {
        result.input = {trusted: event.isTrusted, prevented: event.defaultPrevented};
        const recordSettle = () => {
          if (row.scrollLeft <= 0) return;
          result.settled = true;
          row.removeEventListener('scrollend', recordSettle);
        };
        row.addEventListener('scrollend', recordSettle);
      }, {once: true});
      const box = row.getBoundingClientRect();
      return {x: Math.round(box.left + 120), y: Math.round(box.top + box.height / 2)};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseWheel', x, y, deltaX: 440, deltaY: 0});
    await waitFor(`window.nativeWheel.settled`);
    assert.deepEqual(await evaluate(`window.nativeWheel.input`), {trusted: true, prevented: false}, description);
    assert.equal(await evaluate(`(() => {
      const row = ${target};
      const edge = row.getBoundingClientRect().left;
      return getComputedStyle(row).scrollSnapType === 'inline mandatory' &&
        row.children[1].getBoundingClientRect().left < edge - 1 &&
        [...row.children].some(slide => Math.abs(slide.getBoundingClientRect().left - edge) <= 1);
    })()`), true, `${description}: settles past one item on a CSS snap stop`);
  };
  await assertNativeWheel(scroller, 'notched horizontal wheel on item paging remains native');
  await assertNativeWheel(plain, 'plain snap is not limited to one item');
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
  await evaluate(`${toggle}.click()`);
  await waitFor(`${scroller}.dataset.snapPaging === 'view'`);
  assert.equal(await evaluate(`pagingScroller === ${scroller} && !(${idle}) && ${at(1)}`), true,
    'the updated option does not reattach or widen the active one-item drag');
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitAt(1);
  await reset();
  assert.equal(await evaluate(wheel('pagingScroller', 900)), true);
  await waitAt(2);
  await reset();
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
  console.log('useSnapPaging: opt-in loading, view and item stops, live mode changes, touch cancellation, and native wheel settling');
});
