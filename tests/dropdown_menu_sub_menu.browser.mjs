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
  await evaluate(`${byId('submenu-unavailable')}.click(); ${row}.focus()`);
  await press(' ', 'Space', 32);
  await waitFor(`${open} && document.activeElement.getAttribute('role') === 'menuitem' && ${panel}.contains(document.activeElement)`);
  await press('Escape', 'Escape', 27);
  await waitFor(`!${open} && ${focused(row)}`);
  assert.deepEqual(await evaluate(`[${output}.dataset.clicks, ${output}.dataset.keys, ${byId('submenu-unavailable')}.getAttribute('aria-expanded')]`), ['1', '0', 'false']);
  await evaluate(`${row}.click()`);
  await waitFor(`${open} && ${output}.dataset.clicks === '2'`);
  await press('Escape', 'Escape', 27);
  await press('Escape', 'Escape', 27);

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
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(focused(checkbox));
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

  const dialogButton = trigger('submenu-dialog-example');
  const labelRow = `${controlled(dialogButton)}.querySelector('[data-dropdown-sub-menu-trigger]')`;
  const dialog = controlled(labelRow);
  const list = `${dialog}.querySelector('[data-testid="labels-menu"]')`;
  const field = `${dialog}.querySelector('input')`;
  const footer = `${dialog}.querySelector('[data-sub-menu-region=footer] button')`;
  await openRoot(dialogButton);
  await press('ArrowRight', 'ArrowRight', 39);
  await waitFor(`${dialog}.matches(':popover-open') && document.activeElement.textContent === 'Design'`);
  assert.ok(await evaluate(`${labelRow}.getAttribute('aria-haspopup') === 'dialog' && ${dialog}.getAttribute('aria-modal') === 'true' && ${dialog}.getAttribute('aria-labelledby') === ${labelRow}.id && !${list}.contains(${field}) && !${list}.contains(${footer})`));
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
  await press('ArrowRight', 'ArrowRight', 39);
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
