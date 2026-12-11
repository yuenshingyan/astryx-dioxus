import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8201'});
  await waitFor(`!!document.getElementById('item-inline-preview')`);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('item-inline-preview');
    const label = row.querySelector('.astryx-item__label');
    const description = row.querySelector('.astryx-item__description');
    const end = row.querySelector('.astryx-item__end');
    const result = [row.hasAttribute('tabindex'), getComputedStyle(row).paddingBlockStart,
      label.scrollWidth === label.clientWidth, description.scrollWidth > description.clientWidth,
      getComputedStyle(description).textOverflow, end.textContent];
    row.dir = 'rtl';
    result.push(end.getBoundingClientRect().left < label.getBoundingClientRect().left);
    return result;
  })()`), [false, '4px', true, true, 'ellipsis', 'Draft', true]);
  // These recipe/content and geometry assertions are not a raster comparison.
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#item-basic-recipe > .astryx-item')];
    return rows.map(row => [row.querySelector('.astryx-item__label').textContent,
      row.querySelector('.astryx-item__description').textContent,
      row.querySelector('.astryx-item__end').textContent,
      row.querySelector('.astryx-item__end').getBoundingClientRect().left >
        row.querySelector('.astryx-item__content').getBoundingClientRect().left]);
  })()`), [
    ['Quarterly planning', 'Agenda, notes, and action items', 'Today', true],
    ['Customer research', 'Interview notes from the latest study', 'Yesterday', true],
    ['Launch checklist', 'Remaining tasks before release', 'Fri', true],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#item-showcase-recipe > .astryx-item')];
    return rows.map(row => [row.querySelector('.astryx-item__label').textContent,
      !!row.querySelector('.astryx-item__start .astryx-avatar'),
      !!row.querySelector('.astryx-item__start svg'),
      row.querySelector('.astryx-item__end')?.textContent ?? '', row.hasAttribute('data-selected')]);
  })()`), [
    ['Alice Johnson', true, false, 'Admin', false],
    ['Build completed successfully', false, true, '5h ago', false],
    ['design-spec.pdf', false, true, '2.4 MB', true],
    ['Compact menu item', false, true, '', false],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#item-media-recipe > .astryx-item')];
    return rows.map(row => [row.querySelector('.astryx-item__label').textContent,
      row.querySelector('.astryx-item__start .astryx-avatar')?.getBoundingClientRect().width ?? null,
      !!row.querySelector('.astryx-item__start svg'), row.querySelector('.astryx-item__end').textContent]);
  })()`), [
    ['Ada Lovelace', 24, false, 'Owner'], ['Grace Hopper', 24, false, 'Online'],
    ['Review handoff notes', null, true, 'New'],
  ]);
  // Item:21: verify the actual registered metadata recipe, not a test-only copy.
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#item-metadata-recipe > .astryx-item')];
    return rows.map(row => {
      const start = row.querySelector('.astryx-item__start');
      const content = row.querySelector('.astryx-item__content');
      const end = row.querySelector('.astryx-item__end');
      const icon = start.querySelector('.astryx-icon');
      const tone = ['success', 'warning', 'error'].find(tone =>
        icon.style.color === 'var(--color-icon-' + tone + ')');
      return [row.querySelector('.astryx-item__label').textContent,
        row.querySelector('.astryx-item__description').textContent, end.textContent,
        tone, icon.getAttribute('aria-hidden'), icon.getBoundingClientRect().width,
        end.querySelector('.astryx-badge')?.dataset.variant ?? null,
        row.hasAttribute('data-highlighted'), row.hasAttribute('data-selected'),
        row.querySelectorAll('button, a, input, [tabindex]').length,
        start.getBoundingClientRect().right <= content.getBoundingClientRect().left,
        content.getBoundingClientRect().right <= end.getBoundingClientRect().left];
    });
  })()`), [
    ['Build passed', 'Production deploy completed', '2m ago', 'success', 'true', 16, null, false, false, 0, true, true],
    ['High memory usage', 'Worker pool is above the warning threshold', 'Warning', 'warning', 'true', 16, 'warning', true, false, 0, true, true],
    ['Sync failed', 'Retry after checking service credentials', 'Action', 'error', 'true', 16, 'error', false, true, 0, true, true],
  ], 'metadata status/content/state/slot matrix (not visual parity)');
  await evaluate(`document.getElementById('item-document-tabs-recipe').scrollIntoView({block: 'center'})`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  assert.deepEqual(await evaluate(`(() => {
    const recipe = document.getElementById('item-document-tabs-recipe');
    const strip = recipe.querySelector('[role="group"]');
    const rows = [...strip.querySelectorAll('.astryx-item')];
    const rules = [...strip.querySelectorAll('[role="separator"]')];
    return [strip.getAttribute('aria-label'), rows.map(row => [row.dataset.density,
      row.hasAttribute('data-selected'), !!row.querySelector('.astryx-item__start svg'),
      getComputedStyle(row.querySelector('.astryx-item-demo__close')).visibility,
      getComputedStyle(row).paddingBlockStart]),
      rules.map(rule => [getComputedStyle(rule).visibility, rule.getBoundingClientRect().height]),
      strip.contains(document.getElementById('item-document-add')),
      getComputedStyle(strip).overflowX];
  })()`), ['Open documents', [
    ['compact', true, true, 'visible', '4px'],
    ['compact', false, true, 'hidden', '4px'],
    ['compact', false, true, 'hidden', '4px'],
  ], [['hidden', 16], ['visible', 16]], false, 'auto']);
  const beforeHover = await evaluate(`(() => {
    const row = document.querySelectorAll('#item-document-tabs-recipe .astryx-item')[1];
    const close = row.querySelector('.astryx-item-demo__close').getBoundingClientRect();
    const label = row.querySelector('.astryx-item__label').getBoundingClientRect();
    const rect = row.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2,
      reserved: [close.width, close.height, label.width]};
  })()`);
  assert.ok(beforeHover.reserved[0] > 0 && beforeHover.reserved[1] > 0);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: beforeHover.x, y: beforeHover.y});
  await waitFor(`getComputedStyle(document.querySelectorAll('#item-document-tabs-recipe .astryx-item-demo__close')[1]).visibility === 'visible'`);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.querySelectorAll('#item-document-tabs-recipe .astryx-item')[1];
    const close = row.querySelector('.astryx-item-demo__close').getBoundingClientRect();
    return [close.width, close.height, row.querySelector('.astryx-item__label').getBoundingClientRect().width];
  })()`), beforeHover.reserved, 'hover must reveal without reallocating label or close width');
  assert.deepEqual(await evaluate(`(() => {
    const recipe = document.getElementById('item-document-tabs-recipe');
    recipe.style.width = '260px';
    const strip = recipe.querySelector('[role="group"]');
    const hasOverflow = strip.scrollWidth > strip.clientWidth;
    strip.scrollLeft = strip.scrollWidth;
    return [hasOverflow, strip.scrollLeft > 0,
      document.getElementById('item-document-add').getBoundingClientRect().right <= recipe.getBoundingClientRect().right + 1];
  })()`), [true, true, true], 'narrow strip scrolls while external add remains visible');
  assert.deepEqual(exceptions, []);
  console.log('Item: static layout and catalog recipes including metadata passed (not visual parity)');
});
