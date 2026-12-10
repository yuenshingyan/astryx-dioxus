import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Uses the mounted public component fixtures, not a reimplementation of the hook.
await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8142'});
  await waitFor(`['block','inline','both'].every(id =>
    document.getElementById('scroll-area-' + id)?.hasAttribute('data-overflow-x'))`);
  await waitFor(`document.getElementById('scroll-area-block').dataset.scrollableBlock === 'true'`);
  const panel = await evaluate(`(() => {
    const viewport = document.getElementById('scroll-area-block');
    const heading = viewport.querySelector('h3');
    viewport.scrollTop = 0;
    const before = heading.getBoundingClientRect().top;
    const bounds = viewport.getBoundingClientRect();
    viewport.scrollTop = 100;
    const result = {height: bounds.height, offset: viewport.scrollTop,
      headingTravel: before - heading.getBoundingClientRect().top,
      viewportTravel: viewport.getBoundingClientRect().top - bounds.top,
      cards: viewport.querySelectorAll('.astryx-card').length,
      headingPosition: getComputedStyle(heading).position};
    viewport.scrollTop = 0;
    return result;
  })()`);
  assert.equal(panel.height, 300, 'file panel retains the pinned 300px viewport');
  assert.equal(panel.cards, 12, 'all three file grids stay in the viewport');
  assert.equal(panel.offset, 100, 'file panel has real block overflow');
  assert.ok(Math.abs(panel.headingTravel - panel.offset) < 1,
    'ordinary panel heading travels exactly with the scroll content');
  assert.equal(panel.viewportTravel, 0, 'scrolling content does not move the panel');
  assert.notEqual(panel.headingPosition, 'sticky');

  // The fitting sections must differ in sticky ownership, not in scroll range.
  await waitFor(`document.getElementById('scroll-area-catalog-hold')?.dataset.overflowY === 'auto'`);
  const fittingSections = await evaluate(`['pass', 'hold'].map(id => {
    const viewport = document.getElementById('scroll-area-catalog-' + id);
    const css = getComputedStyle(viewport);
    return {range: viewport.scrollHeight - viewport.clientHeight,
      overflow: [css.overflowX, css.overflowY], tab: viewport.getAttribute('tabindex'),
      effective: viewport.dataset.scrollableBlock === 'true'};
  })`);
  for (const section of fittingSections) {
    assert.ok(section.range <= 1, 'sticky comparison uses fitting content, not two overflowing sections');
    assert.equal(section.effective, false);
    assert.equal(section.tab, null, 'fitting sticky boundary does not add a keyboard stop');
  }
  assert.deepEqual(fittingSections.map(section => section.overflow),
    [['clip', 'clip'], ['hidden', 'auto']], 'only always retains a fitting scroll boundary');

  await waitFor(`(() => {
    const board = document.getElementById('scroll-area-catalog-board');
    return board?.dataset.scrollableInline === 'true' && board.dataset.scrollableBlock === 'true';
  })()`);
  const boardGeometry = await evaluate(`(() => {
    const viewport = document.getElementById('scroll-area-catalog-board');
    const heading = viewport.querySelector('h3');
    const content = viewport.querySelector(':scope > [data-scroll-content]');
    const snapshot = () => {
      const box = heading.getBoundingClientRect(), frame = viewport.getBoundingClientRect();
      return {x: viewport.scrollLeft, y: viewport.scrollTop, left: box.left, top: box.top,
        frameLeft: frame.left, frameTop: frame.top};
    };
    viewport.scrollTo(0, 0);
    const start = snapshot();
    viewport.scrollLeft = 80;
    const inline = snapshot();
    viewport.scrollTop = 40;
    const both = snapshot();
    const result = {start, inline, both, width: content.getBoundingClientRect().width,
      clientWidth: viewport.clientWidth, height: viewport.scrollHeight,
      clientHeight: viewport.clientHeight, viewports: viewport.querySelectorAll('[data-astryx-scroll-viewport]').length,
      directContent: viewport.children.length, headingOwner: heading.closest('[data-astryx-scroll-viewport]') === viewport};
    viewport.scrollTo(0, 0);
    return result;
  })()`);
  assert.ok(boardGeometry.width > boardGeometry.clientWidth, 'intrinsic board exceeds the inline viewport');
  assert.ok(boardGeometry.height > boardGeometry.clientHeight, 'board exceeds the block viewport');
  assert.equal(boardGeometry.viewports, 0, 'no nested column scrollers');
  assert.equal(boardGeometry.directContent, 1, 'one observed content box');
  assert.equal(boardGeometry.headingOwner, true, 'heading belongs to the board viewport');
  assert.ok(boardGeometry.inline.x > 0 && boardGeometry.both.y > 0, 'both native axes move');
  assert.equal(boardGeometry.inline.y, 0, 'inline scroll leaves block offset alone');
  assert.equal(boardGeometry.both.x, boardGeometry.inline.x, 'block scroll leaves inline offset alone');
  for (const sample of [boardGeometry.inline, boardGeometry.both]) {
    assert.ok(Math.abs(boardGeometry.start.left - sample.left - sample.x) < 1,
      'board heading inline travel equals native offset');
    assert.ok(Math.abs(boardGeometry.start.top - sample.top - sample.y) < 1,
      'board heading block travel equals native offset');
    assert.equal(sample.frameLeft, boardGeometry.start.frameLeft, 'viewport does not travel inline');
    assert.equal(sample.frameTop, boardGeometry.start.frameTop, 'viewport does not travel in block');
  }

  // SSR covers the public prop matrix; here compare applied padding to the
  // published inset geometry, including fractional steps and writing modes.
  const paddingGeometry = await evaluate(`(() => {
    const viewport = document.getElementById('scroll-area-block');
    const content = viewport.querySelector(':scope > [data-scroll-content]');
    const savedViewport = viewport.style.cssText, savedContent = content.style.cssText;
    const edges = ['inline-start', 'inline-end', 'block-start', 'block-end'];
    const rows = [];
    // Custom properties retain token units (e.g. 0rem), unlike computed padding.
    // Resolve each inherited inset through a real length property before comparing.
    const resolver = document.createElement('div');
    resolver.style.cssText = 'all:initial;position:absolute;visibility:hidden;height:0;';
    content.append(resolver);
    try {
      for (const mode of ['horizontal-tb', 'vertical-rl']) {
        viewport.style.writingMode = mode;
        for (const token of ['0', '0-5', '1', '1-5', '2', '3', '4', '5', '6', '8', '10']) {
          for (const edge of edges) content.style.setProperty('--container-padding-' + edge, 'var(--spacing-' + token + ')');
          const css = getComputedStyle(content);
          rows.push({mode, token, applied: edges.map(edge => css.getPropertyValue('padding-' + edge)),
            published: edges.map(edge => {
              resolver.style.width = 'var(--container-padding-' + edge + ')';
              return getComputedStyle(resolver).width;
            })});
        }
      }
    } finally {
      resolver.remove();
      viewport.style.cssText = savedViewport;
      content.style.cssText = savedContent;
    }
    return rows;
  })()`);
  for (const row of paddingGeometry) {
    assert.deepEqual(row.applied, row.published, `applied inset equals published geometry: ${row.mode}/${row.token}`);
    const pixels = Number(row.token.replace('-', '.')) * 4;
    assert.deepEqual(row.applied.map(parseFloat), [pixels, pixels, pixels, pixels]);
  }

  // Probe the mounted component rather than a copied HTML/CSS implementation.
  // Restore existing children and declarations before the interaction cases.
  for (const axis of ['block', 'inline', 'both']) {
    const box = await evaluate(`(() => {
      const viewport = document.getElementById('scroll-area-${axis}');
      const content = viewport.querySelector(':scope > [data-scroll-content]');
      const saved = viewport.style.cssText;
      const children = [...content.children].map(child => [child, child.style.cssText]);
      const probe = document.createElement('div');
      try {
        Object.assign(viewport.style, {width: '240px', height: '200px', maxWidth: '300px',
          minHeight: '180px', maxBlockSize: 'none', writingMode: 'horizontal-tb'});
        for (const [child] of children) child.style.display = 'none';
        probe.style.cssText = 'height:50%;';
        probe.innerHTML = '<div style="height:12px;width:720px">Intrinsic flow child</div>';
        content.append(probe);
        const css = getComputedStyle(content), native = getComputedStyle(viewport);
        const normal = {display: css.display, minInline: css.minInlineSize, minBlock: css.minBlockSize,
          width: content.getBoundingClientRect().width, height: content.getBoundingClientRect().height,
          viewportWidth: viewport.clientWidth, viewportHeight: viewport.clientHeight,
          childHeight: probe.getBoundingClientRect().height,
          scrollbarWidth: native.scrollbarWidth,
          scrollbarDisplay: getComputedStyle(viewport, '::-webkit-scrollbar').display};
        // A caller flex/grid viewport still has exactly one formatting child.
        viewport.style.display = 'flex';
        normal.flexChildren = viewport.children.length;
        normal.flexParent = probe.parentElement === content && getComputedStyle(content).display === 'block';
        viewport.style.display = 'grid';
        normal.gridChildren = viewport.children.length;
        normal.gridParent = probe.parentElement === content && getComputedStyle(content).display === 'block';
        return normal;
      } finally {
        probe.remove();
        for (const [child, style] of children) child.style.cssText = style;
        viewport.style.cssText = saved;
      }
    })()`);
    assert.equal(box.display, 'block', `${axis}: normal-block observed content`);
    assert.equal(box.minInline, '100%');
    assert.equal(box.minBlock, '100%');
    assert.ok(box.height >= box.viewportHeight, `${axis}: minimum block size`);
    assert.ok(box.width >= box.viewportWidth, `${axis}: minimum inline size`);
    if (axis === 'block') assert.equal(box.width, box.viewportWidth);
    else assert.ok(box.width >= 720, `${axis}: max-content preserves intrinsic overflow`);
    assert.equal(box.childHeight, 12, `${axis}: min-height does not create a percentage-height basis`);
    assert.equal(box.flexChildren, 1);
    assert.equal(box.gridChildren, 1);
    assert.equal(box.flexParent, true);
    assert.equal(box.gridParent, true);
    assert.notEqual(box.scrollbarWidth, 'none', 'native scrollbar is not suppressed');
    assert.notEqual(box.scrollbarDisplay, 'none', 'native scrollbar pseudo-element is not hidden');
  }
  const changing = `document.getElementById('scroll-area-change')`;
  await evaluate(`(() => {
    const viewport = ${changing};
    const content = viewport.querySelector('[data-scroll-content]');
    window.scrollableClosureRestore = {viewport: viewport.style.cssText,
      children: [...content.children].map(child => [child, child.style.cssText])};
    Object.assign(viewport.style, {width: '200px', height: '150px'});
    for (const [child] of window.scrollableClosureRestore.children) child.style.display = 'none';
    const probe = document.createElement('div');
    probe.id = 'scrollable-closure-overflow';
    probe.style.cssText = 'width:720px;height:12px';
    content.append(probe);
  })()`);
  await waitFor(`${changing}.dataset.scrollableBlock !== 'true' && !${changing}.hasAttribute('tabindex')`);
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${changing}, css = getComputedStyle(viewport);
    return [viewport.scrollWidth > viewport.clientWidth, viewport.getAttribute('aria-label'),
      css.overscrollBehaviorX, css.overscrollBehaviorY];
  })()`), [true, null, 'auto', 'auto'], 'unrequested inline overflow does not name, tab, or contain the block viewport');
  await evaluate(`document.getElementById('scrollable-closure-overflow').style.height = '720px'`);
  await waitFor(`${changing}.dataset.scrollableBlock === 'true' && ${changing}.getAttribute('tabindex') === '0'`);
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${changing}, css = getComputedStyle(viewport);
    return [viewport.getAttribute('aria-label'), css.overscrollBehaviorX, css.overscrollBehaviorY,
      viewport.querySelector('[data-scroll-content]').hasAttribute('aria-label')];
  })()`), ['Changing files', 'auto', 'contain', false], 'only effective requested axes contain; only viewport receives the label');
  await evaluate(`(() => {
    document.getElementById('scrollable-closure-overflow').remove();
    for (const [child, style] of window.scrollableClosureRestore.children) child.style.cssText = style;
    ${changing}.style.cssText = window.scrollableClosureRestore.viewport;
    delete window.scrollableClosureRestore;
  })()`);
  // Real wheel input distinguishes gesture chaining from merely correct CSS.
  for (const [policy, direction] of [
    ['allow', 1], ['contain', 1], ['catalog-allow', 1], ['catalog-contain', -1],
  ]) {
    const isContained = policy.endsWith('contain');
    await waitFor(`document.getElementById('scroll-area-${policy}')?.dataset.scrollableBlock === 'true'`);
    const point = await evaluate(`(() => {
      const inner = document.getElementById('scroll-area-${policy}');
      const outer = inner.parentElement.closest('[data-astryx-scroll-viewport]');
      inner.scrollIntoView({block: 'center', inline: 'nearest', behavior: 'instant'});
      inner.scrollTop = ${direction} > 0 ? inner.scrollHeight : 0;
      const rect = inner.getBoundingClientRect();
      const x = rect.left + rect.width / 2, y = rect.top + rect.height / 2;
      return {x, y, hitsInner: inner.contains(document.elementFromPoint(x, y)),
        before: outer.scrollTop, remaining: ${direction} > 0
          ? outer.scrollHeight - outer.clientHeight - outer.scrollTop : outer.scrollTop,
        policy: getComputedStyle(inner).overscrollBehaviorY};
    })()`);
    assert.equal(point.hitsInner, true, `${policy}: wheel coordinates hit the inner viewport`);
    assert.equal(point.policy, isContained ? 'contain' : 'auto', `${policy}: effective edge policy`);
    assert.ok(point.remaining > 20, `${policy}: ancestor must have room to receive a chained gesture`);
    await pause(100);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: point.x, y: point.y});
    await send('Input.dispatchMouseEvent', {type: 'mouseWheel', x: point.x, y: point.y, deltaX: 0, deltaY: direction * 80});
    const outer = `document.getElementById('scroll-area-${policy}').parentElement.closest('[data-astryx-scroll-viewport]')`;
    if (!isContained) {
      await waitFor(`${outer}.scrollTop > ${point.before} + 1`);
    } else {
      // Allow compositor input to settle before checking that the ancestor stayed still.
      await pause(500);
      assert.equal(await evaluate(`${outer}.scrollTop`), point.before, `${policy}: contain stops wheel chaining at the inner boundary`);
    }
    await pause(500);
  }
  for (const axis of ['block', 'inline', 'both']) {
    const selector = `document.getElementById('scroll-area-${axis}')`;
    for (const mode of ['horizontal-tb', 'vertical-rl', 'vertical-lr']) {
      for (const direction of ['ltr', 'rtl']) {
        const vertical = mode !== 'horizontal-tb';
        const x = axis === 'both' || axis === (vertical ? 'block' : 'inline');
        const y = axis === 'both' || axis === (vertical ? 'inline' : 'block');
        const context = `${axis}/${mode}/${direction}`;
        await evaluate(`(() => {
          const viewport = ${selector};
          Object.assign(viewport.style, {writingMode: '${mode}', direction: '${direction}', width: '200px', height: '150px'});
          Object.assign(viewport.querySelector('[data-scroll-content]').style, {width: '900px', height: '900px'});
        })()`);
        await waitFor(`(() => {
          const viewport = ${selector}, css = getComputedStyle(viewport);
          return css.overflowX === '${x ? 'auto' : 'hidden'}' && css.overflowY === '${y ? 'auto' : 'hidden'}';
        })()`);
        assert.deepEqual(await evaluate(`(() => {
          const viewport = ${selector};
          return [viewport.dataset.scrollableInline === 'true', viewport.dataset.scrollableBlock === 'true',
            viewport.getAttribute('role'), viewport.getAttribute('tabindex')];
        })()`), [axis !== 'block', axis !== 'inline', axis === 'both' ? 'group' : 'region', '0'], context);
        // Physical signs differ for RTL inline progression and vertical-rl block progression.
        const reverseX = vertical ? mode === 'vertical-rl' : direction === 'rtl';
        const reverseY = vertical && direction === 'rtl';
        await evaluate(`${selector}.scrollTo(${reverseX ? -9999 : 9999}, ${reverseY ? -9999 : 9999})`);
        await waitFor(`${selector}.dataset.scrollInlineEnd === 'true' && ${selector}.dataset.scrollBlockEnd === 'true'`);
        assert.deepEqual(await evaluate(`(() => {
          const viewport = ${selector};
          return [viewport.dataset.scrollInlineStart === 'true', viewport.dataset.scrollBlockStart === 'true'];
        })()`), [axis === 'block', axis === 'inline'], context);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('ScrollableArea closure: padding geometry, block/intrinsic layout, effective naming/containment, native wheel chaining and 18 logical-axis cases passed');
});
