import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Deterministic controller/DOM tests complement dropdown_menu's trusted mouse/key
// input and dropdown_menu_link_rows' actual browser-created destination tabs.
// Synthetic touch/pen events do not attest to physical-device gesture arbitration.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8293'});
  await waitFor("document.querySelector('#dropdown-menu-actions [aria-haspopup=menu]')");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  // Close the initially-open preview through its controller.
  await waitFor("document.querySelector('#dropdown-menu-showcase [role=menu]')?.matches(':popover-open')");
  assert.deepEqual(await evaluate(`(() => {
    const region = document.getElementById('dropdown-menu-showcase');
    const menu = region.querySelector('[role=menu]');
    const trigger = document.getElementById(menu.getAttribute('aria-labelledby'));
    return [region.querySelector('h3').textContent, trigger.textContent.trim(),
      trigger.getAttribute('aria-expanded'), menu.contains(document.activeElement),
      [...menu.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim()),
      document.querySelector('#dropdown-menu-actions button').getAttribute('aria-expanded')];
  })()`), ['DropdownMenu', 'Actions', 'true', false, ['Edit', 'Duplicate', 'Delete'], 'false'],
  'preview alone starts open without taking focus; ordinary Actions retains the closed API default');
  await evaluate(`document.querySelector('#dropdown-menu-showcase [role=menu]')?.dispatchEvent(
    new KeyboardEvent('keydown', {key: 'Escape', bubbles: true, cancelable: true}))`);
  await waitFor("!document.querySelector('#dropdown-menu-showcase [role=menu]')?.matches(':popover-open')");

  const results = await evaluate(`(() => {
    const region = document.getElementById('dropdown-menu-actions');
    const trigger = region.querySelector('button');
    const menu = document.getElementById(trigger.getAttribute('aria-controls'));
    trigger.scrollIntoView({block: 'center'});
    const rect = node => {
      const r = node.getBoundingClientRect();
      return {x: r.left + r.width / 2, y: r.top + r.height / 2};
    };
    let pointerId = 800;
    const pointer = (type, node, point, pointerType) => node.dispatchEvent(new PointerEvent(type, {
      bubbles: true, cancelable: true, isPrimary: true, pointerId, pointerType,
      button: 0, buttons: type === 'pointerup' || type === 'pointercancel' ? 0 : 1,
      clientX: point.x, clientY: point.y,
    }));
    const open = () => menu.matches(':popover-open');
    const close = () => menu.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Escape', bubbles: true, cancelable: true,
    }));
    const first = menu.querySelector('[role=menuitem]');
    const last = menu.querySelector('[role=menuitem]:last-child');
    let firstClicks = 0;
    let lastClicks = 0;
    const countFirst = () => firstClicks++;
    const countLast = () => lastClicks++;
    first.addEventListener('click', countFirst);
    last.addEventListener('click', countLast);

    // Clock seam: execute the real controller's scheduled callback only at its
    // deadline. Other page timers retain their native implementation.
    const nativeSet = window.setTimeout;
    const nativeClear = window.clearTimeout;
    const timers = new Map();
    let now = 0;
    let serial = -1;
    window.setTimeout = (callback, delay, ...args) => {
      if (delay !== 150 && delay !== 500) return nativeSet(callback, delay, ...args);
      const id = serial--;
      timers.set(id, {at: now + delay, callback: () => callback(...args)});
      return id;
    };
    window.clearTimeout = id => timers.delete(id) || nativeClear(id);
    const advance = ms => {
      now += ms;
      for (const [id, timer] of [...timers]) {
        if (timer.at <= now) { timers.delete(id); timer.callback(); }
      }
    };
    const result = {immediate: [], handoff: [], scroller: [], explicit: []};
    const savedStyle = region.getAttribute('style');
    const savedPresentation = menu.dataset.menuPresentation;
    const spacer = document.createElement('div');
    spacer.style.height = '600px';
    try {
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        result.immediate.push(open());
        const at = rect(first);
        pointer('pointermove', first, at, kind); // first delivered sample
        pointer('pointermove', first, {x: at.x + 9, y: at.y}, kind);
        const below = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, {x: at.x + 9, y: at.y}, kind);
        result.handoff.push([below, firstClicks, open()]);
        close();

        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        const next = rect(first);
        pointer('pointermove', first, next, kind);
        pointer('pointermove', first, {x: next.x + 10, y: next.y}, kind);
        const atThreshold = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, {x: next.x + 10, y: next.y}, kind);
        result.handoff.push([atThreshold, firstClicks, open()]);
      }

      region.style.cssText += ';overflow-y:auto;max-height:160px';
      region.append(spacer);
      trigger.scrollIntoView({block: 'center'});
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        const before = open();
        advance(149);
        const early = open();
        advance(1);
        result.scroller.push([before, early, open()]);
        pointer('pointercancel', trigger, rect(trigger), kind);
        close();
        // A scroll-sized drift before the deadline cancels the pending open.
        ++pointerId;
        const at = rect(trigger);
        pointer('pointerdown', trigger, at, kind);
        pointer('pointermove', trigger, {x: at.x, y: at.y + 14}, kind);
        advance(150);
        result.scroller.push([open(), timers.size]);
        pointer('pointercancel', trigger, at, kind);
      }
      spacer.remove();
      if (savedStyle === null) region.removeAttribute('style');
      else region.setAttribute('style', savedStyle);

      // Change only the controller input; SSR separately verifies that an
      // explicit Popover prop publishes this value, unlike the omitted prop.
      menu.dataset.menuPresentation = 'popover';
      for (const kind of ['touch', 'pen']) {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), kind);
        advance(499);
        const early = open();
        advance(1);
        const held = open();
        const at = rect(first);
        pointer('pointermove', first, at, kind);
        const highlighted = first.hasAttribute('data-menu-held');
        pointer('pointerup', first, at, kind);
        result.explicit.push([early, held, highlighted, firstClicks, open()]);
      }
      menu.dataset.menuPresentation = savedPresentation;

      // Release hit testing, not the last highlighted row, determines action.
      ++pointerId;
      pointer('pointerdown', trigger, rect(trigger), 'mouse');
      pointer('pointermove', first, rect(first), 'mouse');
      const litFirst = first.hasAttribute('data-menu-held');
      pointer('pointermove', last, rect(last), 'mouse');
      result.mouse = [litFirst, !first.hasAttribute('data-menu-held'), last.hasAttribute('data-menu-held')];
      pointer('pointerup', first, rect(first), 'mouse');
      result.mouse.push(firstClicks, lastClicks, open());

      const outside = document.getElementById('dropdown-menu-after');
      let outsideClicks = 0;
      const countOutside = () => outsideClicks++;
      outside.addEventListener('click', countOutside);
      try {
        ++pointerId;
        pointer('pointerdown', trigger, rect(trigger), 'mouse');
        pointer('pointermove', first, rect(first), 'mouse');
        pointer('pointerup', outside, rect(outside), 'mouse');
        const dismissed = !open();
        outside.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail: 1}));
        const trailing = outsideClicks;
        ++pointerId;
        pointer('pointerdown', outside, rect(outside), 'mouse');
        pointer('pointerup', outside, rect(outside), 'mouse');
        outside.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail: 1}));
        result.dismissal = [dismissed, trailing, outsideClicks];
      } finally { outside.removeEventListener('click', countOutside); }
      return result;
    } finally {
      pointer('pointercancel', trigger, rect(trigger), 'mouse');
      close();
      window.setTimeout = nativeSet;
      window.clearTimeout = nativeClear;
      spacer.remove();
      menu.dataset.menuPresentation = savedPresentation;
      if (savedStyle === null) region.removeAttribute('style');
      else region.setAttribute('style', savedStyle);
      first.removeEventListener('click', countFirst);
      last.removeEventListener('click', countLast);
    }
  })()`);
  assert.deepEqual(results.immediate, [true, true], 'omitted presentation opens touch and pen on down');
  assert.deepEqual(results.handoff, [
    [false, 0, true], [true, 1, false], [false, 1, true], [true, 2, false],
  ], '9px does not highlight or select; 10px highlights and selects on release');
  assert.deepEqual(results.scroller, [
    [false, false, true], [false, 0], [false, false, true], [false, 0],
  ], 'scroll-view opens at 150ms, not 149ms; pre-open drift cancels timer');
  assert.deepEqual(results.explicit, [
    [false, true, true, 3, false], [false, true, true, 4, false],
  ], 'explicit popover opens at 500ms, not 499ms; entering menu tracks without 10px handoff');
  assert.deepEqual(results.mouse, [true, true, true, 5, 0, false],
    'held highlight follows movement, but release selects the hit-tested row');
  assert.deepEqual(results.dismissal, [true, 0, 1],
    'outside drag release dismisses; trailing click is swallowed; new press is not');
  // Named recipes: assert their actual mounted output, not a reconstruction.
  assert.deepEqual(await evaluate(`(() => {
    const list = document.querySelector('#dropdown-menu-actions [role=menu]');
    return [...list.children].map(node => [node.getAttribute('role'),
      node.textContent.trim(), node.dataset.variant === 'destructive']);
  })()`), [
    ['menuitem', 'Edit', false], ['menuitem', 'Duplicate', false],
    ['menuitem', 'Move to folder', false], ['menuitem', 'Archive', false],
    ['separator', '', false], ['menuitem', 'Delete', true],
  ], 'Actions divider separates safe rows from the destructive Delete row');

  const icon = `document.querySelector('#dropdown-menu-no-chevron button')`;
  assert.deepEqual(await evaluate(`(() => {
    const button = ${icon};
    return [button.getAttribute('aria-label'), button.dataset.iconOnly,
      !!button.querySelector('.astryx-button__label'),
      !!button.querySelector('.astryx-dropdown-menu__trigger-icons'),
      button.textContent.trim(), button.getAttribute('aria-expanded')];
  })()`), ['More actions', 'true', false, false, '⋯', 'false'],
  'Icon Trigger has an accessible name but neither visible label nor chevron');
  await evaluate(`${icon}.scrollIntoView({block:'center'}); ${icon}.click()`);
  await waitFor(`${icon}.getAttribute('aria-expanded') === 'true'`);
  const {nodes: iconNodes} = await send('Accessibility.getFullAXTree');
  assert.ok(iconNodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'More actions'),
    'icon-only trigger names its open menu');
  await evaluate(`document.getElementById(${icon}.getAttribute('aria-controls')).dispatchEvent(
    new KeyboardEvent('keydown', {key:'Escape', bubbles:true, cancelable:true}))`);
  await waitFor(`${icon}.getAttribute('aria-expanded') === 'false'`);

  // Permissions and titled categories are checked on the named recipes, not
  // surrogate fixtures. Opening is driven by trusted keyboard input below.
  const recipePress = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  const disabledTrigger = `document.querySelector('#dropdown-menu-disabled button')`;
  const disabledMenu = `document.getElementById(${disabledTrigger}.getAttribute('aria-controls'))`;
  const feedback = `document.querySelector('#dropdown-menu-sections + output')`;
  await evaluate(`${disabledTrigger}.scrollIntoView({block:'center'}); ${disabledTrigger}.focus()`);
  await recipePress('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${disabledMenu}.matches(':popover-open') && document.activeElement.textContent.trim() === 'Invite member'`);
  assert.deepEqual(await evaluate(`(() => {
    const region = document.getElementById('dropdown-menu-disabled');
    return [region.querySelector('h3').textContent, region.querySelector('p').textContent,
      [...${disabledMenu}.children].map(row => [row.getAttribute('role'), row.textContent.trim(),
        row.getAttribute('aria-disabled') === 'true'])];
  })()`), ['DropdownMenu — Disabled',
    'Ownership transfer and team deletion require administrator permission.', [
      ['menuitem', 'Invite member', false], ['menuitem', 'Edit roles', false],
      ['separator', '', false], ['menuitem', 'Transfer ownership', true],
      ['menuitem', 'Delete team', true],
    ]], 'permission explanation and enabled/disabled action rows match the named recipe');
  const beforeDisabled = await evaluate(`${feedback}.textContent`);
  for (const label of ['Transfer ownership', 'Delete team']) {
    await evaluate(`[...${disabledMenu}.querySelectorAll('[role=menuitem]')]
      .find(row => row.textContent.trim() === ${JSON.stringify(label)}).focus()`);
    await recipePress('Enter', 'Enter', 13);
    assert.deepEqual(await evaluate(`[${disabledMenu}.matches(':popover-open'), ${feedback}.textContent]`),
      [true, beforeDisabled], 'permission-disabled Enter neither selects nor dismisses');
    await evaluate(`document.activeElement.click()`);
    assert.deepEqual(await evaluate(`[${disabledMenu}.matches(':popover-open'), ${feedback}.textContent]`),
      [true, beforeDisabled], 'permission-disabled click neither selects nor dismisses');
  }
  await evaluate(`${disabledMenu}.querySelector('[role=menuitem]').focus()`);
  await recipePress('Enter', 'Enter', 13);
  await waitFor(`!${disabledMenu}.matches(':popover-open') && ${feedback}.textContent === 'Last action: Invite member'`);

  const sectionsTrigger = `document.querySelector('#dropdown-menu-sections button')`;
  const sectionsMenu = `document.getElementById(${sectionsTrigger}.getAttribute('aria-controls'))`;
  assert.deepEqual(await evaluate(`(() => {
    const region = document.getElementById('dropdown-menu-sections');
    return [region.querySelector('h3').textContent, ${sectionsTrigger}.textContent.trim(),
      [...${sectionsMenu}.querySelectorAll('[role=group]')].map(group => {
        const title = document.getElementById(group.getAttribute('aria-labelledby'));
        return [title.textContent, title.hasAttribute('tabindex'),
          [...group.querySelectorAll('[role=menuitem]')].map(row => row.textContent.trim())];
      })];
  })()`), ['DropdownMenu — Sections', 'File', [
    ['Create', false, ['New document', 'New spreadsheet', 'New folder']],
    ['Manage', false, ['Share', 'Move', 'Archive']],
  ]], 'Create and Manage visibly title and accessibly name their action groups');
  await evaluate(`${sectionsTrigger}.scrollIntoView({block:'center'}); ${sectionsTrigger}.focus()`);
  await recipePress('ArrowDown', 'ArrowDown', 40);
  await waitFor(`${sectionsMenu}.matches(':popover-open') && document.activeElement.textContent.trim() === 'New document'`);
  for (const label of ['New spreadsheet', 'New folder', 'Share', 'Move', 'Archive']) {
    await recipePress('ArrowDown', 'ArrowDown', 40);
    await waitFor(`document.activeElement.textContent.trim() === ${JSON.stringify(label)}`);
  }
  await recipePress('Enter', 'Enter', 13);
  await waitFor(`!${sectionsMenu}.matches(':popover-open') && ${feedback}.textContent === 'Last action: Archive'`);

  const adaptive = `document.querySelector('#dropdown-menu-adaptive button')`;
  const surface = `document.querySelector('#dropdown-menu-adaptive [data-menu-list]')`;
  const query = '(max-width: 639px) and (pointer: coarse) and (hover: none)';
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  try {
    // Retain the same mounted component across changes, exercising its media
    // subscription and prop update, not only initial query evaluation.
    for (const [width, touch, sheet] of [
      [1000, false, false], [639, false, false], [640, true, false],
      [639, true, true], [640, true, false], [390, true, true],
    ]) {
      await send('Emulation.setDeviceMetricsOverride', {width, height:900, deviceScaleFactor:1, mobile:false});
      await send('Emulation.setTouchEmulationEnabled', {enabled:touch, maxTouchPoints:1});
      await waitFor(`matchMedia(${JSON.stringify(query)}).matches === ${sheet}`);
      await waitFor(`${surface}.dataset.menuPresentation === '${sheet ? 'sheet' : 'popover'}'`);
      await evaluate(`${adaptive}.scrollIntoView({block:'center'}); ${adaptive}.focus()`);
      await press('ArrowDown', 'ArrowDown', 40);
      await waitFor(`${surface}.matches(':popover-open') && ${adaptive}.getAttribute('aria-expanded') === 'true'`);
      assert.deepEqual(await evaluate(`(() => {
        const button = ${adaptive}, panel = ${surface};
        const list = document.getElementById(panel.dataset.menuList);
        return [button.getAttribute('aria-haspopup'), button.getAttribute('aria-controls') === (panel.hasAttribute('data-menu-sheet') ? panel.id : list.id),
          list.getAttribute('aria-labelledby') === button.id, panel.hasAttribute('data-menu-sheet')];
      })()`), [sheet ? 'dialog' : 'menu', true, true, sheet],
      `product query and disclosure agree at width=${width}, touch=${touch}`);
      assert.ok(await evaluate(`(() => {
        const r = ${surface}.getBoundingClientRect(), b = ${adaptive}.getBoundingClientRect();
        return ${sheet} ? Math.abs(r.left) < 1 && Math.abs(r.right - innerWidth) < 1 && Math.abs(r.bottom - innerHeight) < 1
          : Math.abs(r.top - b.bottom - 4) < 1;
      })()`), 'sheet is viewport-bottom/full-width; popover is anchored below trigger (geometry, not visual parity)');
      await press('Escape', 'Escape', 27);
      await waitFor(`!${surface}.matches(':popover-open') && ${adaptive}.getAttribute('aria-expanded') === 'false'`);
    }

    // The default adaptive branch uses the actual coarse-pointer media policy.
    const rootTrigger = `document.querySelector('#dropdown-sub-menu-examples button')`;
    const root = `document.getElementById(${rootTrigger}.getAttribute('aria-controls'))`;
    const branch = `document.querySelector('#dropdown-sub-menu-examples [data-dropdown-sub-menu-trigger]')`;
    const child = `document.getElementById(${branch}.getAttribute('aria-controls'))`;
    for (const touch of [false, true]) {
      await send('Emulation.setTouchEmulationEnabled', {enabled:touch, maxTouchPoints:1});
      await waitFor(`matchMedia('(pointer: coarse)').matches === ${touch}`);
      await evaluate(`${rootTrigger}.scrollIntoView({block:'center'}); ${rootTrigger}.focus()`);
      await press('ArrowDown', 'ArrowDown', 40);
      await waitFor(`${root}.matches(':popover-open')`);
      await evaluate(`${branch}.focus()`);
      await press('ArrowRight', 'ArrowRight', 39);
      await waitFor(`${branch}.getAttribute('aria-expanded') === 'true' && document.activeElement.textContent.trim() === 'Projects'`);
      assert.deepEqual(await evaluate(`[
        ${child}.matches(':popover-open'), ${child}.hasAttribute('data-dropdown-drilled'),
        ${branch}.hidden, ${child}.querySelector('[data-dropdown-back]').getClientRects().length > 0,
        ${child}.querySelector('[data-dropdown-back]').textContent.trim()
      ]`), [!touch, touch, touch, touch, touch ? 'Back to Actions' : 'Back'],
      'desktop uses a separate flyout; phone replaces peers and exposes the parent-named Back row');
      if (touch) {
        await press('ArrowUp', 'ArrowUp', 38);
        await waitFor(`document.activeElement.hasAttribute('data-dropdown-back')`);
        await press('Enter', 'Enter', 13);
      } else {
        await press('ArrowLeft', 'ArrowLeft', 37);
      }
      await waitFor(`${branch}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${branch}`);
      assert.ok(await evaluate(`${root}.matches(':popover-open') && !${branch}.hidden && !${child}.hasAttribute('data-dropdown-drilled')`),
        'Back restores the parent rows and focus without closing the root');
      await press('Escape', 'Escape', 27);
      await waitFor(`!${root}.matches(':popover-open')`);
    }
  } finally {
    await send('Emulation.setTouchEmulationEnabled', {enabled:false});
    await send('Emulation.clearDeviceMetricsOverride');
  }
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenu closure: gestures, Actions divider, icon-only naming, live adaptive policy and phone Back navigation');
});
