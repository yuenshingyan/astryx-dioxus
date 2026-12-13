import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8298'});
  const form = `document.querySelector('#slider-examples form')`;
  const ranges = `(${form}.querySelectorAll('input[type=range]'))`;
  await waitFor(`${form} && ${ranges}.length === 7`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
  };
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'slider' && node.name?.value === 'Volume'));
  const group = nodes.find(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Bounds with minimum gap');
  assert.ok(group);
  const nodeById = new Map(nodes.map(node => [node.nodeId, node]));
  const inGroup = node => {
    for (let parent = nodeById.get(node.parentId); parent; parent = nodeById.get(parent.parentId)) {
      if (parent === group) return true;
    }
    return false;
  };
  assert.deepEqual(nodes.filter(node => node.role?.value === 'slider' && inGroup(node))
    .map(node => node.name.value), ['Minimum value', 'Maximum value']);
  const formValues = () => evaluate(`Array.from(new FormData(${form}))`);
  const marks = index => `Array.from(${ranges}[${index}].parentElement.querySelectorAll('.astryx-slider__mark'))`;
  assert.deepEqual(await evaluate(`${marks(0)}.map(el => el.textContent)`), ['0', '25', '50', '75', '100']);
  assert.ok(await evaluate(`${marks(0)}[0].parentElement.getAttribute('aria-hidden') === 'true'`));
  assert.ok(await evaluate(`${marks(0)}[0].getBoundingClientRect().x < ${marks(0)}[4].getBoundingClientRect().x`));
  assert.ok(await evaluate(`${marks(1)}[0].getBoundingClientRect().y > ${marks(1)}[1].getBoundingClientRect().y`));
  assert.deepEqual(await evaluate(`${marks(0)}.filter(el => el.hasAttribute('data-filled')).map(el => el.textContent)`), ['0', '25', '50']);
  const caption = `${ranges}[0].closest('.astryx-slider').querySelector('.astryx-slider__value')`;
  assert.equal(await evaluate(`${caption}.textContent`), '50%');
  assert.equal(await evaluate(`${ranges}[0].getAttribute('aria-valuetext')`), '50%');
  assert.equal(await evaluate(`${ranges}[1].getAttribute('aria-valuetext')`), null);
  await evaluate(`${ranges}[0].focus()`);
  await press('ArrowRight', 39);
  await waitFor(`${ranges}[0].dataset.value === '51' && ${caption}.textContent === '51%' && ${ranges}[0].getAttribute('aria-valuetext') === '51%'`);
  await evaluate(`${form}.dir = 'rtl'`);
  assert.ok(await evaluate(`${marks(0)}[0].getBoundingClientRect().x > ${marks(0)}[4].getBoundingClientRect().x`));
  await press('ArrowLeft', 37);
  await waitFor(`${ranges}[0].dataset.value === '52'`);
  await press('PageUp', 33);
  await waitFor(`${caption}.textContent === '62%' && ${ranges}[0].getAttribute('aria-valuetext') === '62%'`);
  assert.deepEqual(await formValues(), [['volume', '62'], ['bounds', '20'], ['bounds', '80']]);
  await press('PageDown', 34);
  await waitFor(`${ranges}[0].dataset.value === '52'`);
  await evaluate(`${ranges}[1].focus()`);
  await press('ArrowUp', 38);
  await waitFor(`${ranges}[1].dataset.value === '30'`);
  await press('PageUp', 33);
  await waitFor(`${ranges}[1].dataset.value === '80'`);
  await press('PageUp', 33);
  await waitFor(`${ranges}[1].dataset.value === '100'`);
  await press('PageDown', 34);
  await waitFor(`${ranges}[1].dataset.value === '50'`);
  await evaluate(`(() => {
    const input = ${ranges}[2];
    window.fixedVolumePageEvents = [];
    for (const type of ['input', 'change']) {
      input.addEventListener(type, () => window.fixedVolumePageEvents.push([type, input.value]));
    }
    input.focus();
  })()`);
  await press('PageUp', 33);
  await waitFor(`window.fixedVolumePageEvents.length >= 2 && ${ranges}[2].value === '30'`);
  assert.deepEqual(await evaluate('window.fixedVolumePageEvents'), [['input', '40'], ['change', '40']]);
  await press('End', 35);
  await waitFor(`${ranges}[2].value === '30'`);
  assert.deepEqual(await formValues(), [['volume', '52'], ['bounds', '20'], ['bounds', '80']]);
  assert.ok(await evaluate(`${ranges}[3].disabled`));
  await evaluate(`${ranges}[0].focus()`);
  await press('Home', 36);
  await waitFor(`${ranges}[0].dataset.value === '0' && ${marks(0)}.filter(el => el.hasAttribute('data-filled')).length === 1`);
  const boundValue = await evaluate(`(() => {
    const input = ${ranges}[0];
    const events = [];
    for (const type of ['input', 'change']) {
      input.addEventListener(type, () => events.push([type, input.value]));
    }
    window.sliderBoundEvents = events;
    return input.value;
  })()`);
  assert.equal(boundValue, '0');
  // In RTL ArrowRight steps toward min. No key here changes the value, but
  // each must reach the onchange path once, without emitting oninput.
  await press('ArrowRight', 39);
  await press('PageDown', 34);
  await press('Home', 36);
  assert.deepEqual(await evaluate('window.sliderBoundEvents'), Array(3).fill(['change', '0']));
  await evaluate(`${form}.dir = 'ltr'; ${ranges}[5].focus()`);
  await press('End', 35);
  await waitFor(`${ranges}[5].dataset.value === '70' && ${ranges}[6].min === '80'`);
  assert.deepEqual(await formValues(), [['volume', '0'], ['bounds', '70'], ['bounds', '80']]);

  const point = expression => evaluate(`(async () => {
    const element = ${expression};
    element.scrollIntoView({block: 'center', behavior: 'instant'});
    // CDP's wheel acknowledgement does not wait for compositor scrolling.
    // Measure a settled target, not a coordinate that moves before pointerdown.
    let previous;
    let stable = 0;
    for (let frame = 0; frame < 300; frame++) {
      await new Promise(requestAnimationFrame);
      const {x, y, width, height} = element.getBoundingClientRect();
      const current = JSON.stringify([x, y, width, height]);
      stable = current === previous ? stable + 1 : 0;
      if (stable === 10) return {x: x + width / 2, y: y + height / 2};
      previous = current;
    }
    throw new Error('Slider pointer target did not settle: ' + ${JSON.stringify(expression)});
  })()`);
  const shift = (p, dx, dy = 0) => ({x: p.x + dx, y: p.y + dy});
  const mouse = (type, p, down = false, pointerType = 'mouse') => send('Input.dispatchMouseEvent', {
    type, ...p, button: type === 'mouseMoved' ? 'none' : 'left', buttons: down ? 1 : 0,
    clickCount: type === 'mouseMoved' ? 0 : 1, pointerType,
  });
  const locked = `${ranges}[4]`;
  const reason = `document.getElementById(${locked}.getAttribute('aria-describedby'))`;
  const lockedPoint = await point(locked);
  assert.ok(await evaluate(`!${locked}.disabled && ${locked}.getAttribute('aria-disabled') === 'true'`));
  await mouse('mouseMoved', lockedPoint);
  await waitFor(`getComputedStyle(${reason}).visibility === 'visible'`);
  await evaluate(`${locked}.focus()`);
  await mouse('mouseMoved', shift(lockedPoint, -100));
  await press('End', 35);
  assert.ok(await evaluate(`document.activeElement === ${locked} && ${locked}.value === '40' && getComputedStyle(${reason}).visibility === 'visible'`));
  await mouse('mousePressed', lockedPoint, true);
  await mouse('mouseMoved', shift(lockedPoint, 45), true);
  await mouse('mouseReleased', shift(lockedPoint, 45));
  assert.equal(await evaluate(`${locked}.dataset.value`), '40');

  const volume = `${ranges}[0]`;
  const scale = `${volume}.parentElement`;
  const thumb = `${volume}.nextElementSibling`;
  const committed = `document.getElementById('slider-volume-commit').textContent`;
  const value = () => evaluate(`Number(${volume}.dataset.value)`);
  const verifyContrast = async state => {
    const ratios = await evaluate(`(() => {
      const context = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
      const luminance = paint => {
        context.clearRect(0, 0, 1, 1);
        context.fillStyle = paint;
        context.fillRect(0, 0, 1, 1);
        const channels = Array.from(context.getImageData(0, 0, 1, 1).data).slice(0, 3).map(channel => {
          const srgb = channel / 255;
          return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
        });
        return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722 + 0.05;
      };
      const form = ${form};
      const thumb = ${thumb};
      const paint = element => getComputedStyle(element).backgroundColor;
      const ratio = (a, b) => Math.max(a, b) / Math.min(a, b);
      form.style.backgroundColor = 'var(--color-background-surface)';
      try {
        return ['light', 'dark'].flatMap(scheme => {
          form.style.colorScheme = scheme;
          const style = getComputedStyle(thumb);
          const inner = style.boxShadow.match(/^(?:inset )?((?:rgb|color)\\([^)]*\\))/)[1];
          const edges = [style.borderTopColor, inner].map(luminance);
          const rail = ${scale}.querySelector('.astryx-slider__rail');
          return [form, rail, rail.firstElementChild].map(background =>
            Math.max(...edges.map(edge => ratio(edge, luminance(paint(background))))));
        });
      } finally {
        form.style.removeProperty('background-color');
        form.style.removeProperty('color-scheme');
      }
    })()`);
    assert.ok(ratios.every(ratio => ratio >= 3), `${state} thumb edge contrasts: ${ratios}`);
  };
  const railMiddle = await point(scale);
  await mouse('mousePressed', railMiddle, true);
  await waitFor(`${volume}.dataset.value === '50'`);
  assert.equal(await evaluate(committed), '0');
  await mouse('mouseReleased', railMiddle);
  await waitFor(`${committed} === '50'`);
  // Mouse tracks past its hysteresis and commits immediately on release.
  let center = await point(thumb);
  await mouse('mouseMoved', shift(center, 30));
  await verifyContrast('rest');
  await mouse('mouseMoved', center);
  await verifyContrast('hover');
  // Contrast probes change form styles; use the resulting layout for the drag.
  center = await point(thumb);
  await mouse('mouseMoved', center);
  assert.ok(await evaluate(`document.elementFromPoint(${center.x}, ${center.y}) === ${volume}`),
    'Volume drag must start on its native input');
  await mouse('mousePressed', center, true);
  await waitFor(`${volume}.dataset.pressed === 'mouse'`);
  await verifyContrast('pressed');
  await mouse('mouseMoved', shift(center, 9), true);
  assert.equal(await value(), 50);
  await mouse('mouseMoved', shift(center, 40), true);
  await waitFor(`Number(${volume}.dataset.value) > 50`);
  assert.equal(await evaluate(committed), '50');
  assert.equal(await evaluate(`${volume}.dataset.pressed`), 'mouse');
  await verifyContrast('dragging after leaving the thumb');
  const mouseValue = await value();
  await mouse('mouseReleased', shift(center, 40));
  await waitFor(`!${volume}.hasAttribute('data-pressed') && Number(${committed}) === ${mouseValue}`);

  const penStart = await point(thumb);
  await mouse('mousePressed', penStart, true, 'pen');
  await mouse('mouseMoved', shift(penStart, -8), true, 'pen');
  assert.equal(await value(), mouseValue);
  await mouse('mouseMoved', shift(penStart, -55), true, 'pen');
  await waitFor(`Number(${volume}.dataset.value) < ${mouseValue}`);
  const penValue = await value();
  await mouse('mouseReleased', shift(penStart, -55), false, 'pen');
  await waitFor(`!${volume}.hasAttribute('data-pressed') && Number(${committed}) === ${penValue}`);
  // A wheel over a focused thumb still propagates and does not step it.
  const wheelPoint = await point(thumb);
  await evaluate(`document.addEventListener('wheel', event => {
    window.sliderWheelCancelled = event.defaultPrevented;
  }, {once: true})`);
  await send('Input.dispatchMouseEvent', {type: 'mouseWheel', ...wheelPoint, deltaX: 0, deltaY: 30});
  await waitFor(`window.sliderWheelCancelled === false`);
  assert.equal(await value(), penValue);

  const price = `Array.from(document.querySelectorAll('#slider-examples [role=group]')).find(el => document.getElementById(el.getAttribute('aria-labelledby'))?.textContent === 'Price range')`;
  const priceThumbs = `${price}.querySelectorAll('input[type=range]')`;
  assert.ok(await evaluate(`(() => {
    const carrier = ${price}.querySelector('.astryx-slider__range-event');
    window.sliderRangeReports = [];
    for (const type of ['input', 'change']) {
      carrier.addEventListener(type, () => window.sliderRangeReports.push([type, carrier.textContent]));
    }
    return carrier instanceof HTMLSpanElement && carrier.hidden;
  })()`));
  await evaluate(`${priceThumbs}[0].focus()`);
  await press('End', 35);
  await waitFor(`${priceThumbs}[0].dataset.value === '80' && ${priceThumbs}[1].dataset.value === '80'`);
  const shared = await point(`${priceThumbs}[1].nextElementSibling`);
  assert.ok(await evaluate(`Array.from(${priceThumbs}).includes(document.elementFromPoint(${shared.x}, ${shared.y}))`),
    'Coincident-thumb pointerdown must hit a Price range input');
  await mouse('mousePressed', shared, true);
  await mouse('mouseMoved', shift(shared, 35), true);
  await waitFor(`${priceThumbs}[0].dataset.value === '80' && Number(${priceThumbs}[1].dataset.value) > 80`);
  await mouse('mouseMoved', shift(shared, -35), true);
  await waitFor(`Number(${priceThumbs}[0].dataset.value) < 80 && ${priceThumbs}[1].dataset.value === '80' && document.activeElement === ${priceThumbs}[0]`);
  const reversed = await evaluate(`Array.from(${priceThumbs}, input => input.dataset.value).join(',')`);
  await mouse('mouseReleased', shift(shared, -35));
  await waitFor(`window.sliderRangeReports.some(([type, value]) => type === 'change' && value === ${JSON.stringify(reversed)})`);
  const rangeReports = await evaluate('window.sliderRangeReports');
  assert.ok(rangeReports.some(([type, value]) => type === 'input' && Number(value.split(',')[1]) > 80));
  assert.ok(rangeReports.some(([type, value]) => type === 'input' && value === reversed));
  assert.deepEqual(rangeReports.at(-1), ['change', reversed]);

  // Enable coarse input and tap a label that sits in the visible thumb's 48 px target.
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await evaluate(`${volume}.focus()`);
  await press('Home', 36);
  await waitFor(`${volume}.dataset.value === '0'`);
  await press('PageUp', 33);
  await waitFor(`${volume}.dataset.value === '10'`);
  await press('PageUp', 33);
  await waitFor(`${volume}.dataset.value === '20' && ${committed} === '20'`);
  await waitFor(`${volume}.getBoundingClientRect().width === 48`);
  const touch = (type, p, timestamp) => send('Input.dispatchTouchEvent', {
    type, touchPoints: p ? [{...p, id: 1}] : [], timestamp,
  });
  const label = await point(`${marks(0)}[1].querySelector('.astryx-slider__mark-label')`);
  const tap = shift(label, 0, -5);
  assert.ok(await evaluate(`document.elementFromPoint(${tap.x}, ${tap.y}).dataset.markValue === '25'`));
  await touch('touchStart', tap);
  assert.equal(await value(), 20);
  await touch('touchEnd');
  await waitFor(`${volume}.dataset.value === '25' && ${committed} === '25'`);
  await waitFor(`!${scale}.hasAttribute('data-tap')`);

  const coarse = shift(await point(thumb), 16);
  await evaluate(`(() => {
    window.sliderNativeGestureReports = [];
    for (const type of ['input', 'change']) document.addEventListener(type, event => {
      if (event.target === ${volume} && event.isTrusted) window.sliderNativeGestureReports.push(type);
    });
  })()`);
  const timestamp = Date.now() / 1000;
  await touch('touchStart', coarse, timestamp);
  assert.equal(await value(), 25, 'coarse thumb press must not start a native range jump');
  await touch('touchMove', shift(coarse, 6), timestamp + 0.01);
  assert.equal(await value(), 25, 'touch travel below 10 px must preserve the controlled value');
  assert.equal(await evaluate(`${volume}.value`), '25', 'native range value must be restored');
  assert.deepEqual(await evaluate('window.sliderNativeGestureReports'), [],
    'native range events must not escape the active custom gesture');
  await touch('touchMove', shift(coarse, 32), timestamp + 0.02);
  await waitFor(`Number(${volume}.dataset.value) > 25`);
  const dragged = await value();
  assert.equal(await evaluate(committed), '25');
  await touch('touchEnd', undefined, timestamp + 0.03);
  await waitFor(`Number(${committed}) > ${dragged} && Number(${volume}.dataset.value) === Number(${committed})`);

  const beforeSwipe = await value();
  const scaleCenter = await point(scale);
  const width = await evaluate(`${scale}.getBoundingClientRect().width`);
  const trackStart = shift(scaleCenter, -width / 2 + 5);
  const scrollOffsets = `(() => {
    const positions = [];
    for (let node = ${scale}; node; node = node.parentElement) positions.push(node.scrollTop);
    return positions;
  })()`;
  const offsets = await evaluate(scrollOffsets);
  await touch('touchStart', trackStart);
  await touch('touchMove', shift(trackStart, 0, -20));
  await touch('touchMove', shift(trackStart, 0, -100));
  await touch('touchEnd');
  await waitFor(`JSON.stringify(${scrollOffsets}) !== ${JSON.stringify(JSON.stringify(offsets))}`);
  assert.equal(await value(), beforeSwipe);
  assert.equal(Number(await evaluate(committed)), beforeSwipe);

  assert.deepEqual(exceptions, []);
  console.log('Slider: accessible names, form values, keyboard, mouse, pen and touch contract passed');
});
