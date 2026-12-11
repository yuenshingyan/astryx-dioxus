import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Geometry assertions are behavioral checks, not pinned-appearance evidence.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8201'});
  await waitFor(`!!document.getElementById('item-align-tall')`);
  await evaluate('document.fonts.ready.then(() => true)');

  const alignment = await evaluate(`(() => {
    const metrics = id => {
      const row = document.getElementById(id);
      const label = row.querySelector('.astryx-item__label');
      const content = row.querySelector('.astryx-item__content').getBoundingClientRect();
      const line = label.getBoundingClientRect();
      const marks = [...row.querySelectorAll('[data-item-mark]')].map(mark => {
        const rect = mark.getBoundingClientRect();
        return {top: rect.top, center: (rect.top + rect.bottom) / 2};
      });
      return {marks, contentCenter: (content.top + content.bottom) / 2,
        labelTop: line.top, lineCenter: line.top + parseFloat(getComputedStyle(label).lineHeight) / 2,
        inset: line.top - row.getBoundingClientRect().top - parseFloat(getComputedStyle(row).paddingTop)};
    };
    return Object.fromEntries(['center', 'start', 'first-line', 'tall'].map(name =>
      [name, metrics('item-align-' + name)]));
  })()`);
  const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) <= 1,
    `${message}: ${actual} vs ${expected}`);
  for (const mark of alignment.center.marks) {
    near(mark.center, alignment.center.contentCenter, 'center slots center on the full text block');
  }
  for (const mark of alignment.start.marks) {
    near(mark.top, alignment.start.labelTop, 'start slots share the label top');
  }
  for (const mark of alignment['first-line'].marks) {
    near(mark.center, alignment['first-line'].lineCenter, 'small slots center on the first label line');
  }
  near(alignment.tall.marks[0].center, alignment.tall.lineCenter, 'tall slot centers on the first label line');
  assert.ok(alignment.tall.inset > alignment['first-line'].inset + 10,
    'a tall slot must push text down rather than overflow above the row');

  assert.deepEqual(await evaluate(`['default', 'compact', 'spacious'].map(name => {
    const style = getComputedStyle(document.getElementById('item-density-' + name));
    return [style.paddingBlockStart, style.paddingBlockEnd, style.paddingInlineStart, style.paddingInlineEnd];
  })`), [
    ['8px', '8px', '8px', '8px'],
    ['4px', '4px', '8px', '8px'],
    ['12px', '12px', '12px', '12px'],
  ]);

  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('item-inline-preview');
    const label = row.querySelector('.astryx-item__label');
    const description = row.querySelector('.astryx-item__description');
    const labelRect = label.getBoundingClientRect();
    const descriptionRect = description.getBoundingClientRect();
    const stacked = document.querySelector('#item-align-center .astryx-item__description');
    return [label.scrollWidth <= label.clientWidth, description.scrollWidth > description.clientWidth,
      getComputedStyle(description).textOverflow,
      Math.abs((labelRect.top + labelRect.bottom) / 2 - (descriptionRect.top + descriptionRect.bottom) / 2) <= 1,
      stacked.getBoundingClientRect().top >= document.querySelector('#item-align-center .astryx-item__label').getBoundingClientRect().bottom];
  })()`), [true, true, 'ellipsis', true, true]);

  assert.deepEqual(await evaluate(`['item-density-default', 'item-root-li', 'item-root-span'].map(id => {
    const row = document.getElementById(id);
    return [row.tagName, row.hasAttribute('tabindex')];
  })`), [['DIV', false], ['LI', false], ['SPAN', false]]);
  assert.deepEqual(exceptions, []);
  console.log('Item closure: slot alignment, tall-slot displacement, all densities, layout, and native roots passed');
});
