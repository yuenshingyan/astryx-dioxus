import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8268'});
  const area = "document.getElementById('context-menu-demo-area')";
  const trigger = `${area}.parentElement`;
  const surface = `${trigger}.nextElementSibling`;
  const menu = `${surface}.querySelector('[role=menu]')`;
  const open = `${surface}.matches(':popover-open')`;
  const row = n => `${menu}.querySelectorAll('[role=menuitem]')[${n}]`;
  const key = async (key, code, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code:key, windowsVirtualKeyCode:code, modifiers});
  };
  await waitFor(area);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${area}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await key('F10', 121, 8);
  await waitFor(`${open} && document.activeElement === ${row(0)}`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'Editing actions'));
  await key('ArrowDown', 40);
  await waitFor(`document.activeElement === ${row(1)}`);
  await key('Enter', 13);
  await waitFor(`!${open} && document.activeElement === ${trigger} && document.querySelector('#context-menu-examples output').textContent === 'Copy'`);
  const point = target => evaluate(`(() => {
    const r = ${target}.getBoundingClientRect();
    return {x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2)};
  })()`);
  const rightClick = async target => {
    await evaluate(`${target}.scrollIntoView({block:'center'})`);
    const coordinates = await point(target);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...coordinates, button: 'right', clickCount: 1});
    }
    return coordinates;
  };
  const {x, y} = await rightClick(area);
  await waitFor(open);
  assert.deepEqual(await evaluate(`(() => { const r = ${surface}.getBoundingClientRect(); return [r.left, r.top]; })()`), [x, y]);
  assert.equal(await evaluate(`getComputedStyle(${surface}).minInlineSize`), '160px');
  await evaluate(`${row(2)}.focus(); window.pasteClicks = 0;
    ${row(2)}.addEventListener('click', () => window.pasteClicks++)`);
  // Paste stays open, so an unguarded repeat would activate the same row again.
  for (const [i, [key, code, windowsVirtualKeyCode]] of [['Enter', 'Enter', 13], [' ', 'Space', 32]].entries()) {
    const input = {key, code, windowsVirtualKeyCode};
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...input});
    for (let repeat = 0; repeat < 2; repeat++) {
      await send('Input.dispatchKeyEvent', {type: 'keyDown', autoRepeat: true, ...input});
    }
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...input});
    assert.equal(await evaluate('window.pasteClicks'), i + 1, `${code} should activate only once per press`);
    await waitFor(`${open} && document.activeElement === ${row(2)} && document.querySelector('#context-menu-examples output').textContent === 'Paste'`);
  }
  await key('Escape', 27);
  await waitFor(`!${open} && document.activeElement === ${trigger}`);

  const surfaceFor = areaId => `document.getElementById('${areaId}').parentElement.nextElementSibling`;
  const isOpen = surface => `${surface}.matches(':popover-open')`;
  const sheet = surface => `${surface}.matches('[role=dialog][aria-modal=true]:popover-open')`;
  const bottom = surfaceFor('context-menu-document-area');
  await rightClick("document.getElementById('context-menu-document-area')");
  await waitFor(sheet(bottom));
  assert.equal(await evaluate(`${bottom}.getBoundingClientRect().bottom`), await evaluate('innerHeight'));
  const {nodes: sheetNodes} = await send('Accessibility.getFullAXTree');
  assert.ok(sheetNodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Document actions'));
  await key('End', 35);
  await key('Enter', 13);
  await waitFor(`!${isOpen(bottom)} && document.getElementById('context-menu-document-result').textContent === 'Delete document'`);
  assert.deepEqual(await evaluate(`Array.from(${bottom}.querySelectorAll('[role=menuitem]'),
    row => row.querySelector('.astryx-item__label').textContent)`),
    ['Rename document', 'Duplicate document', 'Share document', 'Delete document']);
  assert.equal(await evaluate("document.querySelector('#context-menu-bottom-sheet p').textContent"),
    'Keep a visible trigger so important actions are available without a long-press or right-click.');
  // The forced-sheet recipe also offers all actions without a context gesture.
  await evaluate("document.getElementById('context-menu-document-area').parentElement.focus()");
  await key('Tab', 9);
  const documentButton = "document.querySelector('#context-menu-bottom-sheet [data-dropdown-menu-button]')";
  assert.ok(await evaluate(`document.activeElement === ${documentButton} &&
    ${documentButton}.getBoundingClientRect().width > 0 && ${documentButton}.getBoundingClientRect().height > 0`),
    'Bottom Sheet alternate must be visible and next in the keyboard tab order');
  await key('Enter', 13);
  const documentKeyboardMenu = "document.querySelector('#context-menu-bottom-sheet .astryx-dropdown-menu')";
  await waitFor(`${isOpen(documentKeyboardMenu)} && ${documentKeyboardMenu}.contains(document.activeElement)`);
  await key('Home', 36);
  await key('Enter', 13);
  await waitFor(`!${isOpen(documentKeyboardMenu)} && document.getElementById('context-menu-document-result').textContent === 'Rename document'`);

  const inline = "document.getElementById('context-menu-nested-area')";
  const inlineTrigger = `${inline}.parentElement`;
  const nested = surfaceFor('context-menu-nested-area');
  const branch = `${nested}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const sub = `${nested}.querySelector('[data-dropdown-sub-menu]')`;
  const transitions = "document.getElementById('context-menu-transitions').textContent";
  const nestedResult = "document.getElementById('context-menu-nested-result').textContent";
  await rightClick(inline);
  await waitFor(isOpen(nested));
  assert.equal(await evaluate(`${inlineTrigger}.tagName`), 'SPAN');
  assert.equal(await evaluate(`getComputedStyle(${inlineTrigger}).textDecorationLine`), 'underline');
  assert.equal(await evaluate(`getComputedStyle(${nested}).minInlineSize`), '240px');
  await key('Enter', 13); // The first row is disabled.
  assert.equal(await evaluate(nestedResult), 'No action selected');
  await key('ArrowDown', 40);
  await key('ArrowRight', 39);
  await waitFor(`${isOpen(sub)} && ${branch}.getAttribute('aria-expanded') === 'true'`);
  await key('Escape', 27);
  await waitFor(`!${isOpen(sub)} && ${isOpen(nested)} && document.activeElement === ${branch}`);
  await key('Escape', 27);
  await waitFor(`!${isOpen(nested)} && ${transitions} === '[true, false]'`);
  await evaluate("document.getElementById('context-menu-disable').click()");
  await waitFor(`${inlineTrigger}.dataset.contextMenuDisabled === 'true'`);
  assert.ok(await evaluate(`${inline}.dispatchEvent(new MouseEvent('contextmenu', {bubbles: true, cancelable: true}))`),
    'disabled trigger must leave the browser context menu default uncanceled');
  assert.equal(await evaluate(isOpen(nested)), false);
  assert.equal(await evaluate(transitions), '[true, false]', 'disabled native-menu dispatch must not report a custom open');
  await evaluate("document.getElementById('context-menu-disable').click()");
  await waitFor(`${inlineTrigger}.dataset.contextMenuDisabled === 'false'`);

  // Exercise the named Basic fixture itself, not just the separate main demo.
  const basicArea = "document.getElementById('context-menu-basic-area')";
  const basic = surfaceFor('context-menu-basic-area');
  const basicResult = "document.getElementById('context-menu-basic-result').textContent";
  const basicPoint = await rightClick(basicArea);
  await waitFor(`${isOpen(basic)} && !${basic}.hasAttribute('data-menu-sheet')`);
  assert.deepEqual(await evaluate(`(() => {
    const r = ${basic}.getBoundingClientRect(); return [r.left, r.top];
  })()`), [basicPoint.x, basicPoint.y], 'Basic desktop menu must appear at the right-click point');
  assert.deepEqual(await evaluate(`Array.from(${basic}.querySelectorAll('[role=menuitem]'),
    row => row.querySelector('.astryx-item__label').textContent)`), ['Cut', 'Copy', 'Paste', 'Delete']);
  assert.equal(await evaluate(`${basic}.querySelectorAll('[role=separator]').length`), 1);
  await key('ArrowDown', 40);
  await key('Enter', 13);
  await waitFor(`!${isOpen(basic)} && ${basicResult} === 'Copy'`);

  // Tab reaches the visible alternative; no context-menu gesture is needed.
  await evaluate(`${basicArea}.parentElement.focus()`);
  await key('Tab', 9);
  const basicAlternate = "document.querySelector('#context-menu-basic [data-dropdown-menu-button]')";
  assert.ok(await evaluate(`document.activeElement === ${basicAlternate} &&
    ${basicAlternate}.getClientRects().length > 0`), 'Basic actions must have a visible keyboard-reachable alternate trigger');
  await key('Enter', 13);
  const alternateMenu = "document.querySelector('#context-menu-basic .astryx-dropdown-menu')";
  await waitFor(`${isOpen(alternateMenu)} && ${alternateMenu}.contains(document.activeElement)`);
  await key('End', 35);
  await key('Enter', 13);
  await waitFor(`!${isOpen(alternateMenu)} && ${basicResult} === 'Delete'`);

  const viewport = (width, height) => send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await viewport(650, 650);
  await waitFor("matchMedia('(pointer: coarse)').matches && innerWidth === 650");
  const hold = async (areaId, condition) => {
    const target = `document.getElementById('${areaId}')`;
    await evaluate(`${target}.scrollIntoView({block:'center'})`);
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [await point(target)]});
    await waitFor(condition);
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
    await waitFor(condition);
  };
  // Test the assigned main Showcase target, not only the separate Basic recipe.
  await hold('context-menu-demo-area', sheet(surface));
  assert.deepEqual(await evaluate(`Array.from(${menu}.querySelectorAll('[role=menuitem]'),
    row => row.querySelector('.astryx-item__label').textContent)`), ['Cut', 'Copy', 'Paste']);
  assert.equal(await evaluate(`${surface}.getBoundingClientRect().bottom`), 650);
  await key('Home', 36);
  await key('Enter', 13);
  await waitFor(`!${open} && document.getElementById('context-menu-demo-result').textContent === 'Cut'`);
  await viewport(850, 650);
  await waitFor('innerWidth === 850 && innerHeight === 650');
  await hold('context-menu-demo-area', `${open} && !${surface}.hasAttribute('data-menu-sheet')`);
  await key('Escape', 27);
  await waitFor(`!${open}`);
  await viewport(650, 650);
  await waitFor('innerWidth === 650 && innerHeight === 650');

  await hold('context-menu-document-area', sheet(bottom));
  assert.equal(await evaluate(`${bottom}.getBoundingClientRect().bottom`), 650,
    'Explicit Bottom Sheet remains a sheet for compact-touch invocation');
  await key('Home', 36);
  await key('ArrowDown', 40);
  await key('ArrowDown', 40);
  await key('Enter', 13);
  await waitFor(`!${isOpen(bottom)} && document.getElementById('context-menu-document-result').textContent === 'Share document'`);

  await hold('context-menu-nested-area', sheet(nested));
  await key('Tab', 9);
  assert.ok(await evaluate(`${nested}.contains(document.activeElement) && ${inlineTrigger}.inert`));
  await key('ArrowDown', 40);
  await key('Enter', 13);
  await waitFor(`${sub}.hasAttribute('data-dropdown-drilled') && !${isOpen(sub)} && ${branch}.hidden`);
  assert.equal(await evaluate(`${nested}.querySelector('h3').textContent.trim()`), 'Export');
  await key('ArrowDown', 40);
  assert.ok(await evaluate(`document.activeElement.hasAttribute('data-dropdown-back')`));
  await key('Enter', 13);
  await waitFor(`!${sub}.hasAttribute('data-dropdown-drilled') && document.activeElement === ${branch}`);
  await key('ArrowRight', 39);
  await waitFor(`${sub}.hasAttribute('data-dropdown-drilled')`);
  await key('Enter', 13);
  await waitFor(`!${isOpen(nested)} && !${inlineTrigger}.inert && ${nestedResult} === 'Text file' &&
    ${transitions} === '[true, false, true, false]'`);

  // Default compact-touch Basic path selects a row from the long-press sheet.
  await hold('context-menu-basic-area', sheet(basic));
  await key('Home', 36);
  await key('Enter', 13);
  await waitFor(`!${isOpen(basic)} && ${basicResult} === 'Cut'`);

  // Important mobile document actions also retain a visible, tappable route.
  const documentAlternate = "document.querySelector('#context-menu-bottom-sheet [data-dropdown-menu-button]')";
  await evaluate(`${documentAlternate}.scrollIntoView({block:'center'})`);
  assert.ok(await evaluate(`${documentAlternate}.getClientRects().length > 0`));
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [await point(documentAlternate)]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  const documentAlternateMenu = "document.querySelector('#context-menu-bottom-sheet .astryx-dropdown-menu')";
  await waitFor(isOpen(documentAlternateMenu));
  // Pointer-open dropdowns need not move keyboard focus into their rows.
  // Complete this mobile route with a second tap, rather than sending keys
  // to whichever element was focused before the touch gesture.
  const renameRow = `${documentAlternateMenu}.querySelector('[role=menuitem]')`;
  assert.equal(await evaluate(`${renameRow}.querySelector('.astryx-item__label').textContent`), 'Rename document');
  const renamePoint = await point(renameRow);
  await waitFor(`${renameRow}.contains(document.elementFromPoint(${renamePoint.x}, ${renamePoint.y}))`);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [renamePoint]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitFor(`!${isOpen(documentAlternateMenu)} && document.getElementById('context-menu-document-result').textContent === 'Rename document'`);

  await viewport(850, 450);
  await waitFor('innerWidth === 850 && innerHeight === 450');
  await hold('context-menu-basic-area', sheet(basic));
  await key('Escape', 27);
  await waitFor(`!${isOpen(basic)}`);
  await viewport(850, 650);
  await waitFor('innerWidth === 850 && innerHeight === 650');
  await hold('context-menu-basic-area', `${isOpen(basic)} && !${basic}.hasAttribute('data-menu-sheet')`);
  await key('Escape', 27);
  await waitFor(`!${isOpen(basic)}`);
  await evaluate("document.getElementById('context-menu-basic').style.setProperty('--astryx-breakpoint-md', '900px')");
  await hold('context-menu-basic-area', sheet(basic));
  // Tapping the backdrop dismisses the modal without selecting a row.
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x: 10, y: 10}]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitFor(`!${isOpen(basic)} && ${basicResult} === 'Cut'`);
  assert.deepEqual(exceptions, []);
  console.log('ContextMenu: cursor and keyboard invocation, adaptive touch and forced sheet, drill-in, flyout, disabled and transitions passed');
});
