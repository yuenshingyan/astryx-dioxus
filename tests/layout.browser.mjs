import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8128'});
  await waitFor(`document.getElementById('layout-test-content')?.getAttribute('role') === 'group'`);
  // SSR checks the public prop-to-token mapping; resolve every token here on
  // the existing composed regions, without adding a second layout implementation.
  for (const [token, pixels] of [['0', 0], ['0-5', 2], ['1', 4], ['1-5', 6],
    ['2', 8], ['3', 12], ['4', 16], ['5', 20], ['6', 24], ['8', 32], ['10', 40]]) {
    const result = await evaluate(`(() => {
      const layout = document.getElementById('layout-slot-changes');
      const inner = layout.firstElementChild;
      const original = inner.getAttribute('style');
      try {
        for (const axis of ['x', 'y']) inner.style.setProperty('--layout-padding-own-outer-' + axis, 'var(--spacing-${token})');
        const header = getComputedStyle(layout.querySelector('.astryx-layout-header__inner'));
        const footer = getComputedStyle(layout.querySelector('.astryx-layout-footer__inner'));
        const panel = getComputedStyle(layout.querySelector('.astryx-layout-panel'));
        const content = getComputedStyle(layout.querySelector('.astryx-layout-content'));
        return {
          outer: [header.paddingInlineStart, header.paddingInlineEnd, header.paddingBlockStart,
            footer.paddingInlineStart, footer.paddingInlineEnd, footer.paddingBlockEnd,
            panel.paddingInlineStart],
          inner: [header.paddingBlockEnd, footer.paddingBlockStart, panel.paddingInlineEnd,
            content.paddingBlockStart, content.paddingBlockEnd],
        };
      } finally { inner.setAttribute('style', original); }
    })()`);
    assert.deepEqual(result.outer, Array(7).fill(`${pixels}px`), `spacing-${token}: own outer edges`);
    assert.deepEqual(result.inner, Array(5).fill('16px'), `spacing-${token}: inner gaps stay independent`);
  }
  assert.deepEqual(await evaluate(`(() => {
    const root = document.getElementById('layout-slot-changes');
    const panel = document.getElementById('layout-test-panel');
    const content = document.getElementById('layout-test-content');
    const box = root.getBoundingClientRect();
    content.scrollTop = 30;
    content.dataset.beforeToggle = 'true';
    const css = getComputedStyle(content);
    return [panel.getBoundingClientRect().left - box.left, box.right - content.getBoundingClientRect().right,
      css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd, content.scrollTop];
  })()`), [120, 0, '128px', '16px', '16px', 30]);
  await evaluate(`document.getElementById('layout-toggle-panel').click()`);
  await waitFor(`!document.getElementById('layout-test-panel') && document.getElementById('layout-test-content').classList.contains('astryx-layout-content--open-start')`);
  assert.deepEqual(await evaluate(`(() => {
    const content = document.getElementById('layout-test-content');
    const css = getComputedStyle(content);
    const root = content.closest('.astryx-layout');
    const box = root.getBoundingClientRect();
    const scrollport = content.getBoundingClientRect();
    return [content.offsetWidth, css.paddingInlineStart, css.paddingInlineEnd,
      css.paddingBlockStart, css.paddingBlockEnd, scrollport.top - box.top,
      box.bottom - scrollport.bottom, content.dataset.beforeToggle];
  })()`), [600, '128px', '128px', '8px', '8px', 0, 0, 'true']);
  assert.deepEqual(await evaluate(`(() => {
    const layout = document.getElementById('layout-dual');
    layout.dir = 'rtl';
    const start = layout.querySelector('.astryx-layout-panel--start');
    const end = layout.querySelector('.astryx-layout-panel--end');
    return [getComputedStyle(start).borderLeftWidth, getComputedStyle(end).borderRightWidth,
      start.getBoundingClientRect().left > end.getBoundingClientRect().left];
  })()`), ['1px', '1px', true]);
  assert.equal(await evaluate(`['basic','content-only','width','dual','bleed','showcase','sidebar'].every(id => document.querySelector('#layout-' + id + ' .astryx-layout-content'))`), true);
  assert.deepEqual(await evaluate(`(() => {
    const root = document.getElementById('layout-arbitrary-content').getBoundingClientRect();
    const lane = document.getElementById('layout-arbitrary-lane').closest('.astryx-layout__middle').getBoundingClientRect();
    return [lane.left - root.left, root.right - lane.right, lane.width];
  })()`), [120, 120, 360], 'LayoutContent in a side panel must not uncap arbitrary main content');
  assert.deepEqual(await evaluate(`['layout-string-zero', 'layout-numeric-zero'].map(id => {
    const content = document.getElementById(id).querySelector('.astryx-layout-content');
    const css = getComputedStyle(content);
    return [content.offsetWidth, css.paddingInlineStart, css.paddingInlineEnd];
  })`), [[600, '300px', '300px'], [600, '300px', '300px']]);

  const heights = await evaluate(`['layout-fill-probe', 'layout-auto-probe'].map(id => {
    const layout = document.getElementById(id);
    const css = getComputedStyle(layout);
    const box = layout.getBoundingClientRect();
    const surface = layout.closest('.astryx-section').getBoundingClientRect();
    const content = layout.querySelector('.astryx-layout-content');
    const inner = getComputedStyle(layout.firstElementChild);
    return {
      margins: [css.marginInlineStart, css.marginInlineEnd, css.marginBlockStart, css.marginBlockEnd],
      offsets: [box.left - surface.left, surface.right - box.right, box.top - surface.top],
      publication: ['inline-start', 'inline-end', 'block-start', 'block-end'].map(edge =>
        inner.getPropertyValue('--container-padding-' + edge).trim()),
      flush: getComputedStyle(content).paddingBlockStart,
      height: box.height,
      scrolls: content.scrollHeight > content.clientHeight,
    };
  })`);
  for (const state of heights) {
    assert.deepEqual(state.margins, ['-8px', '-12px', '-16px', '-24px']);
    assert.deepEqual(state.offsets, [0, 0, 0]);
    assert.deepEqual(state.publication, ['0px', '0px', '0px', '0px']);
    assert.equal(state.flush, '0px', 'a dividerless adjacent header consumes the gap');
  }
  assert.equal(heights[0].height, 180);
  assert.equal(heights[0].scrolls, true);
  assert.ok(heights[1].height > 300);
  assert.equal(heights[1].scrolls, false);
  assert.deepEqual(await evaluate(`(() => {
    const outer = document.getElementById('layout-outer-inset').firstElementChild;
    const nested = document.querySelector('#layout-nested-inset .astryx-layout-header__inner');
    return [getComputedStyle(outer).paddingInlineStart, getComputedStyle(nested).paddingInlineStart,
      getComputedStyle(nested).maxWidth];
  })()`), ['0px', '24px', 'none']);

  assert.deepEqual(await evaluate(`(() => {
    const nested = document.querySelector('#layout-nested-default-inset .astryx-layout-content');
    const css = getComputedStyle(nested);
    return [css.paddingInlineStart, css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd];
  })()`), ['16px', '16px', '16px', '16px'], 'nested Layout ignores parent padding=0 and uses spacing-4 without a padding container');

  for (const dir of ['ltr', 'rtl']) {
    const widths = await evaluate(`(() => {
      const probes = document.getElementById('layout-width-probes');
      probes.open = true;
      probes.dir = '${dir}';
      return Object.fromEntries(Array.from(probes.querySelectorAll('.astryx-layout'), layout => {
        const box = layout.getBoundingClientRect();
        const insets = node => {
          const rect = node.getBoundingClientRect();
          const gaps = [rect.left - box.left, box.right - rect.right];
          return '${dir}' === 'ltr' ? gaps : gaps.reverse();
        };
        const middle = layout.querySelector('.astryx-layout__middle');
        const content = middle.querySelector('.astryx-layout-content');
        const panel = middle.querySelector('.astryx-layout-panel');
        const css = getComputedStyle(content);
        const header = layout.querySelector('.astryx-layout-header');
        const footer = layout.querySelector('.astryx-layout-footer');
        return [layout.id, {
          middle: insets(middle), scrollport: insets(content), panel: panel && insets(panel),
          children: insets(content.firstElementChild),
          padding: [css.paddingInlineStart, css.paddingInlineEnd],
          scrolls: content.scrollHeight > content.clientHeight,
          bands: [insets(header), insets(footer)],
          caps: [insets(header.firstElementChild), insets(footer.firstElementChild)],
          borders: [getComputedStyle(header).borderBlockEndWidth, getComputedStyle(footer).borderBlockStartWidth],
        }];
      }));
    })()`);
    // Geometry assertions are behavioral evidence, not pinned raster comparisons.
    for (const id of ['layout-no-panels-width', 'layout-start-width', 'layout-length-var',
      'layout-both-width', 'layout-percent-width', 'layout-percent-math',
      'layout-percent-calc', 'layout-percent-max', 'layout-percent-clamp', 'layout-bare-var']) {
      assert.deepEqual(widths[id].bands, [[0, 0], [0, 0]], `${dir}: ${id} full-bleed bands`);
      assert.deepEqual(widths[id].caps, [[120, 120], [120, 120]], `${dir}: ${id} centered band interiors`);
      assert.deepEqual(widths[id].borders, ['1px', '1px'], `${dir}: ${id} band dividers`);
    }
    // Outer/open edges use padding=2 (8px); panel-adjacent inner edges
    // retain spacing-4 (16px), independent of the Layout's outer padding.
    for (const [id, insets] of [
      ['layout-no-panels-width', [128, 128]],
      ['layout-start-width', [256, 128]],
      ['layout-length-var', [128, 256]],
      ['layout-both-width', [256, 256]],
    ]) {
      assert.deepEqual(widths[id].children, insets, `${dir}: ${id} actual child aligns inside the frame`);
    }
    const panelFree = widths['layout-no-panels-width'];
    assert.deepEqual(panelFree.scrollport, [0, 0], `${dir}: panel-free outer edges`);
    assert.deepEqual(panelFree.padding, ['128px', '128px']);
    assert.equal(panelFree.scrolls, true);
    const startOnly = widths['layout-start-width'];
    assert.deepEqual(startOnly.scrollport, [240, 0], `${dir}: start-panel open edge`);
    assert.deepEqual(startOnly.panel, [120, 360], `${dir}: start panel aligned to the frame`);
    assert.deepEqual(startOnly.padding, ['16px', '128px']);
    assert.equal(startOnly.scrolls, true);
    const length = widths['layout-length-var'];
    assert.deepEqual(length.scrollport, [0, 240], `${dir}: end-panel open edge`);
    assert.deepEqual(length.panel, [360, 120], `${dir}: end panel aligned to the frame`);
    assert.deepEqual(length.padding, ['128px', '16px']);
    assert.deepEqual(length.bands, [[0, 0], [0, 0]]);
    assert.deepEqual(length.caps, [[120, 120], [120, 120]], `${dir}: both band interiors align to the frame`);
    assert.deepEqual(length.borders, ['1px', '1px']);
    assert.equal(length.scrolls, true);
    assert.deepEqual(widths['layout-both-width'].middle, [120, 120]);
    assert.deepEqual(widths['layout-both-width'].scrollport, [240, 240]);
    assert.deepEqual(widths['layout-both-width'].padding, ['16px', '16px']);
    assert.deepEqual(widths['layout-percent-math'].middle, [120, 120]);
    assert.deepEqual(widths['layout-percent-math'].scrollport, [120, 240]);
    for (const [id, insets] of [
      ['layout-percent-calc', [240, 120]],
      ['layout-percent-max', [120, 240]],
      ['layout-percent-clamp', [240, 240]],
    ]) {
      assert.deepEqual(widths[id].middle, [120, 120], `${dir}: ${id} percentage arithmetic constrains composition`);
      assert.deepEqual(widths[id].scrollport, insets, `${dir}: ${id} does not extend through the open edge`);
    }
    for (const id of ['layout-percent-width', 'layout-bare-var']) {
      assert.deepEqual(widths[id].scrollport, [120, 120], `${dir}: ${id} stays constrained`);
    }
    const [start, end] = widths['layout-intrinsic-width'].scrollport;
    assert.ok(start > 0 && Math.abs(start - end) < 1, `${dir}: intrinsic width is centered`);
  }

  assert.deepEqual(await evaluate(`(() => {
    const layout = document.getElementById('layout-basic');
    const header = layout.querySelector('.astryx-layout-header');
    const footer = layout.querySelector('.astryx-layout-footer');
    const content = layout.querySelector('.astryx-layout-content');
    const top = header.getBoundingClientRect().top;
    const bottom = footer.getBoundingClientRect().bottom;
    content.scrollTop = 40;
    return [content.scrollTop > 0, header.getBoundingClientRect().top === top,
      footer.getBoundingClientRect().bottom === bottom];
  })()`), [true, true, true], 'only the Basic Card body scrolls');
  assert.deepEqual(await evaluate(`(() => {
    const layout = document.getElementById('layout-basic');
    const content = layout.querySelector('.astryx-layout-content');
    const header = layout.querySelector('.astryx-layout-header');
    const footer = layout.querySelector('.astryx-layout-footer');
    const card = layout.closest('.astryx-card');
    return [header.querySelector('h4').textContent,
      Array.from(footer.querySelectorAll('button'), button => button.textContent.trim()),
      [header.dataset.divider, footer.dataset.divider], card.getBoundingClientRect().height,
      header.getBoundingClientRect().bottom === content.getBoundingClientRect().top,
      content.getBoundingClientRect().bottom === footer.getBoundingClientRect().top];
  })()`), ['Card Title', ['Cancel', 'Save'], ['true', 'true'], 300, true, true],
  'LayoutBasicCardLayout keeps its divided title/body/action-footer arrangement');
  assert.deepEqual(await evaluate(`(() => {
    const layout = document.getElementById('layout-content-only');
    const content = layout.querySelector('.astryx-layout-content');
    const css = getComputedStyle(content);
    const cardCss = getComputedStyle(layout.closest('.astryx-card'));
    const edges = ['InlineStart', 'InlineEnd', 'BlockStart', 'BlockEnd'];
    // The enclosing Neutral Card publishes its physical inset: spacing-3
    // (12px) minus its 1px border, not Layout's standalone spacing-4 fallback.
    const cardInsets = edges.map(edge => cardCss['padding' + edge]);
    return [!!layout.closest('.astryx-card'), content.querySelector('h4').textContent,
      layout.querySelectorAll('.astryx-layout-header, .astryx-layout-footer, .astryx-layout-panel').length,
      layout.querySelectorAll('.astryx-layout-content').length,
      [css.paddingInlineStart, css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd],
      content.textContent.includes("A layout can have just content without header or footer."),
      cardInsets, edges.map(edge => parseFloat(cardCss['padding' + edge]) + parseFloat(cardCss['border' + edge + 'Width']))];
  })()`), [true, 'Simple Content', 0, 1, ['11px', '11px', '11px', '11px'], true,
    ['11px', '11px', '11px', '11px'], [12, 12, 12, 12]],
  'LayoutContentOnlyLayout is a minimal inset Card with no surrounding bands');

  // Exercise the named recipe itself, not only the separate width probes.
  for (const width of [600, 320]) {
    for (const dir of ['ltr', 'rtl']) {
      const recipe = await evaluate(`(() => {
        const layout = document.getElementById('layout-width');
        const originalStyle = layout.getAttribute('style');
        const originalDir = layout.getAttribute('dir');
        try {
          layout.style.width = '${width}px';
          layout.dir = '${dir}';
          const box = layout.getBoundingClientRect();
          const content = layout.querySelector('.astryx-layout-content');
          const header = layout.querySelector('.astryx-layout-header');
          const footer = layout.querySelector('.astryx-layout-footer');
          const insets = node => {
            const rect = node.getBoundingClientRect();
            return [rect.left - box.left, box.right - rect.right];
          };
          return {
            title: header.querySelector('h4').textContent,
            actions: Array.from(footer.querySelectorAll('button'), button => button.textContent.trim()),
            bands: [insets(header), insets(footer)],
            caps: [insets(header.firstElementChild), insets(footer.firstElementChild)],
            child: insets(content.firstElementChild), scrollport: insets(content),
            dividers: [getComputedStyle(header).borderBlockEndWidth, getComputedStyle(footer).borderBlockStartWidth],
          };
        } finally {
          if (originalStyle === null) layout.removeAttribute('style'); else layout.setAttribute('style', originalStyle);
          if (originalDir === null) layout.removeAttribute('dir'); else layout.setAttribute('dir', originalDir);
        }
      })()`);
      const gutter = Math.max(0, (width - 360) / 2);
      assert.equal(recipe.title, 'Centered Form');
      assert.deepEqual(recipe.actions, ['Cancel', 'Submit']);
      assert.deepEqual(recipe.bands, [[0, 0], [0, 0]], `${dir}/${width}: named recipe full-bleed bands`);
      assert.deepEqual(recipe.dividers, ['1px', '1px']);
      assert.deepEqual(recipe.caps, [[gutter, gutter], [gutter, gutter]], `${dir}/${width}: centered 360px cap`);
      assert.deepEqual(recipe.child, [gutter + 16, gutter + 16], `${dir}/${width}: actual readable content inset`);
      assert.deepEqual(recipe.scrollport, [0, 0], `${dir}/${width}: open-edge content scrollport`);
    }
  }
  assert.deepEqual(await evaluate(`(() => {
    const content = document.querySelector('#layout-bleed .astryx-layout-content');
    const table = content.querySelector('table');
    const box = content.getBoundingClientRect();
    const tableBox = table.getBoundingClientRect();
    return [getComputedStyle(content).padding, tableBox.left - box.left, box.right - tableBox.right];
  })()`), ['0px', 0, 0], 'the Full Bleed table spans the content region');

  assert.deepEqual(await evaluate(`(() => {
    const page = document.getElementById('layout-orders');
    const main = page.closest('[role=main]');
    const heading = page.querySelector('h1');
    const panel = page.querySelector('.astryx-layout-panel--end');
    const content = page.querySelector('.astryx-layout-content');
    const pad = node => getComputedStyle(node).paddingInlineStart;
    const box = page.getBoundingClientRect();
    return [heading.textContent, pad(main), pad(content), pad(heading.parentElement),
      box.left - main.getBoundingClientRect().left, box.right - panel.getBoundingClientRect().right];
  })()`), ['Orders', '0px', '16px', '16px', 0, 0]);

  assert.deepEqual(await evaluate(`(() => {
    const page = document.getElementById('layout-orders');
    const content = page.querySelector('.astryx-layout-content');
    const panel = page.querySelector('.astryx-layout-panel--end');
    const header = page.querySelector('.astryx-layout-header');
    const box = node => node.getBoundingClientRect();
    return [page.querySelectorAll('[role=main]').length,
      panel.querySelector('h2').textContent, box(panel).width,
      content.textContent.trim(), panel.textContent.includes('Shipped · 3 items · $184.00'),
      box(header).bottom === box(content).top, box(content).top === box(panel).top,
      box(content).right === box(panel).left,
      [getComputedStyle(panel).paddingInlineStart, getComputedStyle(panel).paddingInlineEnd]];
  })()`), [0, 'Order #1042', 320,
    'Select an order to see its shipping and payment details.', true, true, true, true,
    ['16px', '16px']], 'Orders page retains the inset details panel beside the content below its header');

  const {root} = await send('DOM.getDocument');
  async function landmark(selector) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    assert.ok(nodeId, selector);
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return [node.role?.value, node.name?.value];
  }
  assert.deepEqual(await landmark('#layout-nested-inset'), ['region', 'Nested workspace']);
  assert.equal((await landmark('[role=main]:has(> #layout-orders)'))[0], 'main');
  assert.deepEqual(await landmark('#layout-orders [role=complementary]'), ['complementary', 'Order details']);
  assert.deepEqual(exceptions, []);
  console.log('Layout: arrangements, live slots, height, width paths, nested insets and Chrome AX landmarks passed');
});
