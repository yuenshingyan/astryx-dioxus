import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});

  const bodyOf = id => `document.getElementById('${id}').tBodies[0]`;
  const groups = bodyOf('table-grouped-rows');
  const custom = bodyOf('table-grouped-custom');
  const paginated = bodyOf('table-grouped-pagination');
  const rowTexts = body => `Array.from(${body}.rows, row => row.cells[0].textContent.trim())`;
  const designHeader = `${groups}.rows[0]`;
  const designToggle = `${designHeader}.querySelector('button')`;
  await waitFor(`document.getElementById('table-grouped-pagination')?.tBodies[0]?.rows.length === 2`);

  assert.deepEqual(await evaluate(rowTexts(groups)), [
    'Design Systems (3)', 'Ava Chen', 'Liam Park', 'Zoe Vega', 'Infra (2)', 'Max Ross', 'Mia Cole', 'Growth (1)', 'Leo Nash',
  ]);
  assert.deepEqual(await evaluate(`[
    ${designHeader}.cells.length, ${designHeader}.cells[0].colSpan,
    ${designHeader}.getAttribute('aria-expanded'), ${designHeader}.getAttribute('role'),
    ${designToggle}.getAttribute('aria-expanded'),
    ${designToggle}.firstElementChild.getBoundingClientRect().width > 0
  ]`), [1, 2, null, null, 'true', true]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Collapse group Design Systems'));

  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${designToggle}.focus()`);
  const enter = {key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13};
  await send('Input.dispatchKeyEvent', {type: 'keyDown', ...enter, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', ...enter});
  await waitFor(`${designToggle}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`document.activeElement === ${designToggle}`), true);
  assert.equal(await evaluate(`${designToggle}.getAttribute('aria-label')`), 'Expand group Design Systems');
  assert.deepEqual(await evaluate(`[
    ${designHeader}.cells.length, ${designHeader}.cells[0].colSpan,
    ${designHeader}.getAttribute('aria-expanded'), ${designHeader}.getAttribute('role'),
    ${designHeader}.cells[0].textContent.trim(),
    ${designToggle}.firstElementChild.getBoundingClientRect().width > 0
  ]`), [1, 2, null, null, 'Design Systems (3)', true]);
  assert.deepEqual(await evaluate(rowTexts(groups)), ['Design Systems (3)', 'Infra (2)', 'Max Ross', 'Mia Cole', 'Growth (1)', 'Leo Nash']);
  await evaluate(`${designHeader}.cells[0].click()`);
  await waitFor(`${designToggle}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${groups}.rows[1].cells[0].textContent`), 'Ava Chen');

  assert.deepEqual(await evaluate(rowTexts(custom)), [
    'Growth — 1 person', 'Leo Nash', 'Infra — 2 people (hidden)', 'Design Systems — 3 people', 'Ava Chen', 'Liam Park', 'Zoe Vega',
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const row = ${custom}.rows[2];
    const cell = row.cells[0];
    const inner = cell.firstElementChild;
    const button = inner.firstElementChild;
    const viewport = row.closest('.astryx-table-scroll-wrapper');
    viewport.scrollLeft = 80;
    return [viewport.scrollLeft > 0,
      Math.abs(cell.getBoundingClientRect().width - row.getBoundingClientRect().width) < 1,
      inner.getBoundingClientRect().width > viewport.clientWidth,
      button.getBoundingClientRect().left >= viewport.getBoundingClientRect().left,
      getComputedStyle(button).position,
      getComputedStyle(inner).position];
  })()`), [true, true, true, true, 'sticky', 'static']);
  assert.deepEqual(await evaluate(`(() => {
    const inner = ${custom}.rows[2].cells[0].firstElementChild;
    return [inner.firstElementChild.tagName,
      inner.firstElementChild.getAttribute('aria-expanded'),
      inner.children.length > 1,
      inner.lastElementChild.textContent.trim()];
  })()`), ['BUTTON', 'false', true, 'Infra — 2 people (hidden)']);
  await evaluate(`${custom}.rows[2].querySelector('button').click()`);
  await waitFor(`${rowTexts(custom)}[2] === 'Infra — 2 people' && ${rowTexts(custom)}[3] === 'Max Ross'`);

  assert.deepEqual(await evaluate(rowTexts(paginated)), ['Design Systems (1)', 'Liam Park']);
  // Check every append against the existing DOM prefix, including section headers.
  const rememberPrefix = async () => evaluate(`window.groupedPrefix = Array.from(${paginated}.rows)`);
  const assertRetainedPrefix = async () => assert.equal(await evaluate(
    `window.groupedPrefix.every((row, index) => ${paginated}.rows[index] === row)`
  ), true, 'loading must append below the reader without replacing or moving existing rows');
  await rememberPrefix();
  const loadMore = `document.getElementById('table-grouped-load')`;
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${paginated}.rows.length === 3`);
  assert.deepEqual(await evaluate(rowTexts(paginated)), ['Design Systems (2)', 'Liam Park', 'Ava Chen']);
  await assertRetainedPrefix();
  await rememberPrefix();
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${paginated}.rows.length === 5`);
  assert.deepEqual(await evaluate(rowTexts(paginated)), ['Design Systems (2)', 'Liam Park', 'Ava Chen', 'Growth (1)', 'Leo Nash']);
  await assertRetainedPrefix();
  await rememberPrefix();
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${paginated}.rows.length === 7`);
  assert.deepEqual(await evaluate(rowTexts(paginated)), [
    'Design Systems (2)', 'Liam Park', 'Ava Chen', 'Growth (1)', 'Leo Nash', 'Infra (1)', 'Mia Cole',
  ]);
  await assertRetainedPrefix();
  await rememberPrefix();
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${loadMore}.disabled`);
  assert.deepEqual(await evaluate(rowTexts(paginated)), [
    'Design Systems (2)', 'Liam Park', 'Ava Chen', 'Growth (1)', 'Leo Nash', 'Infra (2)', 'Mia Cole', 'Max Ross',
  ]);
  await assertRetainedPrefix();
  assert.equal(await evaluate(`${paginated}.textContent.includes('Zoe Vega')`), false,
    'filtering must happen before slicing, counts and grouping');

  await evaluate(`${loadMore}.previousElementSibling.querySelector('input').click()`);
  await waitFor(`${paginated}.rows.length === 3`);
  assert.deepEqual(await evaluate(rowTexts(paginated)), ['Design Systems (2)', 'Liam Park', 'Ava Chen']);
  await rememberPrefix();
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${paginated}.rows.length === 5`);
  await assertRetainedPrefix();
  await rememberPrefix();
  await evaluate(`${loadMore}.click()`);
  await waitFor(`${loadMore}.disabled`);
  await assertRetainedPrefix();
  assert.deepEqual(await evaluate(rowTexts(paginated)), [
    'Design Systems (2)', 'Liam Park', 'Ava Chen', 'Growth (1)', 'Leo Nash', 'Infra (2)', 'Mia Cole', 'Max Ross',
  ]);
  assert.deepEqual(exceptions, []);
});
