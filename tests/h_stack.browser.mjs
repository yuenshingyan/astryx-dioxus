import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8116'});
  await waitFor('!!document.getElementById("h-stack-between")');
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#h-stack-examples > h3')]
    .slice(0, 3).map(heading => heading.textContent)`), ['HStack — Basic', 'HStack', 'Source example']);
  for (const dir of ['ltr','rtl']) {
    const rows = await evaluate(`['basic','start','center','between','source-example'].map(id => {
      const root = document.getElementById('h-stack-'+id);
      root.dir = '${dir}';
      const s = getComputedStyle(root);
      const children = [...root.children];
      const positions = children.map(el => el.getBoundingClientRect().left);
      return [s.display,s.flexDirection,s.justifyContent,s.alignItems,s.columnGap,
        children.map(el => el.textContent.trim()),positions.every((x,i) => !i || (${dir === 'rtl' ? 'x < positions[i-1]' : 'x > positions[i-1]'}))];
    })`);
    assert.deepEqual(rows, [
      ['flex','row','normal','center','8px',['React','TypeScript','Node.js'],true],
      ['flex','row','normal','normal','8px',['React','TypeScript','Node.js'],true],
      ['flex','row','center','normal','16px',['Design','Engineering','Product'],true],
      ['flex','row','space-between','normal','8px',['Start','Middle','End'],true],
      ['flex','row','normal','normal','8px',['Item 1','Item 2'],true],
    ]);
    const source = await evaluate(`(() => {
      const root = document.getElementById('h-stack-source-example');
      const children = [...root.children];
      const [first, second] = children.map(child => child.getBoundingClientRect());
      return {
        gap: root.getAttribute('data-gap'),
        children: children.map(child => [child.tagName, child.textContent]),
        measuredGap: Math.max(first.left, second.left) - Math.min(first.right, second.right),
        sameLine: Math.abs(first.top - second.top) < 0.1,
      };
    })()`);
    assert.equal(source.gap, '2', `source ${dir} explicit gap`);
    assert.deepEqual(source.children, [['SPAN', 'Item 1'], ['SPAN', 'Item 2']]);
    assert.ok(source.sameLine, `source ${dir} sibling items share a row`);
    assert.ok(Math.abs(source.measuredGap - 8) < 0.1,
      `source ${dir} measured gap: ${source.measuredGap}`);
    const gaps = await evaluate(`(() => {
      const [first, second, third] = [...document.querySelectorAll('#h-stack-basic > *')]
        .map(child => child.getBoundingClientRect());
      return [[first, second], [second, third]].map(([a, b]) =>
        Math.max(a.left, b.left) - Math.min(a.right, b.right));
    })()`);
    for (const gap of gaps) assert.ok(Math.abs(gap - 8) < 0.1, `Basic ${dir} gap: ${gap}`);
    const centers = await evaluate(`(() => {
      const root = document.getElementById('h-stack-basic');
      const box = root.getBoundingClientRect();
      return [...root.children].map(child => {
        const rect = child.getBoundingClientRect();
        return (rect.top + rect.bottom - box.top - box.bottom) / 2;
      });
    })()`);
    for (const offset of centers) {
      assert.ok(Math.abs(offset) < 0.1, `Basic ${dir} vertical center offset: ${offset}`);
    }
  }
  const frame = await evaluate(`(() => {
    const root = document.getElementById('h-stack-showcase');
    const layout = el => {
      const s = getComputedStyle(el);
      return [s.display, s.flexDirection, s.rowGap];
    };
    return {
      outer: [...layout(root), root.style.width, getComputedStyle(root).maxWidth],
      groups: [...root.children].map(group => [
        ...layout(group), group.children.length,
        group.firstElementChild.textContent.trim(), group.lastElementChild.id,
      ]),
    };
  })()`);
  assert.deepEqual(frame, {
    outer: ['flex', 'column', '24px', '100%', '400px'],
    groups: [
      ['flex', 'column', '8px', 2, 'HAlign: start', 'h-stack-start'],
      ['flex', 'column', '8px', 2, 'HAlign: center', 'h-stack-center'],
      ['flex', 'column', '8px', 2, 'HAlign: between', 'h-stack-between'],
    ],
  });

  await evaluate(`document.getElementById('h-stack-layout-probes').open = true`);
  // Each numeric step is supplied by the closed Rust SpacingStep API, not a
  // string-valued spacing prop. Verify resolved tokens in the actual cascade.
  for (const dir of ['ltr', 'rtl']) {
    for (const [index, pixels] of [0, 2, 4, 6, 8, 12, 16, 20, 24, 32, 40].entries()) {
      for (let prop = 0; prop < 8; prop++) {
        const actual = await evaluate(`(() => {
          const root = document.getElementById('h-stack-spacing-${index}-${prop}');
          root.dir = '${dir}';
          const s = getComputedStyle(root);
          return [s.columnGap, s.paddingInlineStart, s.paddingInlineEnd,
            s.paddingBlockStart, s.paddingBlockEnd];
        })()`);
        const padding = [40, 40, 40, 40];
        for (const edge of [[], [0, 1, 2, 3], [0, 1], [0], [1], [2, 3], [2], [3]][prop]) {
          padding[edge] = pixels;
        }
        assert.deepEqual(actual, [prop === 0 ? `${pixels}px` : 'normal',
          ...padding.map(value => `${value}px`)], `${dir} spacing step ${index}, prop ${prop}`);
      }
    }
    const padding = await evaluate(`(() => {
      const root = document.getElementById('h-stack-padding');
      root.dir = '${dir}';
      const s = getComputedStyle(root);
      return [s.paddingInlineStart, s.paddingInlineEnd, s.paddingBlockStart, s.paddingBlockEnd,
        s.paddingLeft, s.paddingRight];
    })()`);
    assert.deepEqual(padding, ['0px', '6px', '16px', '2px',
      ...(dir === 'ltr' ? ['0px', '6px'] : ['6px', '0px'])]);
  }

  // The source snippet's gap=2 is example data, not an HStack default.
  assert.deepEqual(await evaluate(`(() => {
    const root = document.getElementById('h-stack-flow-default');
    const [first, second] = [...root.children].map(child => child.getBoundingClientRect());
    return [root.hasAttribute('data-gap'), root.style.getPropertyValue('--_stack-gap'),
      getComputedStyle(root).columnGap,
      Math.max(first.left, second.left) - Math.min(first.right, second.right)];
  })()`), [false, '', 'normal', 0]);

  const flow = await evaluate(`['default', 'nowrap', 'wrap', 'wrap-reverse', 'scroll'].map(mode => {
    const root = document.getElementById('h-stack-flow-' + mode);
    root.dir = 'ltr';
    const s = getComputedStyle(root);
    const top = [...root.children].map(child => child.getBoundingClientRect().top);
    root.scrollLeft = 12;
    return [s.flexWrap, s.overflowX, Math.sign(top[2] - top[0]), root.scrollLeft > 0];
  })`);
  assert.deepEqual(flow, [
    ['nowrap', 'visible', 0, false],
    ['nowrap', 'visible', 0, false],
    ['wrap', 'visible', 1, false],
    ['wrap-reverse', 'visible', -1, false],
    ['nowrap', 'auto', 0, true],
  ]);

  const fill = await evaluate(`(() => {
    const root = document.getElementById('h-stack-fill');
    const {width, height, maxWidth, minHeight} = root.style;
    const box = element => {
      const rect = element.getBoundingClientRect();
      return [rect.width, rect.height];
    };
    return {dimensions: [width, height, maxWidth, minHeight], boxes: [root, ...root.children].map(box)};
  })()`);
  assert.deepEqual(fill, {
    dimensions: ['240px', '32px', '200px', '40px'],
    boxes: [[200, 40], [48, 40], [144, 40]],
  });

  await waitFor(`document.getElementById('h-stack-native-root')?.dataset.rootMounted === 'true'`);
  assert.deepEqual(await evaluate(`(() => {
    const root = document.getElementById('h-stack-native-root');
    return [root.tagName, root.parentElement.id, root.getAttribute('aria-label'),
      root.hasAttribute('role'), root.hasAttribute('tabindex'),
      [...root.children].map(child => [child.tagName, child.id])];
  })()`), ['NAV', 'h-stack-examples', 'Example pages', false, false, [
    ['A', 'h-stack-overview'], ['A', 'h-stack-patterns'],
  ]]);
  await evaluate(`document.getElementById('h-stack-overview').focus()`);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  }
  assert.equal(await evaluate('document.activeElement.id'), 'h-stack-patterns');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`location.hash === '#h-stack-showcase' && document.getElementById('h-stack-native-root').dataset.clicks === '1'`);
  console.log('HStack: examples, RTL order and padding, wrapping, scrolling, dimensions, fill, and native root activation passed');
});
