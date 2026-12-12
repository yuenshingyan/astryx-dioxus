import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

function assertSameCanvasDrawing(actual, expected, width, height) {
  assert.equal(actual.length, width * height * 4);
  assert.equal(expected.length, actual.length);
  // Readback can switch raster backends, changing edge coverage substantially.
  // Compare colored stroke support, not coverage: every pixel with alpha >= 32
  // must have a same-color neighbor within one pixel, in both directions.
  // Low-alpha fringe is ignored; missing/displaced segments cannot average away.
  assert.ok(expected.some((value, index) => index % 4 === 3 && value >= 32),
    'The reference drawing must contain a visible stroke');
  const matches = (source, target, x, y) => {
    const sourceIndex = (y * width + x) * 4;
    if (source[sourceIndex + 3] < 32) return true;
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        const tx = x + dx;
        const ty = y + dy;
        if (tx < 0 || ty < 0 || tx >= width || ty >= height) continue;
        const targetIndex = (ty * width + tx) * 4;
        if (target[targetIndex + 3] < 32) continue;
        const hasSameColor = [0, 1, 2].every(channel =>
          Math.abs(source[sourceIndex + channel] - target[targetIndex + channel]) <= 8);
        if (hasSameColor) return true;
      }
    }
    return false;
  };
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      assert.ok(matches(actual, expected, x, y) && matches(expected, actual, x, y),
        `LTR round trip drawing differs near (${x}, ${y})`);
    }
  }
}

function assertCanvasComparatorRegressionCases() {
  const width = 20;
  const height = 10;
  const drawing = ({alpha = 255, dy = 0, missing = false, mirrored = false,
    color = [0, 100, 224]} = {}) => {
    const pixels = Array(width * height * 4).fill(0);
    for (let x = 2; x < 18; x++) {
      if (missing && x >= 8 && x <= 12) continue;
      const y = (mirrored ? 7 - Math.floor(x / 3) : Math.floor(x / 3)) + dy;
      pixels.splice((y * width + x) * 4, 4, ...color, alpha);
    }
    return pixels;
  };
  const reference = drawing();
  const compare = actual => assertSameCanvasDrawing(actual, reference, width, height);
  compare(reference);
  // Large coverage changes and a one-pixel raster shift preserve stroke geometry.
  compare(drawing({alpha: 80, dy: 1}));
  for (const invalid of [Array(reference.length).fill(0), drawing({missing: true}),
    drawing({mirrored: true}), drawing({dy: 2}), drawing({color: [224, 0, 0]})]) {
    assert.throws(() => compare(invalid), /LTR round trip drawing differs/);
  }
}

