import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8148'});
  await waitFor(`!!document.getElementById('side-nav-heading-basic')`);
  assert.deepEqual(await evaluate(`(() => {
    const whole = document.getElementById('side-nav-heading-basic');
    const trailing = document.getElementById('side-nav-heading-trailing');
    return [whole.tagName, whole.getAttribute('href'), whole.offsetHeight >= 32,
      !!whole.closest('nav > .astryx-side-nav__top'),
      !!whole.querySelector('h1, h2, h3, h4, h5, h6, [role="heading"]'),
      trailing.tagName, !!trailing.querySelector(':scope > a + span > button'),
      !!trailing.querySelector('a button')];
  })()`), ['A', '/', true, true, false, 'DIV', true, false]);

  const {root} = await send('DOM.getDocument');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [selector, role, name] of [
    ['#side-nav-heading-basic', 'link', 'Analytics'],
    ['#side-nav-heading-trailing > a', 'link', 'Analytics'],
    ['#side-nav-heading-trailing button', 'button', 'Settings'],
  ]) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {node: {backendNodeId}} = await send('DOM.describeNode', {nodeId});
    const ax = nodes.find(node => node.backendDOMNodeId === backendNodeId);
    assert.deepEqual([ax?.ignored, ax?.role?.value, ax?.name?.value], [false, role, name], selector);
  }

  const press = async (key, windowsVirtualKeyCode, text, modifiers = 0) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode, text, modifiers});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode, modifiers});
  };
  await evaluate(`(() => {
    history.replaceState(history.state, '', location.pathname + location.search);
    document.querySelector('#side-nav-heading-trailing > a').focus();
  })()`);
  await press('Tab', 9);
  assert.equal(await evaluate(`document.activeElement.matches('#side-nav-heading-trailing button')`), true);
  await press('Enter', 13, '\r');
  await waitFor(`document.getElementById('side-nav-heading-settings-count').textContent === '1'`);
  assert.equal(await evaluate('location.hash'), '');

  await evaluate(`document.querySelector('#side-nav-heading-trailing > a').focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`location.hash === '#side-nav-heading-examples'`);
  assert.equal(await evaluate(`document.getElementById('side-nav-heading-settings-count').textContent`), '1');
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#side-nav-heading-showcase nav'), nav => {
    const heading = nav.querySelector(':scope > .astryx-side-nav__top > a[href="/"]');
    return [nav.getAttribute('aria-label'), heading?.querySelector('svg')?.getAttribute('width'),
      Array.from(heading?.querySelector('.astryx-side-nav-heading__text').children ?? [], node => node.textContent)];
  })`), [
    ['Side navigation with a heading', '20', ['Analytics']],
    ['Side navigation with a heading, superheading and subheading', '20', ['Acme Corp', 'Analytics', 'Production']],
  ]);

  const chevron = id => `#${id} .astryx-side-nav-heading__chevron`;
  const menuButton = id => `document.querySelector(${JSON.stringify(chevron(id))})`;
  const panel = id => `document.getElementById(${menuButton(id)}.getAttribute('aria-controls'))`;
  const isOpen = id => `${panel(id)}.matches(':popover-open')`;
  const menuOnly = 'side-nav-heading-menu-only';
  const mixed = 'side-nav-heading-mixed';
  const endAction = '#side-nav-heading-mixed .astryx-side-nav-heading__end button';
  const titleLink = '#side-nav-heading-mixed .astryx-side-nav-heading__menu-title-link';
  const click = async (selector, {scroll = true, target = selector} = {}) => {
    if (scroll) {
      await evaluate(`document.querySelector(${JSON.stringify(selector)})
        .scrollIntoView({block: 'center', behavior: 'instant'})`);
    }
    // Let the rendered scroll and anchor positions settle before sampling the hit point.
    const {x, y, hitsTarget, hit} = await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => {
      const rect = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
      const x = rect.left + rect.width / 2;
      const y = rect.top + rect.height / 2;
      const node = document.elementFromPoint(x, y);
      resolve({x, y, hitsTarget: !!node?.closest(${JSON.stringify(target)}), hit: node?.outerHTML.slice(0, 160)});
    })))`);
    assert.ok(hitsTarget, `${selector}: expected pointer hit on ${target} at (${x}, ${y}), got ${hit}`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, x, y});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, x, y});
  };

  // A click in the passive identity opens the menu, but neither an actual
  // anchor hit nor the end action hit should land on the stretched button.
  await click(`#${menuOnly} .astryx-side-nav-heading__title`, {target: chevron(menuOnly)});
  await waitFor(isOpen(menuOnly));
  // The anchor was centered before opening. Scrolling an open anchored panel
  // into view can move the anchor (and hence the button) during the gesture.
  const closeButton = `#${await evaluate(`${panel(menuOnly)}.id`)} .astryx-side-nav-heading__close-menu`;
  await click(closeButton, {scroll: false});
  await waitFor(`!${isOpen(menuOnly)} && ${menuButton(menuOnly)}.getAttribute('aria-expanded') === 'false'`);
  await click(titleLink);
  await waitFor(`location.hash === '#side-nav-heading-menu-destination'`);
  assert.equal(await evaluate(isOpen(mixed)), false);
  await click(`#${mixed} a[href="#side-nav-heading-showcase"]`);
  await waitFor(`location.hash === '#side-nav-heading-showcase'`);
  assert.equal(await evaluate(isOpen(mixed)), false);
  await click(endAction);
  await waitFor(`document.getElementById('side-nav-heading-manage-count').textContent === '1'`);
  assert.equal(await evaluate(isOpen(mixed)), false);
  await click(`#${mixed} .astryx-side-nav-heading__secondary`, {target: chevron(mixed)});
  await waitFor(isOpen(mixed));
  await click('#side-nav-heading-menu-destination', {scroll: false});
  await waitFor(`!${isOpen(mixed)}`);

  await evaluate(`document.querySelector(${JSON.stringify(endAction)}).focus()`);
  await press('Tab', 9);
  assert.equal(await evaluate(`document.activeElement === ${menuButton(mixed)}`), true);
  await press('Enter', 13, '\r');
  await waitFor(isOpen(mixed));
  assert.deepEqual(await evaluate(`(() => {
    const popup = ${panel(mixed)};
    const menus = popup.querySelectorAll('[role="menu"]');
    return [${menuButton(mixed)}.getAttribute('aria-expanded'), popup.getAttribute('role'), menus.length,
      menus[0].getAttribute('aria-label'), menus[0].contains(popup.querySelector('button')),
      document.activeElement === menus[0], popup.offsetWidth >= document.getElementById('${mixed}').offsetWidth];
  })()`), ['true', null, 1, 'Analytics', false, true, true]);
  await press('ArrowDown', 40);
  assert.equal(await evaluate(`document.activeElement.matches('[role="menuitem"]')`), true);
  await press('Escape', 27);
  await waitFor(`!${isOpen(mixed)} && document.activeElement === ${menuButton(mixed)}`);
  assert.equal(await evaluate(`${menuButton(mixed)}.getAttribute('aria-expanded')`), 'false');

  const endOrder = await evaluate(`(() => {
    const heading = document.getElementById('${mixed}');
    const box = suffix => heading.querySelector('.astryx-side-nav-heading__' + suffix).getBoundingClientRect();
    return box('text').right <= box('end').left && box('end').right <= box('chevron').left;
  })()`);
  assert.equal(endOrder, true);
  // Exercise the SideNav collapse marker contract even on a base without the rail toggle.
  await evaluate(`document.getElementById('side-nav-heading-menu-rail').setAttribute('data-collapsed', 'true')`);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(endAction)}).getClientRects().length`), 0);
  await evaluate(`${menuButton(mixed)}.focus()`);
  await press('Tab', 9, undefined, 8); // Shift+Tab skips the hidden action.
  assert.equal(await evaluate(`document.activeElement.matches(${JSON.stringify(titleLink)})`), true);
  await evaluate(`document.getElementById('side-nav-heading-menu-rail').removeAttribute('data-collapsed')`);
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(endAction)}).getClientRects().length`), 1);

  assert.deepEqual(exceptions, []);
  console.log('SideNavHeading: showcase composition, link/action/menu boundaries, menu focus, and end-slot collapse passed');
});
