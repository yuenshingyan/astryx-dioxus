import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8282'});
  const byId = id => `document.getElementById('${id}')`;
  const trigger = id => `${byId(id)}.querySelector('[data-dropdown-menu-button]')`;
  const controlled = node => `document.getElementById(${node}.getAttribute('aria-controls'))`;
  const focused = node => `document.activeElement === ${node}`;
  const press = async (key, code, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode, modifiers});
    }
  };
  const openRoot = async button => {
    await evaluate(`${button}.scrollIntoView({block:'center'}); ${button}.focus()`);
    await press('ArrowDown', 'ArrowDown', 40);
    await waitFor(`${controlled(button)}.matches(':popover-open')`);
  };
  const flyoutButton = trigger('submenu-flyout-example');
  const row = byId('submenu-resources');
  const panel = controlled(row);
  const open = `${panel}.matches(':popover-open')`;
  const output = `${byId('submenu-flyout-example')}.querySelector('output')`;
  await waitFor(`${row}?.dataset.mounted === 'true'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await openRoot(flyoutButton);
  assert.equal(await evaluate(`${output}.textContent`), '', 'mounting and opening the root do not report a child transition');
  assert.ok(await evaluate(`${row}.classList.contains('submenu-host-class') && ${row}.style.getPropertyValue('--submenu-host-marker').trim() === 'preserved' && ${row}.getAttribute('aria-description') === 'Caller row description'`),
    'class, style and caller ARIA attributes reach the same row delivered to onmounted');

  // Entering the flyout cancels the first hide timer. Leaving again must
  // schedule a fresh hide, and both transitions only report once.
  await evaluate(`${row}.dispatchEvent(new PointerEvent('pointermove', {bubbles:true, pointerType:'mouse'}));
    ${row}.dispatchEvent(new PointerEvent('pointerover', {bubbles:true, pointerType:'mouse'}))`);
  assert.ok(await evaluate(`document.querySelector('[data-testid="resources-row"]') === ${row} && ${focused(row)}`));
  await waitFor(`${open} && ${output}.textContent === '+'`);
  assert.equal(await evaluate(`${panel}.dataset.testid`), 'resources-menu');
  assert.ok(await evaluate(`${panel}.getBoundingClientRect().width > 240 && ${panel}.getBoundingClientRect().left >= ${row}.getBoundingClientRect().right - 1`));
  const leave = (from, to = 'document.body') => `${from}.dispatchEvent(new PointerEvent('pointerout', {bubbles:true, pointerType:'mouse', relatedTarget:${to}}))`;
  const visibleAt = delay => `new Promise(resolve => setTimeout(() => resolve(${open}), ${delay}))`;
  await evaluate(`${leave(row)}; ${panel}.dispatchEvent(new PointerEvent('pointerover', {bubbles:true, pointerType:'mouse'}))`);
  assert.equal(await evaluate(visibleAt(550)), true);
  assert.equal(await evaluate(`${leave(panel)}; ${visibleAt(100)}`), true);
  await waitFor(`!${open} && ${output}.textContent === '+-'`);

  await evaluate(`${row}.dispatchEvent(new PointerEvent('pointerover', {bubbles:true, pointerType:'mouse'}))`);
  await waitFor(open);
  await evaluate(`new Promise(resolve => setTimeout(resolve, 510))`);
  await evaluate(`${row}.dispatchEvent(new MouseEvent('click', {bubbles:true, cancelable:true, detail:1}))`);
  await waitFor(`!${open} && ${output}.textContent === '+-+-'`);

  // A disabled click is spent; an enabled caller still receives clicks but
  // not the keys owned by the submenu.
  await evaluate(`${byId('submenu-unavailable')}.click()`);
  for (const [key, code, number] of [['Enter', 'Enter', 13], [' ', 'Space', 32], ['ArrowRight', 'ArrowRight', 39]]) {
    await evaluate(`${byId('submenu-unavailable')}.focus()`);
    await press(key, code, number);
    assert.ok(await evaluate(`${byId('submenu-unavailable')}.getAttribute('aria-expanded') === 'false' && ${output}.dataset.clicks === '1' && ${output}.dataset.keys === '0'`),
      `disabled ${code} cannot open or reach caller handlers`);
    const before = await evaluate(`${output}.textContent`);
    await evaluate(`${row}.focus()`);
    await press(key, code, number);
    await waitFor(`${open} && ${panel}.contains(document.activeElement) && ${output}.textContent === ${JSON.stringify(before + '+')}`);
    assert.equal(await evaluate(`${output}.dataset.keys`), '0', `${code} is spent before the caller key handler`);
    await press('Escape', 'Escape', 27);
    await waitFor(`!${open} && ${focused(row)} && ${output}.textContent === ${JSON.stringify(before + '+-')}`);
  }
  assert.deepEqual(await evaluate(`[${output}.dataset.clicks, ${output}.dataset.keys, ${byId('submenu-unavailable')}.getAttribute('aria-expanded')]`), ['1', '0', 'false']);
  await evaluate(`${row}.dispatchEvent(new KeyboardEvent('keydown', {key:'F6', bubbles:true, cancelable:true}))`);
  await waitFor(`${output}.dataset.keys === '1'`);
  const beforeClick = await evaluate(`${output}.textContent`);
  await evaluate(`${row}.click()`);
  await waitFor(`${open} && ${output}.dataset.clicks === '2' && ${output}.textContent === ${JSON.stringify(beforeClick + '+')}`);
  assert.equal(await evaluate(`${row}.getAttribute('aria-expanded')`), 'true',
    'caller preventDefault/stopPropagation cannot overwrite the already-completed open');
  // Native root dismissal bypasses the root controller's hide() helper;
  // it must still reset the child state and report the close exactly once.
  await evaluate(`${controlled(flyoutButton)}.hidePopover()`);
  await waitFor(`!${controlled(flyoutButton)}.matches(':popover-open') && !${open} && ${row}.getAttribute('aria-expanded') === 'false' && !${panel}.hasAttribute('data-sub-menu-open') && ${output}.textContent === ${JSON.stringify(beforeClick + '+-')}`);

  // Move the same menu to the viewport's inline-end edge: its wide child
  // must remain viewport-bounded and flip clear of the parent row.
  await evaluate(`${flyoutButton}.style.cssText += ';position:fixed;top:30%;right:8px'`);
  await openRoot(flyoutButton);
  await evaluate(`${row}.focus()`);
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(open);
  assert.ok(await evaluate(`(() => {
    const bounds = ${panel}.getBoundingClientRect();
    return bounds.left >= 0 && bounds.right <= ${row}.getBoundingClientRect().left + 1;
  })()`));
  await press('Escape', 'Escape', 27);
  await press('Escape', 'Escape', 27);

  await send('Emulation.setDeviceMetricsOverride', {width:220, height:900, deviceScaleFactor:1, mobile:false});
  await openRoot(flyoutButton);
  await evaluate(`${row}.focus()`);
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(open);
  assert.ok(await evaluate(`(() => {
    const bounds = ${panel}.getBoundingClientRect();
    return bounds.width < 240 && bounds.left >= 0 && bounds.right <= innerWidth;
  })()`));
  await press('Escape', 'Escape', 27);
  await press('Escape', 'Escape', 27);
  await send('Emulation.setDeviceMetricsOverride', {width:1200, height:1600, deviceScaleFactor:1, mobile:false});

  // RTL swaps both logical placement and open/close arrows. Exercise the
  // default inline-end side and a forced viewport flip, not just containment.
  await evaluate(`${byId('submenu-flyout-example')}.dir = 'rtl'`);
  for (const flipped of [false, true]) {
    await evaluate(`${flyoutButton}.style.cssText += ';position:fixed;top:30%;${flipped ? 'left:8px;right:auto' : 'right:8px;left:auto'}'`);
    await openRoot(flyoutButton);
    await evaluate(`${row}.focus()`);
    await press('ArrowLeft', 'ArrowLeft', 37);
    await waitFor(`${open} && ${panel}.contains(document.activeElement)`);
    assert.ok(await evaluate(`document.activeElement === ${panel}.querySelector('[role=menuitem]:not([data-dropdown-back])')`),
      'RTL opening focuses the first child row');
    const bounds = await evaluate(`(() => {
      const child = ${panel}.getBoundingClientRect();
      const parent = ${row}.getBoundingClientRect();
      return {left:child.left, right:child.right, parentLeft:parent.left, parentRight:parent.right};
    })()`);
    assert.ok(bounds.left >= 0 && bounds.right <= 1200, 'RTL flyout remains viewport bounded');
    assert.ok(flipped ? bounds.left >= bounds.parentRight - 1 : bounds.right <= bounds.parentLeft + 1,
      `RTL ${flipped ? 'auto-flips to inline-start' : 'opens inline-end'}`);
    await press('ArrowRight', 'ArrowRight', 39);
    await waitFor(`!${open} && ${focused(row)}`);
    assert.ok(await evaluate(`${controlled(flyoutButton)}.matches(':popover-open')`), 'close arrow closes only the child');
    await press('Escape', 'Escape', 27);
  }

  // Row host mutations must not leak into the separately identified menu.
  await evaluate(`${row}.setAttribute('data-closure-marker', 'row')`);
  assert.ok(await evaluate(`document.querySelector('[data-testid="resources-row"]') === ${row} && document.querySelector('[data-testid="resources-menu"]') === ${panel} && !${panel}.hasAttribute('data-closure-marker')`));

  const drillButton = trigger('submenu-drill-example');
  const drillRoot = controlled(drillButton);
  const projects = `${drillRoot}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const projectPanel = controlled(projects);
  const favorites = `${projectPanel}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const favoritePanel = controlled(favorites);
  const checkbox = `${favoritePanel}.querySelector('[role=menuitemcheckbox]')`;
  await openRoot(drillButton);
  await press('Enter', 'Enter', 13);
  await waitFor(`${focused(favorites)} && ${projectPanel}.hasAttribute('data-dropdown-drilled') && !${projectPanel}.matches(':popover-open') && ${projects}.hidden`);
  assert.equal(await evaluate(`${projectPanel}.querySelector('[data-dropdown-back]').textContent`), 'Back to Preferences');
  assert.ok(await evaluate(`${projectPanel}.closest(':popover-open') === ${drillRoot} && ${drillRoot}.matches(':popover-open')`),
    'first drill-in replaces rows inside the existing root surface');
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(focused(checkbox));
  assert.ok(await evaluate(`${favoritePanel}.closest(':popover-open') === ${drillRoot} && !${favoritePanel}.matches(':popover-open') && ${favorites}.hidden`),
    'nested drill-in stays in the same surface and hides the previous rows');
  assert.equal(await evaluate(`${favoritePanel}.querySelector('[data-dropdown-back]').textContent`), 'Back to Projects');
  await press('ArrowUp', 'ArrowUp', 38);
  await press('Enter', 'Enter', 13);
  await waitFor(focused(favorites));
  await press('ArrowLeft', 'ArrowLeft', 37);
  await waitFor(focused(projects));
  await press('Enter', 'Enter', 13);
  await waitFor(focused(favorites));
  await press('Enter', 'Enter', 13);
  await waitFor(focused(checkbox));
  await press('Enter', 'Enter', 13);
  // Checkbox rows keep the menu open by default; selection is not a leaf
  // command that dismisses the stack. Unwind each drilled view explicitly.
  await waitFor(`${checkbox}.getAttribute('aria-checked') === 'true'`);
  assert.ok(await evaluate(`${drillRoot}.matches(':popover-open') && ${favoritePanel}.hasAttribute('data-dropdown-drilled') && ${focused(checkbox)}`));
  await press('Escape', 'Escape', 27);
  await waitFor(focused(favorites));
  await press('Escape', 'Escape', 27);
  await waitFor(focused(projects));
  await press('Escape', 'Escape', 27);
  await waitFor(`!${drillRoot}.matches(':popover-open')`);
  const drillOutput = byId('submenu-drill-visibility');
  await waitFor(`${drillOutput}.textContent === '+-+-'`);
  await openRoot(drillButton);
  await press('Enter', 'Enter', 13);
  await waitFor(`${focused(favorites)} && ${drillOutput}.textContent === '+-+-+'`);
  await evaluate(`${drillRoot}.hidePopover()`);
  await waitFor(`!${drillRoot}.matches(':popover-open') && ${projects}.getAttribute('aria-expanded') === 'false' && !${projectPanel}.hasAttribute('data-dropdown-drilled') && !${projectPanel}.hasAttribute('data-sub-menu-open') && ${drillOutput}.textContent === '+-+-+-'`);

  const dialogButton = trigger('submenu-dialog-example');
  const labelRow = `${controlled(dialogButton)}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const dialog = controlled(labelRow);
  const list = `${dialog}.querySelector('[data-testid="labels-menu"]')`;
  const field = `${dialog}.querySelector('input')`;
  const footer = `${dialog}.querySelector('[data-sub-menu-region=footer] button')`;
  await openRoot(dialogButton);
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(`${dialog}.matches(':popover-open') && document.activeElement.textContent === 'Design'`);
  assert.ok(await evaluate(`${labelRow}.getAttribute('aria-haspopup') === 'dialog' && ${dialog}.getAttribute('aria-modal') === 'true' && ${dialog}.getAttribute('aria-label') === 'Choose label' && ${list}.getAttribute('aria-label') === 'Choose label' && !${list}.contains(${field}) && !${list}.contains(${footer})`));
  assert.equal(await evaluate(`${dialog}.getAttribute('role')`), 'dialog');
  const {nodes: dialogNodes} = await send('Accessibility.getFullAXTree');
  const exposedDialogs = dialogNodes.filter(node => !node.ignored && node.role?.value === 'dialog');
  assert.ok(exposedDialogs.some(node => node.name?.value === 'Choose label'),
    `modal dialog is exposed with the trigger name; exposed dialogs: ${JSON.stringify(exposedDialogs.map(node => ({
      name: node.name, backendDOMNodeId: node.backendDOMNodeId,
    })))}`);
  await press('Tab', 'Tab', 9);
  await waitFor(focused(footer));
  await press('Tab', 'Tab', 9);
  await waitFor(focused(field));
  await press('Tab', 'Tab', 9);
  await waitFor(focused(list));
  await press('Tab', 'Tab', 9, 8);
  await waitFor(focused(field));
  await press('Tab', 'Tab', 9, 8);
  await waitFor(focused(footer));
  await press('Escape', 'Escape', 27);
  await waitFor(`!${dialog}.matches(':popover-open') && ${focused(labelRow)}`);
  assert.ok(await evaluate(`${dialog}.getAttribute('aria-labelledby') === ${labelRow}.id && ${list}.getAttribute('aria-labelledby') === ${labelRow}.id && !${dialog}.hasAttribute('aria-label') && !${list}.hasAttribute('aria-label') && !${labelRow}.inert`),
    'closing restores both naming references and the trigger interactivity');
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(`${dialog}.matches(':popover-open')`);
  await evaluate(`${field}.focus(); ${dialog}.dispatchEvent(new PointerEvent('pointerover', {bubbles:true, pointerType:'mouse'})); ${field}.blur()`);
  assert.equal(await evaluate(`new Promise(resolve => setTimeout(() => resolve(${dialog}.matches(':popover-open')), 250))`), true,
    'focus leaving alone does not close a pointer-occupied dialog');
  await evaluate(`${field}.focus(); ${leave(field)}`);
  assert.equal(await evaluate(`new Promise(resolve => setTimeout(() => resolve(${dialog}.matches(':popover-open') && ${focused(field)}), 250))`), true);
  await evaluate(`${field}.blur()`);
  await waitFor(`!${dialog}.matches(':popover-open')`);
  await evaluate(`${labelRow}.focus()`);
  await press('Escape', 'Escape', 27);

  // A change in media state between opening the root and activating its
  // adaptive child takes effect only on the next root open.
  const adaptiveButton = trigger('dropdown-sub-menu-examples');
  const adaptiveRow = `${controlled(adaptiveButton)}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const adaptivePanel = controlled(adaptiveRow);
  await openRoot(adaptiveButton);
  await send('Emulation.setTouchEmulationEnabled', {enabled:true, maxTouchPoints:1});
  await waitFor(`matchMedia('(pointer: coarse)').matches`);
  await evaluate(`${adaptiveRow}.focus()`);
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(`${adaptivePanel}.matches(':popover-open')`);
  await press('Escape', 'Escape', 27);
  await press('Escape', 'Escape', 27);
  await openRoot(adaptiveButton);
  const point = await evaluate(`(() => {
    const {left, top, width, height} = ${adaptiveRow}.getBoundingClientRect();
    return {x:left + width / 2, y:top + height / 2, id:1};
  })()`);
  await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[point]});
  await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  await waitFor(`${adaptivePanel}.hasAttribute('data-dropdown-drilled') && !${adaptivePanel}.matches(':popover-open')`);
  await press('Escape', 'Escape', 27);
  await waitFor(focused(adaptiveRow));
  assert.deepEqual(exceptions, []);
  console.log('Dropdown submenu: hover timers, trigger contract, viewport positioning, drill-in, modal focus and adaptive touch');
});
