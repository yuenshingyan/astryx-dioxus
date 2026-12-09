import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral geometry assertions, not pinned-appearance/screenshot evidence.
await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8116'});
  await waitFor('!!document.getElementById("h-stack-main-evenly-conflict")');
  await evaluate('document.getElementById("h-stack-layout-probes").open = true');
  const near = (actual, expected, label) => {
    assert.ok(Math.abs(actual - expected) < 0.1, `${label}: ${actual} != ${expected}`);
  };
  // Compare computed values in the same engine: flex-start/flex-end may
  // serialize as flow-start/flow-end. Geometry below remains independently fixed.
  const referenceAlignment = (property, value, dir) => evaluate(`(() => {
    const ref = document.createElement('div');
    ref.dir = ${JSON.stringify(dir)};
    ref.style.display = 'flex';
    ref.style.flexDirection = 'row';
    ref.style[${JSON.stringify(property)}] = ${JSON.stringify(value)};
    document.body.append(ref);
    const result = getComputedStyle(ref)[${JSON.stringify(property)}];
    ref.remove();
    return result;
  })()`);
  for (const dir of ['ltr', 'rtl']) {
    for (const [name, first, step, css] of [
      ['start', 0, 20, 'flex-start'],
      ['center', 90, 20, 'center'],
      ['end', 180, 20, 'flex-end'],
      ['between', 0, 110, 'space-between'],
      ['around', 30, 80, 'space-around'],
      ['evenly', 45, 65, 'space-evenly'],
    ]) {
      const expectedJustify = await referenceAlignment('justifyContent', css, dir);
      for (const mode of ['explicit', 'alias', 'conflict']) {
        const label = `${dir} main ${name} ${mode}`;
        const actual = await evaluate(`(() => {
          const root = document.getElementById('h-stack-main-${name}-${mode}');
          root.dir = '${dir}';
          const box = root.getBoundingClientRect();
          const style = getComputedStyle(root);
          return {direction: style.flexDirection, justify: style.justifyContent,
            children: [...root.children].map(child => {
              const rect = child.getBoundingClientRect();
              return [root.dir === 'rtl' ? box.right - rect.right : rect.left - box.left,
                rect.top - box.top, rect.height];
            })};
        })()`);
        assert.equal(actual.direction, 'row', label);
        assert.equal(actual.justify, expectedJustify, `${label} pinned declaration`);
        actual.children.forEach(([offset, top, height], index) => {
          near(offset, first + step * index, label);
          near(top, 0, `${label} same row`);
          near(height, 60, `${label} default stretch`);
        });
      }
    }
    for (const [name, top, height, css] of [
      ['default', 0, 60, 'normal'],
      ['start', 0, 10, 'flex-start'],
      ['center', 25, 10, 'center'],
      ['end', 50, 10, 'flex-end'],
      ['stretch', 0, 60, 'stretch'],
    ]) {
      const expectedAlign = await referenceAlignment('alignItems', css, dir);
      for (const mode of ['explicit', 'alias', 'conflict']) {
        const label = `${dir} cross ${name} ${mode}`;
        const actual = await evaluate(`(() => {
          const root = document.getElementById('h-stack-cross-${name}-${mode}');
          root.dir = '${dir}';
          const box = root.getBoundingClientRect();
          return {align: getComputedStyle(root).alignItems,
            children: [...root.children].map(child => {
              const rect = child.getBoundingClientRect();
              return [rect.top - box.top, rect.height];
            })};
        })()`);
        assert.equal(actual.align, expectedAlign, `${label} pinned declaration`);
        actual.children.forEach(([actualTop, actualHeight]) => {
          near(actualTop, top, label);
          near(actualHeight, height, label);
        });
      }
    }
    // Use the existing Rust-rendered flow fixtures; do not simulate component props
    // by editing their classes or inline layout declarations in the browser.
    const flow = await evaluate(`['default', 'nowrap', 'wrap', 'wrap-reverse', 'scroll'].map(mode => {
      const root = document.getElementById('h-stack-flow-' + mode);
      root.dir = '${dir}';
      root.scrollLeft = 0;
      const style = getComputedStyle(root);
      const boxes = [...root.children].map(child => child.getBoundingClientRect());
      root.scrollLeft = ${dir === 'rtl' ? '-12' : '12'};
      return [style.flexDirection, style.flexWrap, style.overflowX,
        Math.sign(boxes[2].top - boxes[0].top),
        ${dir === 'rtl' ? 'boxes[1].left < boxes[0].left' : 'boxes[1].left > boxes[0].left'},
        Math.abs(root.scrollLeft) > 0];
    })`);
    assert.deepEqual(flow, [
      ['row', 'nowrap', 'visible', 0, true, false],
      ['row', 'nowrap', 'visible', 0, true, false],
      ['row', 'wrap', 'visible', 1, true, false],
      ['row', 'wrap-reverse', 'visible', -1, true, false],
      ['row', 'nowrap', 'auto', 0, true, true],
    ], `${dir} wrap and real scrolling`);
  }
  console.log('HStack closure: LTR/RTL row, all alignment spellings and precedence, default stretch, wrapping and scrolling passed');
});
