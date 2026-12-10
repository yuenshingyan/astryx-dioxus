import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8127'});
  const panel = `document.getElementById('layout-panel-scroll')`;
  await waitFor(`${panel}?.getAttribute('role') === 'group'`);
  assert.deepEqual(await evaluate(`(() => {
    const node = ${panel};
    node.scrollTop = 30;
    return [node.scrollTop, node.offsetWidth, node.getAttribute('aria-label'), node.hasAttribute('tabindex')];
  })()`), [30, 140, 'Scrollable panel example', false]);
  async function ax(id) {
    const {root} = await send('DOM.getDocument');
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: `#${id}`});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return [node.role?.value, node.name?.value];
  }
  assert.deepEqual(await ax('layout-panel-scroll'), ['group', 'Scrollable panel example']);
  assert.deepEqual(await ax('layout-panel-divider'), ['complementary', 'Inspector']);
  const translated = `document.getElementById('layout-panel-translated')`;
  const explicit = `document.getElementById('layout-panel-explicit-scroll-label')`;
  await waitFor(`${translated}?.getAttribute('aria-label') === 'Content' && ${explicit}?.getAttribute('role') === 'group'`);
  assert.deepEqual(await ax('layout-panel-translated'), ['group', 'Content']);
  await evaluate(`document.getElementById('layout-panel-switch-locale').click()`);
  await waitFor(`${translated}.getAttribute('aria-label') === 'Contenu'`);
  assert.deepEqual(await ax('layout-panel-translated'), ['group', 'Contenu']);
  assert.deepEqual(await ax('layout-panel-explicit-scroll-label'), ['group', 'Content']);
  await evaluate(`document.getElementById('layout-panel-toggle-width').click()`);
  await waitFor(`${panel}.offsetWidth === 0 && !${panel}.hasAttribute('role')`);
  assert.deepEqual(await evaluate(`(() => {
    const node = ${panel}, css = getComputedStyle(node);
    return [css.overflow, css.paddingInlineStart, css.paddingInlineEnd, node.getAttribute('aria-label')];
  })()`), ['clip', '0px', '0px', null]);
  const divided = `document.getElementById('layout-panel-divider')`;
  await waitFor(`${divided}?.classList.contains('astryx-layout-panel--zero-width')`);
  assert.deepEqual(await evaluate(`(() => {
    const node = ${divided}, css = getComputedStyle(node);
    return [node.getBoundingClientRect().width, css.borderInlineStartWidth, css.borderInlineEndWidth,
      css.paddingInlineStart, css.paddingInlineEnd, css.overflow, node.hasAttribute('inert')];
  })()`), [0, '0px', '0px', '0px', '0px', 'clip', false], 'numeric zero with a requested divider');
  assert.deepEqual(await ax('layout-panel-divider'), ['complementary', 'Inspector']);
  await evaluate(`document.getElementById('layout-panel-toggle-width').click()`);
  await waitFor(`${panel}.getAttribute('role') === 'group'`);
  await waitFor(`${divided}.offsetWidth === 160`);

  assert.deepEqual(await evaluate(`['gap', 'divider', 'explicit', 'bleed'].map(part => {
    const node = document.getElementById('layout-panel-' + part);
    const css = getComputedStyle(node);
    return [css.overflowX, css.overflowY, node.hasAttribute('data-astryx-panel-scroll')];
  })`), Array.from({length: 4}, () => ['clip', 'clip', false]),
  'is_scrollable=false clips both axes without registering scroll measurement');

  for (const dir of ['ltr', 'rtl']) {
    const geometry = await evaluate(`(() => {
      document.getElementById('layout-panel-geometry').dir = '${dir}';
      const neighbor = document.getElementById('layout-panel-neighbor');
      const middle = neighbor.parentElement.parentElement;
      const rowWidth = middle.getBoundingClientRect().width;
      const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
      const read = (part) => {
        const node = document.getElementById('layout-panel-' + part);
        const box = node.getBoundingClientRect(), css = getComputedStyle(node);
        const bleed = node.firstElementChild.getBoundingClientRect();
        return {
          width: box.width,
          inset: [css.paddingInlineStart, css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd].map(v => parseFloat(v) / rem),
          margins: [css.marginInlineStart, css.marginInlineEnd].map(v => parseFloat(v) / rem),
          physicalBorder: [css.borderLeftWidth, css.borderRightWidth],
          dividerPaint: css.borderInlineStartStyle === 'solid' && css.borderInlineStartColor === getComputedStyle(neighbor).color,
          bleedAligned: Math.abs(bleed.left - box.left - parseFloat(css.borderLeftWidth)) < 0.1 &&
            Math.abs(box.right - bleed.right - parseFloat(css.borderRightWidth)) < 0.1,
        };
      };
      const gap = document.getElementById('layout-panel-gap').getBoundingClientRect();
      const content = neighbor.getBoundingClientRect();
      return {
        rowWidth,
        overlap: ('${dir}' === 'ltr' ? gap.right - content.left : content.right - gap.left) / rem,
        panels: ['gap', 'divider', 'explicit', 'bleed'].map(read),
      };
    })()`);
    // The first row is narrower than its fixed-width panels, even after the shared inset.
    assert.ok(geometry.rowWidth < 112 + 160, `${dir}: panels are under flex pressure`);
    assert.equal(geometry.overlap, 0.5, `${dir}: the start panel overlaps the adjacent content by one inner inset`);
    assert.deepEqual(geometry.panels, [
      {width: 112, inset: [1.5, 0.5, 0.5, 1.5], margins: [0, -0.5], physicalBorder: ['0px', '0px'], dividerPaint: false, bleedAligned: true},
      {width: 160, inset: [0.5, 1.5, 0.5, 1.5], margins: [0, 0], physicalBorder: dir === 'ltr' ? ['1px', '0px'] : ['0px', '1px'], dividerPaint: true, bleedAligned: true},
      {width: 112, inset: [0.375, 0.375, 0.375, 0.375], margins: [0, 0], physicalBorder: ['0px', '0px'], dividerPaint: false, bleedAligned: true},
      {width: 112, inset: [0, 0, 0, 0], margins: [0, 0], physicalBorder: ['0px', '0px'], dividerPaint: false, bleedAligned: true},
    ], `${dir}: automatic and explicit insets, divider, and child bleed`);
  }
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#layout-panel-examples > h3')]
    .slice(0, 2).map(heading => heading.textContent)`), ['LayoutPanel — Navigation', 'LayoutPanel']);
  assert.deepEqual(await evaluate(`['navigation','showcase'].map(example => {
    const node = document.getElementById('layout-panel-' + example);
    const layout = node.closest('.astryx-layout');
    const css = getComputedStyle(node);
    const ltrBorders = [css.borderLeftWidth, css.borderRightWidth];
    node.dir = 'rtl';
    node.style.setProperty('--layout-padding-own-outer-x', '20px');
    node.style.setProperty('--layout-padding-inner-x', '8px');
    return {
      role: node.getAttribute('role'), width: node.offsetWidth,
      ltrBorders, rtlBorders: [css.borderLeftWidth, css.borderRightWidth],
      rtlPadding: [css.paddingRight, css.paddingLeft],
      rows: [...node.querySelectorAll('li')].map(item => item.textContent.trim()),
      current: node.querySelector('li[aria-current="page"]')?.textContent.trim(),
      hasContent: !!node.nextElementSibling?.querySelector('.astryx-layout-content'),
      hasHeader: !!layout.querySelector('.astryx-layout-header'),
      hasFooter: !!layout.querySelector('.astryx-layout-footer'),
    };
  })`), [
    {role: 'navigation', width: 140, ltrBorders: ['0px', '1px'], rtlBorders: ['1px', '0px'], rtlPadding: ['20px', '8px'],
      rows: ['Overview','Analytics','Settings'], current: 'Overview', hasContent: true, hasHeader: false, hasFooter: false},
    {role: 'navigation', width: 140, ltrBorders: ['0px', '1px'], rtlBorders: ['1px', '0px'], rtlPadding: ['20px', '8px'],
      rows: ['Overview','Analytics','Reports','Settings'], current: 'Overview', hasContent: true, hasHeader: true, hasFooter: true},
  ]);

  assert.deepEqual(await ax('layout-panel-showcase'), ['navigation', 'Dashboard navigation']);
  for (const width of [400, 220]) {
    assert.deepEqual(await evaluate(`(() => {
      const panel = document.getElementById('layout-panel-showcase');
      const layout = panel.closest('.astryx-layout');
      const previous = layout.style.width;
      layout.style.width = '${width}px';
      const inner = layout.querySelector('.astryx-layout__inner');
      const header = inner.querySelector('.astryx-layout-header');
      const footer = inner.querySelector('.astryx-layout-footer');
      const content = inner.querySelector('.astryx-layout-content');
      const middle = inner.querySelector('.astryx-layout__middle');
      const box = node => node.getBoundingClientRect();
      const result = {
        fill: layout.dataset.height,
        slotOrder: [...inner.children].map(node =>
          node === header ? 'header' : node === middle ? 'middle' : node === footer ? 'footer' : 'unexpected'),
        panelCount: layout.querySelectorAll('.astryx-layout-panel').length,
        fixedWidth: box(panel).width,
        besideContent: box(content).left >= box(panel).right - 0.1,
        sameRow: Math.abs(box(panel).top - box(middle).top) < 0.1,
        headerAbove: box(header).bottom <= box(middle).top + 0.1,
        footerBelow: box(footer).top >= box(middle).bottom - 0.1,
        frameSpans: [header, footer].every(node =>
          Math.abs(box(node).left - box(middle).left) < 0.1 &&
          Math.abs(box(node).right - box(middle).right) < 0.1),
        mutedCards: [header, content, footer].map(node =>
          node.querySelectorAll('.astryx-card[data-variant="muted"]').length),
        dividers: [header, panel, footer].map(node =>
          node === panel ? node.classList.contains('astryx-layout-panel--divider') :
            node.getAttribute('data-divider') === 'true'),
      };
      layout.style.width = previous;
      return result;
    })()`), {
      fill: 'fill', slotOrder: ['header', 'middle', 'footer'], panelCount: 1,
      fixedWidth: 140, besideContent: true, sameRow: true,
      headerAbove: true, footerBelow: true, frameSpans: true,
      mutedCards: [1, 1, 1], dividers: [true, true, true],
    }, `LayoutPanelShowcase retains the pinned sidebar/content/header/footer arrangement at width ${width}`);
  }

  assert.deepEqual(await ax('layout-panel-navigation'), ['navigation', 'Example navigation']);
  for (const width of [400, 220]) {
    assert.deepEqual(await evaluate(`(() => {
      const panel = document.getElementById('layout-panel-navigation');
      const layout = panel.closest('.astryx-layout');
      const previous = layout.style.width;
      layout.style.width = '${width}px';
      const panelBox = panel.getBoundingClientRect();
      const contentBox = panel.nextElementSibling.getBoundingClientRect();
      const result = {
        width: panelBox.width,
        beside: contentBox.left >= panelBox.right - 0.1,
        sameRow: Math.abs(contentBox.top - panelBox.top) < 0.1,
        hasList: panel.querySelectorAll('ul > li').length === 3,
      };
      layout.style.width = previous;
      return result;
    })()`), {width: 140, beside: true, sameRow: true, hasList: true},
    `Navigation remains fixed-width beside content at layout width ${width}`);
  }

  const key = async (name, code) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: name, code: name, windowsVirtualKeyCode: code});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: name, code: name, windowsVirtualKeyCode: code});
  };
  for (const [id, name, orientation, initial, keyName, keyCode, collapseId] of [
    ['layout-panel-resizable', 'Resize sidebar panel', 'vertical', 150, 'ArrowRight', 39, 'layout-panel-collapse-sidebar'],
    ['layout-panel-region-width', 'Resize detail panel', 'horizontal', 120, 'ArrowDown', 40, 'layout-panel-collapse-detail'],
  ]) {
    const pane = `document.getElementById('${id}')`;
    const action = `${pane}.querySelector('button')`;
    const handle = `document.querySelector('[role="separator"][aria-label="${name}"]')`;
    await waitFor(`${pane}?.offsetWidth === ${initial} && !!${handle}`);
    assert.deepEqual(await evaluate(`(() => {
      const css = getComputedStyle(${pane});
      return [${handle}.getAttribute('aria-orientation'), ${handle}.hasAttribute('data-divider'),
        css.borderInlineStartWidth, css.borderInlineEndWidth];
    })()`), [orientation, true, '0px', '0px'], 'only the handle draws a line');
    await evaluate(`${handle}.focus()`);
    await key(keyName, keyCode);
    await waitFor(`${pane}.offsetWidth === ${initial + 10}`);
    await evaluate(`${action}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${action}`));
    // A programmatic click leaves focus inside the panel until the collapse.
    await evaluate(`document.getElementById('${collapseId}').click()`);
    await waitFor(`${pane}.offsetWidth === 0 && ${pane}.inert`);
    assert.ok(await evaluate(`document.activeElement === ${handle}`), `${name}: focus transfers before the panel becomes inert`);
    await evaluate(`${action}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${handle}`), `${name}: an inert panel cannot take focus back`);
    await key('Enter', 13);
    await waitFor(`${pane}.offsetWidth === ${initial + 10} && !${pane}.inert`);
    await evaluate(`${action}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${action}`), `${name}: panel action can receive focus again`);
  }
  assert.deepEqual(exceptions, []);
  console.log('LayoutPanel: arrangements, LTR/RTL geometry, AX naming, fixed and reactive width, and collapse focus handoff passed');
});
