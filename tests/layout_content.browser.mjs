import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8126'});
  const hasName = (id, name) => `document.getElementById('layout-content-${id}')?.getAttribute('aria-label') === ${JSON.stringify(name)}`;
  await waitFor([
    hasName('scroll', 'Scrollable example'),
    hasName('localized', 'Contenu'),
    hasName('default-name', 'Content'),
    `document.getElementById('layout-content-explicit-name')?.getAttribute('role') === 'group'`,
    `document.getElementById('layout-content-localized')?.dataset.rootMounted === 'true'`,
  ].join(' && '));

  await send('Accessibility.enable');
  const {root: document} = await send('DOM.getDocument');
  async function ax(id) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: document.nodeId, selector: `#layout-content-${id}`});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return [node.role?.value, node.name?.value ?? ''];
  }
  assert.deepEqual(await ax('basic'), ['region', 'Main Content']);
  assert.deepEqual(await ax('showcase'), ['region', 'Main Content Area']);
  assert.deepEqual(await ax('default-name'), ['group', 'Content']);
  assert.deepEqual(await ax('localized'), ['group', 'Contenu']);
  assert.deepEqual(await ax('scroll'), ['group', 'Scrollable example']);
  assert.deepEqual(await ax('explicit-name'), ['group', 'Caller label']);
  assert.deepEqual(await ax('explicit-role'), ['navigation', '']);
  await evaluate('document.getElementById("layout-content-locale").click()');
  await waitFor(hasName('localized', 'Contenido'));
  assert.deepEqual(await ax('localized'), ['group', 'Contenido']);
  assert.deepEqual(await ax('scroll'), ['group', 'Scrollable example']);
  assert.deepEqual(await ax('explicit-name'), ['group', 'Caller label']);
  assert.equal(await evaluate(`(() => {
    const root = document.getElementById('layout-content-scroll');
    root.scrollTop = 30;
    return root.scrollTop === 30 && !root.hasAttribute('tabindex');
  })()`), true);
  await evaluate('document.getElementById("layout-content-toggle").click()');
  for (const id of ['scroll', 'localized', 'default-name']) {
    await waitFor(`!document.getElementById('layout-content-${id}').hasAttribute('role') && !document.getElementById('layout-content-${id}').hasAttribute('aria-label')`);
    const [fittingRole, fittingName] = await ax(id);
    assert.notEqual(fittingRole, 'group');
    assert.ok(!fittingName);
  }
  await waitFor(`!document.getElementById('layout-content-explicit-name').hasAttribute('role')`);
  assert.equal(await evaluate(hasName('explicit-name', 'Caller label')), true);
  assert.deepEqual(await ax('explicit-role'), ['navigation', '']);

  // Named recipes: verify their automatic insets and remaining-space geometry,
  // then scroll all the way to the end and back without moving any surrounding slot.
  // These are behavioral assertions, not evidence of pinned pixel parity.
  await evaluate('document.fonts.ready.then(() => true)');
  for (const id of ['basic', 'showcase']) {
    const recipe = await evaluate(`(() => {
      const root = document.getElementById('layout-content-${id}');
      const layout = root.closest('.astryx-layout');
      const header = layout.querySelector('.astryx-layout-header');
      const footer = layout.querySelector('.astryx-layout-footer');
      const panel = layout.querySelector('.astryx-layout-panel');
      const box = root.getBoundingClientRect();
      const layoutBox = layout.getBoundingClientRect();
      const headerBox = header.getBoundingClientRect();
      const footerBox = footer?.getBoundingClientRect();
      const panelBox = panel?.getBoundingClientRect();
      const css = getComputedStyle(root);
      const bands = [header, footer, panel].filter(Boolean);
      const ancestors = [];
      for (let node = root.parentElement; node; node = node.parentElement) ancestors.push(node);
      const rect = node => {
        const r = node.getBoundingClientRect();
        return [r.left, r.top, r.width, r.height];
      };
      root.scrollTop = 0;
      const child = root.firstElementChild;
      const childBox = child.getBoundingClientRect();
      const before = bands.map(rect);
      const ancestorBefore = ancestors.map(node => [node.scrollLeft, node.scrollTop]);
      const maxScroll = root.scrollHeight - root.clientHeight;
      root.scrollTop = root.scrollHeight;
      const endScroll = root.scrollTop;
      const displacement = childBox.top - child.getBoundingClientRect().top;
      const stationary = JSON.stringify(before) === JSON.stringify(bands.map(rect));
      const ancestorStationary = JSON.stringify(ancestorBefore) ===
        JSON.stringify(ancestors.map(node => [node.scrollLeft, node.scrollTop]));
      root.scrollTop = 0;
      return {
        bandCount: bands.length, overflow: css.overflow, maxScroll, endScroll, displacement,
        stationary, ancestorStationary, reset: root.scrollTop,
        returnedChildTop: child.getBoundingClientRect().top - childBox.top,
        rem: parseFloat(getComputedStyle(document.documentElement).fontSize),
        padding: [css.paddingLeft, css.paddingRight, css.paddingTop, css.paddingBottom].map(parseFloat),
        childInsets: [childBox.left - box.left - root.clientLeft,
          box.left + root.clientLeft + root.clientWidth - childBox.right,
          childBox.top - box.top - root.clientTop],
        gaps: [box.top - headerBox.bottom,
          (footerBox?.top ?? layoutBox.bottom) - box.bottom,
          box.left - (panelBox?.right ?? layoutBox.left), layoutBox.right - box.right],
        rootHeight: box.height, panelHeight: panelBox?.height ?? null,
        siblings: bands.every(band => !root.contains(band)),
      };
    })()`);
    const close = (actual, expected, message) => assert.ok(Math.abs(actual - expected) <= 1,
      `${id}: ${message}: ${actual} != ${expected}`);
    assert.equal(recipe.bandCount, id === 'basic' ? 1 : 3, id + ': real surrounding slots');
    assert.equal(recipe.siblings, true, id + ': bands are outside the scrollport');
    assert.equal(recipe.overflow, 'auto', id + ': default scroll owner');
    assert.ok(recipe.rootHeight > 0, id + ': nonempty remaining middle row');
    recipe.gaps.forEach(gap => close(gap, 0, 'fills space below header, above footer, beside panel'));
    recipe.padding.forEach(inset => close(inset, recipe.rem, 'automatic spacing-4 inset'));
    recipe.childInsets.forEach(inset => close(inset, recipe.rem, 'direct child inset'));
    if (id === 'showcase') close(recipe.panelHeight, recipe.rootHeight, 'panel fills same middle row');
    assert.ok(recipe.maxScroll > 0, id + ': actual overflowing recipe text');
    close(recipe.endScroll, recipe.maxScroll, 'scroll reaches end');
    close(recipe.displacement, recipe.endScroll, 'only content moves by scroll distance');
    assert.equal(recipe.stationary, true, id + ': entire header/footer/panel boxes stay fixed');
    assert.equal(recipe.ancestorStationary, true, id + ': no ancestor or page scrolling');
    assert.equal(recipe.reset, 0, id + ': returns to start');
    close(recipe.returnedChildTop, 0, 'child returns to original position');
  }

  // Resolve the published values as lengths; computed custom properties may still contain rem units.
  const geometry = await evaluate(`(() => {
    const edges = ['inline-start', 'inline-end', 'block-start', 'block-end'];
    const ids = ['no-panels', 'start-panel', 'end-panel', 'both-panels', 'explicit', 'bleed', 'clipped', 'descendant', 'nested-layout',
      ...['0', '0-5', '1', '1-5', '2', '3', '4', '5', '6', '8', '10'].map(step => 'padding-' + step)];
    const cases = ids.map(id => {
      const root = document.getElementById('layout-content-' + id);
      const css = getComputedStyle(root);
      const probe = document.createElement('div');
      probe.style.cssText = 'position:absolute;visibility:hidden';
      root.append(probe);
      const published = edges.map(edge => {
        probe.style.width = 'var(--container-padding-' + edge + ')';
        return parseFloat(getComputedStyle(probe).width);
      });
      probe.remove();
      const box = root.getBoundingClientRect();
      const layout = root.closest('.astryx-layout').getBoundingClientRect();
      const child = root.firstElementChild?.getBoundingClientRect();
      // Measure child insets relative to the client box, excluding any classic scrollbar.
      const clientLeft = box.left + root.clientLeft;
      const clientRight = clientLeft + root.clientWidth;
      root.scrollTop = 10;
      return [id, {
        padding: edges.map(edge => parseFloat(css.getPropertyValue('padding-' + edge))), published,
        physical: [parseFloat(css.paddingLeft), parseFloat(css.paddingRight)],
        box: [box.left - layout.left, layout.right - box.right, box.height],
        child: child && [child.left - clientLeft, clientRight - child.right],
        overflow: css.overflow, scrollTop: root.scrollTop, overflows: root.scrollHeight > root.clientHeight,
      }];
    });
    return {cases: Object.fromEntries(cases), rem: parseFloat(getComputedStyle(document.documentElement).fontSize)};
  })()`);
  const {cases, rem} = geometry;
  const outer = rem / 2;
  const override = 3 * rem / 4;
  for (const [id, padding, published, box] of [
    ['no-panels', [120 + outer, 120 + outer, 0, 0], [outer, outer, 0, 0], [0, 0, 120]],
    ['start-panel', [20, 120, 0, 0], [20, 0, 0, 0], [220, 0, 120]],
    ['end-panel', [120 + outer, 20, 12, 12], [outer, 20, 12, 12], [220, 0, 120]],
    ['both-panels', [20, 20, 0, 0], [20, 20, 0, 0], [220, 220, 120]],
    ['explicit', [120 + override, 120 + override, override, override], Array(4).fill(override), [0, 0, 120]],
    ['bleed', [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 120]],
  ]) {
    assert.deepEqual(cases[id].box, box, id);
    assert.deepEqual(cases[id].padding, padding, id);
    assert.deepEqual(cases[id].published, published, id);
    const physical = id === 'end-panel' ? [padding[1], padding[0]] : padding.slice(0, 2);
    assert.deepEqual(cases[id].physical, physical, id);
    assert.deepEqual(cases[id].child, physical, id);
    if (id !== 'bleed') {
      assert.equal(cases[id].overflow, 'auto', id);
      assert.equal(cases[id].overflows, true, id);
      assert.equal(cases[id].scrollTop, 10, id);
    }
  }
  assert.deepEqual(cases.descendant.padding, [outer, outer, 0, 0], 'descendant does not repeat the alignment gutter');
  assert.deepEqual(cases['nested-layout'].padding, [rem, rem, 12, 12], 'nested Layout resets the outer collapse and edge override');
  assert.deepEqual(cases['nested-layout'].published, [rem, rem, 12, 12]);
  assert.equal(cases.bleed.overflow, 'clip');
  assert.equal(cases.bleed.overflows, true);
  assert.equal(cases.bleed.scrollTop, 0);

  // Disabling scrolling must not disable the arithmetic width/open-edge alignment.
  assert.deepEqual(cases.clipped.box, [220, 0, 120]);
  assert.deepEqual(cases.clipped.padding, [override, 120 + override, override, override]);
  assert.deepEqual(cases.clipped.published, Array(4).fill(override));
  assert.deepEqual(cases.clipped.child, [override, 120 + override]);
  assert.equal(cases.clipped.overflow, 'clip');
  assert.equal(cases.clipped.overflows, true);
  assert.equal(cases.clipped.scrollTop, 0);

  // Resolve every spacing step in a real Layout with a different enclosing inset.
  // The header/footer are flush, so block overrides must also defeat collapse.
  for (const [token, step] of [
    ['0', 0], ['0-5', 0.5], ['1', 1], ['1-5', 1.5], ['2', 2], ['3', 3],
    ['4', 4], ['5', 5], ['6', 6], ['8', 8], ['10', 10],
  ]) {
    const id = 'padding-' + token;
    const actual = cases[id];
    const inset = step * rem / 4;
    const inline = step === 0 ? 0 : 120 + inset;
    assert.deepEqual(actual.box, [0, 0, 120], id + ': scrollport reaches both open edges');
    assert.deepEqual(actual.padding, [inline, inline, inset, inset], id + ': applied override plus gutter');
    assert.deepEqual(actual.published, Array(4).fill(inset), id + ': base inset excludes gutter');
    assert.deepEqual(actual.child, [inline, inline], id + ': direct child aligned');
    assert.equal(actual.overflow, 'auto', id);
    assert.equal(actual.overflows, true, id);
    assert.equal(actual.scrollTop, 10, id);
  }
  assert.deepEqual(exceptions, []);
  console.log('LayoutContent: translated names, root ref, scroll ownership, and logical inset geometry passed');
});
