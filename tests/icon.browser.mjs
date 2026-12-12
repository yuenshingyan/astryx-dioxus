import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8150'});
  await waitFor(`document.querySelector('#IconSizes svg') !== null`);

  const measure = `Array.from(document.querySelectorAll('#IconSizes .astryx-icon'), icon => {
    const box = icon.getBoundingClientRect();
    const glyph = icon.querySelector('svg').getBoundingClientRect();
    return [icon.dataset.size, box.width, box.height, glyph.width, glyph.height];
  })`;
  for (const rootSize of [16, 20]) {
    await evaluate(`document.documentElement.style.fontSize = '${rootSize}px'`);
    assert.deepEqual(await evaluate(measure), [
      ['xsm', 0.75], ['sm', 1], ['md', 1.25], ['lg', 1.5],
    ].map(([size, rem]) => [size, ...Array(4).fill(rootSize * rem)]));
  }
  await evaluate(`document.documentElement.style.removeProperty('font-size')`);

  const glyphCounts = await evaluate(`[
    'IconShowcase', 'IconNonSemanticColors', 'IconSemanticColors', 'IconStatusIcons',
  ].map(id => document.getElementById(id).querySelectorAll('svg[aria-hidden="true"]').length)`);
  assert.deepEqual(glyphCounts, [1, 10, 8, 4]);
  // Pinned IconStatusIcons recipe: ordered text, semantic paint routing and layout.
  assert.deepEqual(await evaluate(`(() => {
    const stack = document.querySelector('#IconStatusIcons');
    const style = getComputedStyle(stack);
    return [style.flexDirection, style.gap, ...Array.from(stack.children, row => {
      const icon = row.querySelector('.astryx-icon');
      const rowStyle = getComputedStyle(row);
      const iconStyle = getComputedStyle(icon);
      const colorToken = ['--color-icon-success', '--color-icon-warning',
        '--color-icon-error', '--color-accent'][Array.from(stack.children).indexOf(row)];
      const probe = document.createElement('span');
      probe.style.color = 'var(' + colorToken + ')';
      row.append(probe);
      const expectedColor = getComputedStyle(probe).color;
      probe.remove();
      return [row.textContent.trim(), rowStyle.flexDirection, rowStyle.gap,
        rowStyle.alignItems, icon.dataset.size, iconStyle.width, iconStyle.height,
        icon.getAttribute('aria-hidden'), icon.hasAttribute('aria-label'),
        iconStyle.color === expectedColor];
    })];
  })()`), ['column', '12px', ...[
    'Deployed successfully', 'Build has warnings', 'Pipeline failed', 'New version available',
  ].map(label => [label, 'row', '8px', 'center', 'sm', '16px', '16px', 'true', false, true])]);
  assert.deepEqual(exceptions, []);
  console.log('Icon: rem-scaled wrapper and SVG dimensions; named example glyph counts');
});
