import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8237'});

  const fixture = `document.getElementById('i18n-direction-hook')`;
  const canvas = `${fixture}?.querySelector('canvas')`;
  const bitmap = `${canvas}.toDataURL()`;
  // Sample the old (bottom) and new (top) ends of the plotted time axis,
  // not the element's geometry or data-direction alone.
  const hasAxis = (direction) => `(() => {
    const canvas = ${canvas};
    if (canvas?.dataset.direction !== '${direction}') return false;
    const context = canvas.getContext('2d');
    const edge = 16;
    const left = 0;
    const right = canvas.width - edge;
    const top = 0;
    const bottom = canvas.height - 8;
    const hasInk = (x, y) => context.getImageData(x, y, edge, 8).data
      .some((value, index) => index % 4 === 3 && value > 0);
    const [start, end] = '${direction}' === 'ltr' ? [left, right] : [right, left];
    return hasInk(start, bottom) && !hasInk(end, bottom) &&
      hasInk(end, top) && !hasInk(start, top);
  })()`;

  await waitFor(hasAxis('ltr'));
  const initialLtr = await evaluate(bitmap);
  await evaluate(`void (window.directionTestCanvas = ${canvas})`);

  // CSS direction alone must not change pixels drawn in canvas coordinates.
  await evaluate(`void ((${canvas}).style.direction = 'rtl')`);
  assert.equal(await evaluate(`getComputedStyle(${canvas}).direction`), 'rtl');
  assert.equal(await evaluate(bitmap), initialLtr);

  await evaluate(`void ((${canvas}).style.direction = 'ltr')`);
  await evaluate(`${fixture}.querySelector('[data-value="ar"]').click()`);
  await waitFor(hasAxis('rtl'));
  assert.equal(await evaluate(`getComputedStyle(${canvas}).direction`), 'ltr');
  assert.equal(await evaluate(`${canvas} === window.directionTestCanvas`), true);
  assert.notEqual(await evaluate(bitmap), initialLtr);

  await evaluate(`${fixture}.querySelector('[data-value="en"]').click()`);
  await waitFor(hasAxis('ltr'));
  assert.equal(await evaluate(`${canvas} === window.directionTestCanvas`), true);
  assert.equal(await evaluate(bitmap), initialLtr);
  assert.deepEqual(exceptions, []);
});
