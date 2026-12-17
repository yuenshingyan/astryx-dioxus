import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL is required');
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL});
  await waitFor(`document.querySelector('#use-icon-inherited-glyph > svg') !== null`);

  const result = await evaluate(`(() => {
    document.documentElement.style.fontSize = '16px';
    const sample = document.querySelector('#use-icon-raw-glyph');
    const context = sample.querySelector('#use-icon-inherited-glyph');
    const raw = context.querySelector(':scope > svg');
    const labeled = sample.querySelector('[role="img"]');
    const dimensions = element => {
      const {width, height} = element.getBoundingClientRect();
      return [width, height];
    };
    const inherited = [[18, 'rgb(12, 34, 56)'], [30, 'rgb(90, 20, 12)']].map(([size, color]) => {
      context.style.fontSize = size + 'px';
      context.style.color = color;
      return [...dimensions(raw), getComputedStyle(raw.querySelector('path')).fill];
    });
    return {
      inherited,
      rawHidden: raw.getAttribute('aria-hidden'),
      labeledSize: dimensions(labeled.querySelector('svg')),
      label: labeled.getAttribute('aria-label'),
      labelHidden: labeled.getAttribute('aria-hidden'),
    };
  })()`);
  assert.deepEqual(result, {
    inherited: [[18, 18, 'rgb(12, 34, 56)'], [30, 30, 'rgb(90, 20, 12)']],
    rawHidden: 'true',
    labeledSize: [24, 24],
    label: 'Deployment succeeded',
    labelHidden: null,
  });
  assert.deepEqual(exceptions, []);
  console.log('useIcon: inherited size and color, raw SVG, and explicit labeled Icon');
});