assertCanvasComparatorRegressionCases();

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8237'});

  const shipped = `document.getElementById('i18n-shipped-locale')`;
  const shippedInput = `${shipped}?.querySelector('input')`;
  const shippedPicker = `${shipped}?.querySelector('.astryx-date-input__picker')`;
  await waitFor(`${shippedInput}?.placeholder === 'Select a date'`);
  await evaluate(`void (window.i18nShippedInput = ${shippedInput})`);
  await evaluate(`${shipped}.querySelector('[data-value="fr-FR"]').click()`);
  await waitFor(`${shippedInput}?.placeholder === 'Sélectionner une date' && ${shippedPicker}?.ariaLabel === 'Ouvrir le calendrier'`);
  assert.equal(await evaluate(`${shippedInput}.closest('[lang]').lang`), 'fr-FR');
  await evaluate(`${shipped}.querySelector('[data-value="en"]').click()`);
  await waitFor(`${shippedInput}?.placeholder === 'Select a date' && ${shippedPicker}?.ariaLabel === 'Open calendar'`);
  assert.equal(await evaluate(`${shippedInput} === window.i18nShippedInput`), true);

  const override = `document.getElementById('i18n-overrides')`;
  await waitFor(`${override}?.querySelector('input')?.placeholder === 'Choose a date…'`);
  const overridePicker = `${override}.querySelector('.astryx-date-input__picker')`;
  assert.equal(await evaluate(`${overridePicker}.ariaLabel`), 'Open calendar');
  await evaluate(`${override}.querySelector('[data-value="pt-BR"]').click()`);
  await waitFor(`${override}?.querySelector('input')?.placeholder === 'Select a date'`);
  assert.equal(await evaluate(`${overridePicker}.ariaLabel`), 'Open calendar');
  await evaluate(`${override}.querySelector('[data-value="en"]').click()`);
  await waitFor(`${override}?.querySelector('input')?.placeholder === 'Choose a date…'`);

  const local = `document.getElementById('i18n-local-catalog')`;
  const nav = `${local}?.querySelector('nav')`;
  await waitFor(`${nav}?.textContent.includes('Próxima página')`);
  await evaluate(`${nav}.lastElementChild.click()`);
  await waitFor(`${nav}.querySelector('[aria-current=page]')?.textContent.trim() === '3'`);
  await evaluate(`${local}.querySelector(':scope > button').click()`);
  await waitFor(`${nav}.textContent.includes('Next page') && ${nav}.textContent.includes('Previous page')`);
  assert.equal(await evaluate(`${nav}.querySelector('[aria-current=page]').textContent.trim()`), '3');
  await evaluate(`${local}.querySelector(':scope > button').click()`);
  await waitFor(`${nav}.textContent.includes('Próxima página') && ${nav}.textContent.includes('Página anterior')`);
  assert.equal(await evaluate(`${nav}.querySelector('[aria-current=page]').textContent.trim()`), '3');

  const rtl = `document.getElementById('i18n-rtl-direction')`;
  const previousLeftOfPageOne = `(() => {
    const nav = ${rtl}.querySelector('nav');
    const previous = nav.firstElementChild.getBoundingClientRect();
    const first = nav.querySelector('[aria-label="Go to page 1"]').getBoundingClientRect();
    return previous.left < first.left;
  })()`;
  assert.equal(await evaluate(previousLeftOfPageOne), true);
  await evaluate(`${rtl}.querySelector('[data-value="ar-SA"]').click()`);
  await waitFor(`${rtl}.querySelector('[dir]')?.dir === 'rtl'`);
  assert.equal(await evaluate(previousLeftOfPageOne), false);
  assert.equal(await evaluate(`${rtl}.querySelector('[aria-current=page]').textContent.trim()`), '3');
  assert.equal(await evaluate(`${rtl}.querySelector('[dir]').classList.contains('astryx-stack')`), true);
  await evaluate(`${rtl}.querySelector('nav').lastElementChild.click()`);
  await waitFor(`${rtl}.querySelector('[aria-current=page]')?.textContent.trim() === '4'`);
  await evaluate(`${rtl}.querySelector('[data-value="en"]').click()`);
  await waitFor(`${rtl}.querySelector('[dir]')?.dir === 'ltr'`);
  assert.equal(await evaluate(previousLeftOfPageOne), true);
  assert.equal(await evaluate(`${rtl}.querySelector('[aria-current=page]').textContent.trim()`), '4');

  const hook = `document.getElementById('i18n-direction-hook')`;
  const canvas = `${hook}?.querySelector('canvas')`;
  const checkSparkline = async (direction, latest, opposite) => {
    await waitFor(`${canvas}?.dataset.direction === '${direction}' && getComputedStyle(${canvas}).direction === '${direction}'`);
    // Compare the actual context consumer and caller-owned wrapper to the host Intl API.
    assert.equal(await evaluate(`(() => {
      const wrapper = ${canvas}.closest('[lang]');
      const locale = new Intl.Locale(wrapper.lang);
      const info = typeof locale.getTextInfo === 'function' ? locale.getTextInfo() : locale.textInfo;
      return info.direction === ${canvas}.dataset.direction && wrapper.dir === info.direction;
    })()`), true);
    await waitFor(`(() => {
      const context = ${canvas}.getContext('2d');
      return context.getImageData(${latest}, 5, 1, 1).data[3] === 255 &&
        context.getImageData(${opposite}, 5, 1, 1).data[3] === 0;
    })()`);
  };
  await checkSparkline('ltr', 196, 4);
  // This is a redraw regression comparison, not a pinned upstream visual reference.
  const canvasPixels = `Array.from(${canvas}.getContext('2d').getImageData(0, 0, 200, 60).data)`;
  const initialLtrPixels = await evaluate(canvasPixels);
  await evaluate(`void (window.i18nTestCanvas = ${canvas})`);
  await evaluate(`${hook}.querySelector('[data-value="ar"]').click()`);
  await checkSparkline('rtl', 4, 196);
  assert.notDeepEqual(await evaluate(canvasPixels), initialLtrPixels, 'RTL redraw changes the canvas bitmap');
  assert.equal(await evaluate(`${canvas} === window.i18nTestCanvas`), true);
  await evaluate(`${hook}.querySelector('[data-value="en"]').click()`);
  await checkSparkline('ltr', 196, 4);
  assert.equal(await evaluate(`${canvas} === window.i18nTestCanvas`), true);
  assertSameCanvasDrawing(await evaluate(canvasPixels), initialLtrPixels, 200, 60);

  assert.deepEqual(exceptions, []);
  console.log('InternationalizationProvider: shipped/local catalogs, sparse overrides, layout direction and canvas drawing passed');
});
