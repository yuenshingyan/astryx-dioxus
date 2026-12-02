import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Canvas rasterization can differ between the initial draw and a redraw after
// readback. Allow antialiasing differences relative to the ink, not to the
// mostly transparent canvas (which would hide a misplaced line).
const maxInkDifference = 0.15;
function inkDifference(actual, expected) {
  assert.equal(actual.width, expected.width, 'canvas width');
  assert.equal(actual.height, expected.height, 'canvas height');
  let difference = 0;
  let coverage = 0;
  for (const [index, alpha] of expected.alpha.entries()) {
    difference += Math.abs(actual.alpha[index] - alpha);
    coverage += Math.max(actual.alpha[index], alpha);
  }
  assert.ok(coverage > 0, 'canvas comparison has ink');
  return difference / coverage;
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8237'});

  const fixture = `document.getElementById('i18n-direction-hook')`;
  const canvas = `${fixture}?.querySelector('canvas')`;
  const readPixels = `canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data`;
  const captureInk = () => evaluate(`(() => {
    const canvas = ${canvas};
    const {width, height} = canvas;
    const alpha = Array.from((${readPixels}).filter((_, i) => i % 4 === 3));
    return {width, height, alpha};
  })()`);
  // Sample the old (bottom) and new (top) ends of the plotted time axis,
  // not the element's geometry or data-direction alone.
  const hasAxis = (direction) => `(() => {
    const canvas = ${canvas};
    if (canvas?.dataset.direction !== '${direction}') return false;
    const pixels = ${readPixels};
    const edge = 16;
    const left = 0;
    const right = canvas.width - edge;
    const top = 0;
    const bottom = canvas.height - 8;
    const hasInk = (x, y) => {
      for (let row = y; row < y + 8; row++) {
        for (let column = x; column < x + edge; column++) {
          if (pixels[(row * canvas.width + column) * 4 + 3] > 0) return true;
        }
      }
      return false;
    };
    const [start, end] = '${direction}' === 'ltr' ? [left, right] : [right, left];
    return hasInk(start, bottom) && !hasInk(end, bottom) &&
      hasInk(end, top) && !hasInk(start, top);
  })()`;

  await waitFor(hasAxis('ltr'));
  const initialLtr = await captureInk();
  await evaluate(`void (window.directionTestCanvas = ${canvas})`);

  // CSS direction alone must not change pixels drawn in canvas coordinates.
  await evaluate(`void ((${canvas}).style.direction = 'rtl')`);
  assert.equal(await evaluate(`getComputedStyle(${canvas}).direction`), 'rtl');
  const cssOnlyDifference = inkDifference(await captureInk(), initialLtr);
  assert.ok(cssOnlyDifference <= maxInkDifference, `CSS-only direction changed the plot: ${cssOnlyDifference}`);

  await evaluate(`void ((${canvas}).style.direction = 'ltr')`);
  await evaluate(`${fixture}.querySelector('[data-value="ar"]').click()`);
  await waitFor(hasAxis('rtl'));
  assert.equal(await evaluate(`getComputedStyle(${canvas}).direction`), 'ltr');
  assert.equal(await evaluate(`${canvas} === window.directionTestCanvas`), true);
  const rtlDifference = inkDifference(await captureInk(), initialLtr);
  assert.ok(rtlDifference > maxInkDifference, `provider RTL did not change the plot: ${rtlDifference}`);

  await evaluate(`${fixture}.querySelector('[data-value="en"]').click()`);
  await waitFor(hasAxis('ltr'));
  assert.equal(await evaluate(`${canvas} === window.directionTestCanvas`), true);
  const restoredDifference = inkDifference(await captureInk(), initialLtr);
  assert.ok(restoredDifference <= maxInkDifference, `provider LTR did not restore the plot: ${restoredDifference}`);
  assert.deepEqual(exceptions, []);
});
