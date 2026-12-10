import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8284'});
  const frame = "document.getElementById('overflow-list-frame')";
  const names = `Array.from(${frame}?.querySelectorAll('.astryx-overflow-list__row button') ?? [], node => node.textContent.trim())`;
  const exact = labels => `JSON.stringify(${names}) === ${JSON.stringify(JSON.stringify(labels))}`;
  const labels = ['Edit', 'Duplicate', 'Share', 'Archive', 'Delete'];
  const node = id => `document.getElementById('${id}')`;
  const row = id => `${node(id)}.querySelector('.astryx-overflow-list__row')`;
  const texts = (root, selector) => `Array.from(${root}.querySelectorAll(${JSON.stringify(selector)}), node => node.textContent.trim())`;
  const matches = (expression, expected) => `JSON.stringify(${expression}) === ${JSON.stringify(JSON.stringify(expected))}`;
  const reportNode = node('overflow-list-report');
  const report = `${reportNode}?.textContent.trim()`;
  const expectReport = text => `${report} === ${JSON.stringify(text)}`;
  const settle = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))))');
  await waitFor(exact(labels));
  await evaluate('document.fonts.ready.then(() => true)');
  await settle();
  const singleLineGeometry = `(() => {
    const row = ${frame}.querySelector('.astryx-overflow-list__row');
    const style = getComputedStyle(row);
    const boxes = Array.from(row.children, child => child.getBoundingClientRect());
    return {
      direction: style.flexDirection,
      wrap: style.flexWrap,
      gap: style.columnGap,
      horizontal: boxes.every((box, index) => index === 0 || box.left >= boxes[index - 1].right),
      sameCenter: boxes.every(box => Math.abs((box.top + box.bottom) / 2 - (boxes[0].top + boxes[0].bottom) / 2) < 1),
    };
  })()`;
  assert.deepEqual(await evaluate(singleLineGeometry), {
    direction: 'row', wrap: 'nowrap', gap: '8px', horizontal: true, sameCenter: true,
  }, 'default layout is a horizontal single line with spacing-2, not a vertical list');
  assert.equal(await evaluate(`${frame}.querySelector('.astryx-overflow-list').dataset.collapse`), 'end');
  assert.equal(await evaluate(`${frame}.querySelector('.astryx-overflow-list').dataset.min`), '0');
  assert.equal(await evaluate(report), 'Reports: 0. Hidden: none');
  await evaluate(`${frame}.style.width = '170px'`);
  await waitFor(`${names}.at(-1)?.startsWith('+')`);
  const collapsed = await evaluate(names);
  assert.ok(collapsed.length < 5);
  const visibleCount = collapsed.length - 1;
  assert.deepEqual(collapsed.slice(0, -1), labels.slice(0, visibleCount));
  assert.equal(collapsed.at(-1), `+${6 - collapsed.length} more`);
  assert.deepEqual(await evaluate(singleLineGeometry), {
    direction: 'row', wrap: 'nowrap', gap: '8px', horizontal: true, sameCenter: true,
  }, 'self-width collapse retains horizontal single-line flow');
  const {root: documentNode} = await send('DOM.getDocument');
  const {nodeId: frameNodeId} = await send('DOM.querySelector', {nodeId: documentNode.nodeId, selector: '#overflow-list-frame'});
  const {nodes} = await send('Accessibility.queryAXTree', {nodeId: frameNodeId, accessibleName: collapsed.at(-1), role: 'button'});
  assert.equal(nodes.filter(node => !node.ignored).length, 1);
  assert.ok(await evaluate(`(() => { const row = ${frame}.querySelector('.astryx-overflow-list__row'); return row.lastElementChild.getBoundingClientRect().right <= row.getBoundingClientRect().right + 1; })()`));
  assert.ok(await evaluate(`${frame}.querySelector('[aria-hidden=true][inert]') !== null`));
  const hidden = ordered => ordered.slice(visibleCount).map((label, offset) => `${visibleCount + offset}: ${label}`).join(', ');
  const firstReport = `Reports: 1. Hidden: ${hidden(labels)}`;
  await waitFor(expectReport(firstReport));
  // Force observer delivery without changing the final measured set.
  await evaluate(`${frame}.style.width = '169.99px'`);
  await settle();
  assert.equal(await evaluate(report), firstReport);

  const swapCallback = node('overflow-list-swap-callback');
  await evaluate(`${swapCallback}.click()`);
  await waitFor(`${swapCallback}.textContent.trim() === 'Use original callback'`);
  await settle();
  assert.equal(await evaluate(report), firstReport, 'changing callback does not emit');
  assert.equal(await evaluate(`${reportNode}.dataset.handler`), 'original');

  const reordered = ['Edit', 'Duplicate', 'Share', 'Delete', 'Archive'];
  await evaluate(`${node('overflow-list-swap-tail')}.click()`);
  await waitFor(expectReport(`Reports: 2. Hidden: ${hidden(reordered)}`));
  assert.equal(await evaluate(`${reportNode}.dataset.handler`), 'alternate');
  assert.deepEqual(await evaluate(names), collapsed);
  await evaluate(`${frame}.style.width = '400px'`);
  await waitFor(exact(reordered));
  await waitFor(expectReport('Reports: 3. Hidden: none'));
  await settle();
  assert.equal(await evaluate(report), 'Reports: 3. Hidden: none');

  const main = row('overflow-list-frame');
  await evaluate(`window.overflowBeforeReorder = Array.from(${main}.querySelectorAll('button'))`);
  await evaluate(`${node('overflow-list-swap-head')}.click()`);
  await waitFor(exact(['Duplicate', 'Edit', ...reordered.slice(2)]));
  assert.ok(await evaluate(`Array.from(${main}.querySelectorAll('button')).every((button, index) => button === window.overflowBeforeReorder[index === 0 ? 1 : index === 1 ? 0 : index])`), 'visible buttons move with their keys');
  await settle();
  assert.equal(await evaluate(report), 'Reports: 3. Hidden: none');

  const startRow = row('overflow-list-start-frame');
  const startNames = texts(startRow, 'button');
  await evaluate(`${node('overflow-list-start-frame')}.style.width = '220px'`);
  await waitFor(`${startNames}[0]?.startsWith('+') && ${startNames}.length > 1`);
  const steps = ['Step 1', 'Step 2', 'Step 3', 'Step 4', 'Step 5'];
  const [startIndicator, ...trailing] = await evaluate(startNames);
  assert.deepEqual(trailing, steps.slice(-trailing.length));
  assert.equal(startIndicator, `+${steps.length - trailing.length} more`);

  const badges = row('overflow-list-badge-frame');
  const badgeNames = texts(badges, ':scope > *');
  const allBadges = ['React', 'TypeScript', 'StyleX', 'Storybook', 'Vitest'];
  assert.equal(await evaluate(`getComputedStyle(${badges}).columnGap`), '4px');
  await evaluate(`${node('overflow-list-badge-frame')}.style.width = '170px'`);
  await waitFor(`${badgeNames}.at(-1)?.startsWith('+')`);
  const foldedBadges = await evaluate(badgeNames);
  assert.deepEqual(foldedBadges.slice(0, -1), allBadges.slice(0, foldedBadges.length - 1));
  assert.equal(foldedBadges.at(-1), `+${allBadges.length - foldedBadges.length + 1}`);
  await evaluate(`${node('overflow-list-badge-frame')}.style.width = '640px'`);
  await waitFor(matches(badgeNames, allBadges));

  const actions = ['Save', 'Edit', 'Duplicate', 'Share', 'Archive', 'Delete'];
  const capped = row('overflow-list-capped-frame');
  const toolbar = row('overflow-list-dropdown-frame');
  const ordinaryButtons = root => texts(root, 'button:not([aria-haspopup]):not([role=menuitem])');
  await send('Page.bringToFront');
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
  };
  const checkRemainderMenu = async (root, expected) => {
    const trigger = `${root}.querySelector('button[aria-haspopup=menu]')`;
    const menu = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
    await waitFor(`${trigger}?.textContent.trim() === '+${expected.length}'`);
    await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
    await press('ArrowDown', 40);
    await waitFor(`${menu}?.matches(':popover-open') && document.activeElement.textContent.trim() === ${JSON.stringify(expected[0])}`);
    assert.deepEqual(await evaluate(texts(menu, '[role=menuitem]')), expected);
    await press('Escape', 27);
    await waitFor(`!${menu}.matches(':popover-open') && document.activeElement === ${trigger}`);
  };
  await evaluate(`document.querySelector('#overflow-list-capped-toolbar .astryx-center').style.width = '740px'`);
  await settle();
  assert.deepEqual(await evaluate(ordinaryButtons(capped)), actions.slice(0, 3));
  await checkRemainderMenu(capped, actions.slice(3));

  const toolbarFrame = node('overflow-list-dropdown-frame');
  await evaluate(`${toolbarFrame}.style.width = '700px'`);
  await waitFor(matches(ordinaryButtons(toolbar), actions));
  await evaluate(`${toolbarFrame}.style.width = '200px'`);
  await waitFor(`${toolbar}.querySelector('button[aria-haspopup=menu]')`);
  const toolbarVisible = await evaluate(ordinaryButtons(toolbar));
  assert.ok(toolbarVisible.length > 0 && toolbarVisible.length < actions.length);
  assert.deepEqual(toolbarVisible, actions.slice(0, toolbarVisible.length));
  await checkRemainderMenu(toolbar, actions.slice(toolbarVisible.length));
  await evaluate(`${toolbarFrame}.style.width = '700px'`);
  await waitFor(matches(ordinaryButtons(toolbar), actions));
  assert.equal(await evaluate(`${toolbar}.querySelector('button[aria-haspopup=menu]') === null`), true);
  assert.deepEqual(exceptions, []);
  console.log('OverflowList: resize, keyed identity and notifications, start edge, badge tags, cap, and keyboard dropdowns passed');
});
