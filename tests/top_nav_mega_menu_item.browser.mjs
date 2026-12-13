import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8154'});
  await waitFor(`!!document.querySelector('#mega-item-action')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const panelFor = trigger => `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const isOpen = trigger => `${panelFor(trigger)}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'true'`;
  const closedAndFocused = trigger => `!${panelFor(trigger)}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${trigger}`;
  const enter = async () => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  };
  const focus = element => evaluate(`${element}.focus({preventScroll: true})`);
  const open = async trigger => {
    await evaluate(`${trigger}.scrollIntoView({block: 'center'}); ${trigger}.focus()`);
    await enter();
    await waitFor(isOpen(trigger));
  };
  const geometry = container => `(() => {
    const links = ${container}.querySelectorAll('a');
    const icon = links[0].querySelector('.astryx-top-nav-mega-menu-item__icon');
    const tile = links[0].getBoundingClientRect();
    const next = links[1].getBoundingClientRect();
    const title = links[0].querySelector('.astryx-top-nav-mega-menu-item__title').getBoundingClientRect();
    return {destinations: [...links].map(link => link.hash),
      sameRow: next.top === tile.top && next.left > tile.left,
      iconLeft: icon.getBoundingClientRect().right < title.left,
      iconBox: [icon.offsetWidth, icon.offsetHeight]};
  })()`;
  const basic = query('#mega-item-basic');
  assert.deepEqual(await evaluate(geometry(basic)), {
    destinations: ['#edge', '#storage'], sameRow: true, iconLeft: true, iconBox: [40, 40],
  });

  const showcase = query('#mega-item-showcase button[aria-controls]');
  await open(showcase);
  assert.deepEqual(await evaluate(geometry(panelFor(showcase))), {
    destinations: ['#edge', '#storage', '#cdn', '#build'], sameRow: true, iconLeft: true, iconBox: [40, 40],
  });
  const {nodes: showcaseNodes} = await send('Accessibility.getFullAXTree');
  assert.ok(showcaseNodes.some(node => !node.ignored && node.role?.value === 'link' &&
    node.name?.value.includes('Edge Functions Run serverless code at the network edge')));
  await focus(`${panelFor(showcase)}.querySelector('a')`);
  await enter();
  await waitFor(`${closedAndFocused(showcase)} && location.hash === '#edge'`);

  const actions = query('#mega-item-actions button[aria-controls]');
  const refresh = query('#mega-item-action');
  const save = query('#mega-item-save');
  const custom = query('#mega-item-custom');
  const status = query('#mega-item-static');
  const updates = count => `${status}.textContent.trim() === 'Updates: ${count}'`;
  const point = target => evaluate(`(() => {
    const {x, y, width, height} = ${target}.getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`);
  const click = async (pointerType, target = refresh) => {
    const position = await point(target);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, button: 'left', clickCount: 1, pointerType, ...position});
    }
  };

  await open(actions);
  assert.deepEqual(await evaluate(`[${refresh}.type, ${status}.tabIndex, ${custom}.dataset.demoLink]`), ['button', -1, 'custom']);
  const {nodes: actionNodes} = await send('Accessibility.getFullAXTree');
  assert.ok(actionNodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Refresh'));
  await click('mouse');
  await waitFor(`${updates(1)} && ${isOpen(actions)}`);

  await focus(save);
  await enter();
  await waitFor(`${isOpen(actions)} && document.activeElement === ${save} && ${save}.textContent.includes('Saved: 1')`);
  // Complete touch picks before introducing a hovering pen into this target.
  // Mixing emulated touch with a pen still in range can suppress touch clicks.
  const tap = async target => {
    // Touch emulation changes media queries asynchronously. Do not tap a moving
    // or obscured target while the popover is still settling.
    const position = await evaluate(`(async () => {
      await document.fonts.ready;
      const target = ${target};
      let previous;
      let stableFrames = 0;
      const deadline = performance.now() + 2000;
      while (performance.now() < deadline) {
        await new Promise(requestAnimationFrame);
        const box = target.getBoundingClientRect();
        const current = [box.x, box.y, box.width, box.height].join(',');
        const x = box.x + box.width / 2, y = box.y + box.height / 2;
        const hit = document.elementFromPoint(x, y);
        const isReady = document.hasFocus() && document.visibilityState === 'visible' &&
          box.width > 0 && box.height > 0 && target.contains(hit);
        stableFrames = isReady && current === previous ? stableFrames + 1 : 0;
        previous = current;
        if (stableFrames >= 2) return {x, y};
      }
      throw new Error('Mega-menu touch target did not settle');
    })()`);
    await evaluate(`window.megaItemTouchClick = null;
      ${target}.addEventListener('click', event => {
        window.megaItemTouchClick = {trusted: event.isTrusted, pointerType: event.pointerType};
      }, {once: true})`);
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [position]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
    await waitFor('window.megaItemTouchClick !== null');
    assert.deepEqual(await evaluate('window.megaItemTouchClick'), {trusted: true, pointerType: 'touch'});
  };
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await tap(save);
  await waitFor(`${isOpen(actions)} && ${save}.textContent.includes('Saved: 2')`);
  await tap(refresh);
  await waitFor(`${updates(2)} && ${closedAndFocused(actions)}`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  await open(actions);
  for (const [pointerType, count] of [['mouse', 3], ['pen', 4]]) {
    await click(pointerType, save);
    await waitFor(`${isOpen(actions)} && ${save}.textContent.includes('Saved: ${count}')`);
  }
  await focus(refresh);
  await enter();
  await waitFor(`${updates(3)} && ${closedAndFocused(actions)}`);

  await open(actions);
  await click('pen');
  await waitFor(`${updates(4)} && ${closedAndFocused(actions)}`);

  await open(actions);
  await focus(custom);
  await enter();
  await waitFor(`${closedAndFocused(actions)} && location.hash === '#storage'`);

  const drawerToggle = query('#mega-item-drawer-toggle');
  const drawer = panelFor(drawerToggle);
  const disclosure = `${drawer}.querySelector('nav button[aria-controls]')`;
  const rows = panelFor(disclosure);
  const firstRow = `${rows}.querySelector('a')`;
  await evaluate(`${drawerToggle}.scrollIntoView({block: 'center'}); ${drawerToggle}.focus()`);
  await enter();
  await waitFor(`${drawer}.open`);
  assert.equal(await evaluate(`${rows}.inert`), true);
  await focus(disclosure);
  await enter();
  await waitFor(`!${rows}.inert`);
  assert.deepEqual(await evaluate(`(() => {
    const [first, second] = ${rows}.querySelectorAll('a');
    const icon = first.querySelector('.astryx-top-nav-mega-menu-item__icon');
    return [first.classList.contains('astryx-top-nav-mega-menu-item--drawer'),
      second.offsetTop > first.offsetTop, icon.offsetWidth, icon.offsetHeight];
  })()`), [true, true, 32, 32]);
  await focus(firstRow);
  await enter();
  await waitFor(`!${drawer}.open && document.activeElement === ${drawerToggle} && location.hash === '#edge'`);
  assert.deepEqual(exceptions, []);
  console.log('TopNavMegaMenuItem: named grids, drawer rows, native and custom links, and modality-aware selection passed');
});
