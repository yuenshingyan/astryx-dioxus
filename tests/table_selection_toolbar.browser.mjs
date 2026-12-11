import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8194'});

  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const checkboxes = region => `${region}.querySelectorAll('input[type="checkbox"]')`;
  const counts = (region, checked, total) =>
    `(${checkboxes(region)}.length === ${total} && [...${checkboxes(region)}].filter(input => input.checked).length === ${checked})`;
  const matches = (toolbar, text) => `${toolbar}?.textContent.includes(${JSON.stringify(text)})`;
  const click = target => evaluate(`${target}.click()`);
  const assertToolbarContract = async (target, size, variant) => {
    const contract = await evaluate(`(() => {
      const toolbar = ${target};
      // Section owns the surface variant; Toolbar owns the action row size.
      const surface = toolbar.closest('.astryx-section');
      return {
        size: toolbar.dataset.size,
        variant: surface?.dataset.variant,
        actionSizes: [...toolbar.querySelectorAll('button')].map(button => button.dataset.size),
        startActions: toolbar.querySelectorAll('.astryx-toolbar__start button').length,
        end: [...toolbar.querySelector('.astryx-toolbar__end').children].map(node => node.tagName),
      };
    })()`);
    assert.equal(contract.size, size);
    assert.equal(contract.variant, variant);
    assert.ok(contract.startActions > 0, 'product actions occupy logical-start slot');
    assert.deepEqual(contract.end, ['SPAN', 'BUTTON'], 'count precedes complete-clear at end');
    assert.ok(contract.actionSizes.length > 1);
    assert.ok(contract.actionSizes.every(actionSize => actionSize === size), JSON.stringify(contract));
  };
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' && {text: '\r'}),
      });
    }
  };

  const inFlow = byId('in-flow-bulk-actions-region');
  const toolbar = byId('table-bulk-actions');
  const inFlowSurface = `${toolbar}.closest('.astryx-section-wrapper')`;
  await waitFor(`${inFlow} && ${counts(inFlow, 0, 4)}`);
  assert.equal(await evaluate(`!!${toolbar}`), false);
  await click(`${checkboxes(inFlow)}[1]`);
  await click(`${checkboxes(inFlow)}[3]`);
  await waitFor(matches(toolbar, '2 selected'));
  await assertToolbarContract(toolbar, 'sm', 'muted');
  const productAction = label => `[...${toolbar}.querySelectorAll('.astryx-toolbar__start button')].find(button => button.textContent.trim() === ${JSON.stringify(label)})`;
  const result = `${inFlow}.nextElementSibling`;
  await click(productAction('Export'));
  await waitFor(`${result}.textContent === 'Exported 2 reports'`);
  assert.equal(await evaluate(counts(inFlow, 2, 4)), true,
    'Export observes the controlled selection without clearing it');
  assert.equal(await evaluate(`${inFlow}.querySelector('tbody').rows.length`), 3,
    'the caller action does not remove table data');
  await click(productAction('Delete'));
  await waitFor(`${result}.textContent === 'Deleted 2 reports' && !${toolbar} && ${counts(inFlow, 0, 4)}`);
  assert.equal(await evaluate(`${inFlow}.querySelector('tbody').rows.length`), 3,
    'demo Delete clears selection, not caller-owned rows');
  await click(`${checkboxes(inFlow)}[1]`);
  await click(`${checkboxes(inFlow)}[3]`);
  await waitFor(matches(toolbar, '2 selected'));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(n => n.role?.value === 'toolbar' && n.name?.value === 'Bulk actions'));
  assert.ok(nodes.some(n => n.role?.value === 'button' && n.name?.value === 'Unselect All'));
  assert.equal(await evaluate(`${inFlowSurface}.nextElementSibling === ${inFlow}.querySelector('.astryx-table-scroll-wrapper')`), true);
  assert.equal(await evaluate(`getComputedStyle(${inFlowSurface}).position`), 'static');
  assert.equal(await evaluate(`${toolbar}.querySelector('table, .astryx-table-scroll-wrapper')`), null);
  assert.equal(await evaluate(`${toolbar}.closest('.astryx-table-scroll-wrapper')`), null);
  const positions = `(() => {
    const start = ${toolbar}.querySelector('.astryx-toolbar__start button').getBoundingClientRect();
    const [count, clear] = [...${toolbar}.querySelector('.astryx-toolbar__end').children].map(el => el.getBoundingClientRect());
    return {start: start.x, count: count.x, clear: clear.x};
  })()`;
  const ltr = await evaluate(positions);
  assert.ok(ltr.start < ltr.count && ltr.count < ltr.clear, JSON.stringify(ltr));
  await evaluate(`${inFlow}.dir = 'rtl'`);
  const rtl = await evaluate(positions);
  assert.ok(rtl.start > rtl.count && rtl.count > rtl.clear, JSON.stringify(rtl));
  await evaluate(`${inFlow}.removeAttribute('dir'); ${toolbar}.querySelector('.astryx-toolbar__end button').focus()`);
  await press('Enter', 13);
  await waitFor(`!${toolbar} && ${counts(inFlow, 0, 4)}`);

  const floating = byId('floating-bulk-actions-region');
  const floatingToolbar = byId('floating-bulk-actions');
  const floatingSurface = `${floatingToolbar}.closest('.astryx-section-wrapper')`;
  // Measure inside the scrollport so page scrolling or layout above the example
  // cannot look like a jump caused by the floating toolbar.
  const topInScrollport = element =>
    `(${element}.getBoundingClientRect().top - ${floating}.getBoundingClientRect().top)`;
  const tableTop = topInScrollport(`${floating}.querySelector('table')`);
  const unselectedTableTop = await evaluate(`${tableTop} + ${floating}.scrollTop`);
  assert.equal(await evaluate(`(() => {
    const region = ${floating};
    const style = getComputedStyle(region);
    const padding = style.boxSizing === 'content-box'
      ? parseFloat(style.paddingBlockStart) + parseFloat(style.paddingBlockEnd) : 0;
    return style.overflowY === 'auto' && style.maxBlockSize !== 'none'
      && region.clientHeight <= parseFloat(style.maxBlockSize) + padding + 1
      && region.scrollHeight > region.clientHeight;
  })()`), true, 'floating example has a capped, independently overflowing scroll region');
  await click(`${checkboxes(floating)}[1]`);
  await waitFor(matches(floatingToolbar, '1 selected'));
  await assertToolbarContract(floatingToolbar, 'md', 'section');
  assert.equal(await evaluate(`${floatingSurface}.nextElementSibling === ${floating}.querySelector('.astryx-table-scroll-wrapper')`), true);
  assert.equal(await evaluate(`getComputedStyle(${floatingSurface}).position`), 'sticky');
  const floatingGeometry = `[
    ${topInScrollport(floatingSurface)},
    ${tableTop},
    ${floating}.scrollTop
  ]`;
  const [beforeBar, beforeTable, beforeScroll] = await evaluate(floatingGeometry);
  const selectedTableTop = beforeTable + beforeScroll;
  assert.ok(Math.abs(unselectedTableTop - selectedTableTop) < 1, `${unselectedTableTop} → ${selectedTableTop}`);
  await evaluate(`${floating}.scrollTop = ${beforeScroll + 80}`);
  await waitFor(`${floating}.scrollTop >= ${beforeScroll + 80}`);
  const [afterBar, afterTable, afterScroll] = await evaluate(floatingGeometry);
  const scrollDelta = afterScroll - beforeScroll;
  assert.ok(Math.abs(afterBar - beforeBar) < 1, `${beforeBar} → ${afterBar}`);
  assert.ok(Math.abs((beforeTable - afterTable) - scrollDelta) < 1, `${beforeTable} → ${afterTable}; scroll delta ${scrollDelta}`);
  const sticky = await evaluate(`(() => {
    const style = getComputedStyle(${floatingSurface});
    return {
      inset: parseFloat(style.insetBlockStart),
      margin: parseFloat(style.marginBlockStart),
      padding: parseFloat(getComputedStyle(${floating}).paddingBlockStart),
      border: ${floating}.clientTop,
    };
  })()`);
  // Include the caller's scrollport padding when converting the sticky inset
  // to our border-box-relative measurement, plus any Section bleed margin.
  const expectedBar = sticky.border + sticky.padding + sticky.inset + sticky.margin;
  assert.ok(Math.abs(afterBar - expectedBar) < 1,
    `caller sticky margin edge is relative to the capped scrollport: ${JSON.stringify({afterBar, expectedBar, ...sticky})}`);
  await click(`${floatingToolbar}.querySelector('.astryx-toolbar__end button')`);
  await waitFor(`!${floatingToolbar} && ${counts(floating, 0, 16)}`);
  const clearedTableTop = await evaluate(`${tableTop} + ${floating}.scrollTop`);
  assert.ok(Math.abs(clearedTableTop - unselectedTableTop) < 1,
    'removing selection restores reserved space without shifting the table');
  assert.equal(await evaluate(`${floating}.querySelector('tbody').rows.length`), 15,
    'clearing selection retains every caller-owned report row');

  const matching = byId('matching-reports-example');
  const actions = byId('matching-reports-actions');
  const scope = byId('matching-reports-scope');
  const archive = byId('archive-matching-reports');
  const next = byId('matching-reports-next');
  const previous = byId('matching-reports-prev');
  const request = byId('matching-reports-request');
  const pageRows = text => `${matching}.querySelector('tbody')?.textContent.includes(${JSON.stringify(text)})`;
  await waitFor(`${counts(matching, 0, 4)} && !${actions}`);
  await click(`${checkboxes(matching)}[1]`);
  await waitFor(`${matches(actions, '1 selected')} && !${scope} && ${checkboxes(matching)}[0].indeterminate`);
  assert.equal(await evaluate(`${actions}.getAttribute('aria-label')`), 'Report bulk actions');
  await assertToolbarContract(actions, 'lg', 'transparent');
  assert.equal(await evaluate(`${actions}.querySelector('.astryx-toolbar__end button').textContent.trim()`), 'Clear report selection');
  await click(next);
  await waitFor(`${pageRows('Report 4')} && ${counts(matching, 0, 4)} && ${matches(actions, '1 selected')}`);
  await click(`${checkboxes(matching)}[0]`);
  await waitFor(`${matches(scope, 'Select all 12 matching')} && ${matches(actions, '4 selected')}`);
  assert.equal(await evaluate(`${archive}.nextElementSibling === ${scope}`), true);
  await click(archive);
  await waitFor(matches(request, 'Archive request: selected IDs {1, 4, 5, 6}'));

  await waitFor(`${archive}.tabIndex === 0 && ${scope}.tabIndex === -1`);
  await evaluate(`${archive}.focus(); window.originalScopeButton = ${scope}`);
  await press('ArrowRight', 39);
  await waitFor(`document.activeElement === ${scope}`);
  await press('Enter', 13);
  await waitFor(`${matches(actions, 'All 12 matching selected')} && ${matches(scope, 'Select only this page')}`);
  assert.equal(await evaluate(`document.activeElement === ${scope} && ${scope} === window.originalScopeButton && ${scope}.tabIndex === 0`), true);
  await press('Enter', 13);
  await waitFor(`${matches(actions, '3 selected')} && ${matches(scope, 'Select all 12 matching')}`);
  assert.equal(await evaluate(`document.activeElement === ${scope} && ${scope} === window.originalScopeButton`), true);
  assert.equal(await evaluate(`${request}.textContent.trim()`), 'Archive request: selected IDs {1, 4, 5, 6}');

  await press('Enter', 13);
  await waitFor(matches(actions, 'All 12 matching selected'));
  await click(`${checkboxes(matching)}[1]`);
  await waitFor(`${matches(actions, '11 of 12 matching selected')} && ${counts(matching, 2, 4)}`);
  await click(previous);
  await waitFor(`${pageRows('Report 1')} && ${counts(matching, 4, 4)}`);
  await click(next);
  await waitFor(`${pageRows('Report 4')} && ${counts(matching, 2, 4)} && !${checkboxes(matching)}[1].checked`);
  await click(archive);
  const matchingRequest = 'Archive request: query status=open; excluded IDs {4}';
  await waitFor(`${request}.textContent.trim() === ${JSON.stringify(matchingRequest)}`);
  await evaluate(`${actions}.querySelector('.astryx-toolbar__end button').focus()`);
  await press('Enter', 13);
  await waitFor(`!${actions} && ${counts(matching, 0, 4)}`);
  await click(previous);
  await waitFor(`${pageRows('Report 1')} && !${actions} && ${counts(matching, 0, 4)}`);
  await click(`${checkboxes(matching)}[0]`);
  await waitFor(matches(scope, 'Select all 12 matching'));
  await click(scope);
  await waitFor(matches(actions, 'All 12 matching selected'));
  await click(next);
  await waitFor(`${pageRows('Report 4')} && ${counts(matching, 4, 4)}`);
  await click(`${checkboxes(matching)}[0]`);
  await waitFor(`${matches(actions, '9 of 12 matching selected')} && ${counts(matching, 0, 4)}`);
  await click(`${checkboxes(matching)}[0]`);
  await waitFor(`${matches(actions, 'All 12 matching selected')} && ${counts(matching, 4, 4)}`);
  await click(archive);
  await waitFor(`${request}.textContent.trim() === 'Archive request: query status=open; excluded IDs {}'`);

  // Clear explicit picks on two pages as well as the all-matching mode above.
  await click(scope);
  await waitFor(`${matches(actions, '3 selected')} && ${counts(matching, 4, 4)}`);
  await click(next);
  await waitFor(`${pageRows('Report 7')} && ${counts(matching, 0, 4)}`);
  await click(`${checkboxes(matching)}[1]`);
  await waitFor(matches(actions, '4 selected'));
  await click(archive);
  await waitFor(`${request}.textContent.trim() === 'Archive request: selected IDs {4, 5, 6, 7}'`);
  await click(`${actions}.querySelector('.astryx-toolbar__end button')`);
  await waitFor(`!${actions} && ${counts(matching, 0, 4)}`);
  await click(previous);
  await waitFor(`${pageRows('Report 4')} && !${actions} && ${counts(matching, 0, 4)}`);
  await click(`${checkboxes(matching)}[0]`);
  await waitFor(matches(scope, 'Select all 12 matching'));
  await click(scope);
  await waitFor(matches(actions, 'All 12 matching selected'));
  await click(archive);
  await waitFor(`${request}.textContent.trim() === 'Archive request: query status=open; excluded IDs {}'`);

  assert.deepEqual(exceptions, []);
  console.log('TableSelectionToolbar: named actions, logical slots, caller placement, keyboard focus, server-page selection and clear passed');
});
