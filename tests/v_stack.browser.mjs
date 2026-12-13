import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8117'});
  await waitFor('!!document.getElementById("v-stack-gap-6")');
  for (const dir of ['ltr', 'rtl']) {
    const rows = await evaluate(`['basic','gap-2','gap-4','gap-6'].map(id => {
      const root = document.getElementById('v-stack-'+id);
      root.dir = '${dir}';
      const style = getComputedStyle(root);
      const children = [...root.children];
      const boxes = children.map(el => el.getBoundingClientRect());
      return [style.display, style.flexDirection, style.rowGap,
        children.map(el => el.textContent.trim()),
        boxes.every((box,i) => !i || Math.abs(box.top-boxes[i-1].bottom-parseFloat(style.rowGap)) < 1/64)];
    })`);
    assert.deepEqual(rows[0], ['flex', 'column', '12px', ['Weekly Report', 'VStack arranges its children in a vertical column.', 'The gap prop controls the spacing between each item.'], true]);
    for (const [index, gap] of ['8px','16px','24px'].entries()) {
      assert.deepEqual(rows[index+1], ['flex','column',gap,['Step 1','Step 2','Step 3'],true]);
    }
    const compositions = await evaluate(`['playground','with-items'].map(id => {
      const root = document.getElementById('v-stack-'+id);
      root.dir = '${dir}';
      const style = getComputedStyle(root);
      const children = [...root.children];
      const boxes = children.map(el => el.getBoundingClientRect());
      return {
        layout: [style.display, style.flexDirection, style.rowGap],
        labels: children.map(el => el.textContent.trim()),
        isSpaced: boxes.every((box, i) => !i || Math.abs(box.top - boxes[i-1].bottom - parseFloat(style.rowGap)) < 1/64),
        isExpectedChild: children.every(el => {
          if (id !== 'playground') return el.classList.contains('astryx-item');
          const card = getComputedStyle(el);
          return el.classList.contains('astryx-card') && ['Top','Right','Bottom','Left'].every(edge =>
            Math.abs(parseFloat(card['padding'+edge]) + parseFloat(card['border'+edge+'Width']) - 12) < 1/64);
        }),
      };
    })`);
    for (const [index, labels] of [['Item 1', 'Item 2', 'Item 3'], ['Item 1', 'Item 2']].entries()) {
      assert.deepEqual(compositions[index], {
        layout: ['flex', 'column', '8px'], labels, isSpaced: true, isExpectedChild: true,
      });
    }
  }
  assert.deepEqual(await evaluate(`[...document.querySelector('#v-stack-basic').children].map(el => el.tagName)`), ['H5', 'P', 'P']);
  assert.deepEqual(await evaluate(`['v-stack-basic', 'v-stack-gap-showcase'].map(id =>
    document.getElementById(id).previousElementSibling.textContent)`), ['VStack — Basic', 'V Stack']);
  assert.deepEqual(await evaluate(`[...document.querySelector('#v-stack-gap-showcase').children].map(el =>
    [el.firstElementChild.textContent, el.lastElementChild.id])`), [
    ['gap=2', 'v-stack-gap-2'], ['gap=4', 'v-stack-gap-4'], ['gap=6', 'v-stack-gap-6'],
  ]);

  assert.deepEqual(await evaluate(`[...document.querySelector('#v-stack-basic').children].map(el => {
    const style = getComputedStyle(el);
    return [style.marginTop, style.marginBottom];
  })`), [['0px', '0px'], ['0px', '0px'], ['0px', '0px']]);
  assert.deepEqual(await evaluate(`(() => {
    const root = document.getElementById('v-stack-gap-showcase');
    const style = getComputedStyle(root);
    return [style.display, style.flexDirection, style.columnGap,
      [...root.children].map(column => {
        const caption = column.firstElementChild;
        const stack = column.lastElementChild;
        return [getComputedStyle(column).rowGap,
          Math.abs(stack.getBoundingClientRect().top - caption.getBoundingClientRect().bottom - 8) < 1/64,
          caption.classList.contains('astryx-text'),
          [...stack.children].every(el => el.classList.contains('astryx-badge'))];
      })];
  })()`), ['flex', 'row', '40px', Array.from({length: 3}, () => ['8px', true, true, true])]);

  await waitFor(`document.getElementById('v-stack-native-root')?.dataset.rootMounted === 'true'`);
  await evaluate(`document.getElementById('v-stack-layout-checks').open = true`);
  const native = await evaluate(`(() => {
    const root = document.getElementById('v-stack-native-root');
    const style = getComputedStyle(root);
    const children = [...root.children];
    // Engines can serialize flex-end as flow-end. Check the used position instead.
    const insets = ['ltr', 'rtl'].map(dir => {
      root.dir = dir;
      const padding = [style.paddingTop, style.paddingRight, style.paddingBottom, style.paddingLeft];
      const box = root.getBoundingClientRect();
      const end = dir === 'ltr'
        ? box.right - parseFloat(style.borderRightWidth) - parseFloat(style.paddingRight)
        : box.left + parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft);
      const isAtInlineEnd = children.every(child => {
        const childBox = child.getBoundingClientRect();
        return Math.abs((dir === 'ltr' ? childBox.right : childBox.left) - end) < 1/64;
      });
      return {padding, isAtInlineEnd};
    });
    const probe = document.createElement('div');
    probe.style.height = 'calc(40px + 40px)';
    const result = {
      tag: root.tagName, parent: root.parentElement.id, label: root.getAttribute('aria-label'),
      children: children.map(el => el.tagName),
      layout: [style.justifyContent, style.flexWrap, style.overflow],
      theme: [root.classList.contains('astryx-stack'), root.classList.contains('v-stack-caller'),
        root.dataset.direction, root.dataset.gap, root.dataset.wrap],
      insets, gaps: [style.rowGap, style.columnGap],
      sizing: [root.style.width, root.style.height === probe.style.height,
        style.maxWidth, style.minHeight, style.width, style.height],
      hasExtraSemantics: root.hasAttribute('role') || root.hasAttribute('tabindex'),
    };
    const callerStyle = document.createElement('style');
    callerStyle.textContent = '.v-stack-caller[data-direction="vertical"][data-gap="1.5"][data-wrap="nowrap"] { row-gap: 10px; }';
    document.head.append(callerStyle);
    result.customGap = style.rowGap;
    const originalStyle = root.getAttribute('style');
    root.style.rowGap = '13px';
    result.inlineGap = style.rowGap;
    root.setAttribute('style', originalStyle);
    callerStyle.remove();
    return result;
  })()`);
  assert.deepEqual(native, {
    tag: 'NAV', parent: 'v-stack-layout-checks', label: 'VStack example pages', children: ['A', 'A'],
    layout: ['space-between', 'nowrap', 'visible'],
    theme: [true, true, 'vertical', '1.5', 'nowrap'],
    insets: [
      {padding: ['16px', '8px', '2px', '0px'], isAtInlineEnd: true},
      {padding: ['16px', '0px', '2px', '8px'], isAtInlineEnd: true},
    ],
    gaps: ['6px', '6px'], sizing: ['160px', true, '144px', '90px', '144px', '90px'],
    hasExtraSemantics: false, customGap: '10px', inlineGap: '13px',
  });

  for (const dir of ['ltr', 'rtl']) {
    const wrap = await evaluate(`[...document.querySelectorAll('[data-wrap-case]')].map(root => {
      root.dir = '${dir}';
      const boxes = [...root.children].map(el => el.getBoundingClientRect());
      const [first, second, third] = boxes;
      return [getComputedStyle(root).flexWrap, root.getAttribute('data-wrap'),
        boxes.map(box => box.top - first.top),
        Math.sign(second.left - first.left), Math.sign(third.left - second.left),
        first.width === root.clientWidth];
    })`);
    const inline = dir === 'ltr' ? 1 : -1;
    assert.deepEqual(wrap, [
      ['nowrap', null, [0, 36, 72], 0, 0, true],
      ['wrap', 'wrap', [0, 0, 0], inline, inline, false],
      ['wrap-reverse', 'wrap-reverse', [0, 0, 0], -inline, -inline, false],
    ]);
  }

  const scroll = await evaluate(`(() => {
    const fixed = document.getElementById('v-stack-static');
    const fill = document.getElementById('v-stack-fill');
    const root = document.getElementById('v-stack-overflow');
    const frame = document.getElementById('v-stack-scroll-frame');
    frame.dir = 'ltr';
    root.scrollTop = 60;
    const fixedBox = fixed.getBoundingClientRect();
    const frameBox = frame.getBoundingClientRect();
    const fixedAtEnd = Math.abs(fixedBox.right - frameBox.right) < 1/64 && fixedBox.width < frameBox.width;
    return [fixed.offsetHeight, fixedAtEnd,
      fill.offsetHeight, getComputedStyle(fill).minHeight, fill.scrollHeight === fill.clientHeight,
      getComputedStyle(root).overflow, root.clientHeight, root.scrollHeight, root.scrollTop];
  })()`);
  assert.deepEqual(scroll, [24, true, 56, '0px', true, 'auto', 56, 180, 60]);

  await evaluate(`document.querySelector('#v-stack-native-root > a').focus()`);
  assert.equal(await evaluate('document.activeElement.textContent'), 'Gap examples');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`location.hash === '#v-stack-gap-showcase' && document.getElementById('v-stack-native-root').dataset.clicks === '1'`);
  console.log('VStack: named templates, LTR/RTL layout, wrapping, flex scrolling, native root and keyboard activation passed');
});
