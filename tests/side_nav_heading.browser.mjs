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
  const endSlot = id => `#${id} > .astryx-side-nav-heading__end`;
  const badge = `${endSlot(menuOnly)} .astryx-badge`;
  const endAction = `${endSlot(mixed)} > button`;
  const titleLink = `#${mixed} .astryx-side-nav-heading__menu-title-link`;
  const iconLink = `#${mixed} > a.astryx-side-nav-heading__icon`;
  const suiteLink = `#${mixed} a[href="#side-nav-heading-showcase"]`;
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const closed = id => `!${isOpen(id)} && ${menuButton(id)}.getAttribute('aria-expanded') === 'false'`;

  for (const id of [menuOnly, mixed]) {
    await waitFor(`${menuButton(id)}?.closest('.astryx-side-nav-heading__menu-anchor').style.getPropertyValue('anchor-name')`);
  }
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('${mixed}');
    const controls = [...row.querySelectorAll('a, button')];
    return [controls.map(control => control.tagName),
      controls.every(control => !control.parentElement.closest('a, button, [role="button"], [role="link"]'))];
  })()`), [['A', 'A', 'A', 'BUTTON', 'BUTTON'], true]);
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

  // A click in the passive identity opens the menu, but links and the entire
  // caller-owned slot (even a passive badge) are excluded from the trigger.
  assert.equal(await evaluate(`${query(badge)}.textContent.trim()`), 'Beta');
  await click(badge);
  assert.equal(await evaluate(closed(menuOnly)), true);
  await click(`#${menuOnly} .astryx-side-nav-heading__title`, {target: chevron(menuOnly)});
  await waitFor(isOpen(menuOnly));
  // The anchor was centered before opening. Scrolling an open anchored panel
  // into view can move the anchor (and hence the button) during the gesture.
  const closeButton = `#${await evaluate(`${panel(menuOnly)}.id`)} .astryx-side-nav-heading__close-menu`;
  await click(closeButton, {scroll: false});
  await waitFor(closed(menuOnly));
  for (const [link, hash] of [
    [titleLink, '#side-nav-heading-menu-destination'],
    [suiteLink, '#side-nav-heading-showcase'],
    [iconLink, '#side-nav-heading-menu-destination'],
  ]) {
    await click(link);
    await waitFor(`location.hash === ${JSON.stringify(hash)}`);
    assert.equal(await evaluate(closed(mixed)), true, link);
  }
  const manageCount = `document.getElementById('side-nav-heading-manage-count').textContent`;
  await click(endAction);
  await waitFor(`${manageCount} === '1'`);
  assert.equal(await evaluate(closed(mixed)), true);
  assert.equal(await evaluate('location.hash'), '#side-nav-heading-menu-destination');
  await evaluate(`${query(endAction)}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${manageCount} === '2'`);
  assert.equal(await evaluate(closed(mixed)), true);
  assert.equal(await evaluate('location.hash'), '#side-nav-heading-menu-destination');
  await click(`#${mixed} .astryx-side-nav-heading__secondary`, {target: chevron(mixed)});
  await waitFor(isOpen(mixed));
  await click('#side-nav-heading-menu-destination', {scroll: false});
  await waitFor(closed(mixed));

  await evaluate(`${query(endAction)}.focus()`);
  await press('Tab', 9);
  assert.equal(await evaluate(`document.activeElement === ${menuButton(mixed)}`), true);
  await press('Enter', 13, '\r');
  await waitFor(isOpen(mixed));
  assert.deepEqual(await evaluate(`(() => {
    const popup = ${panel(mixed)};
    const menus = popup.querySelectorAll('[role="menu"]');
    return [${menuButton(mixed)}.getAttribute('aria-expanded'), popup.getAttribute('role'), menus.length,
      menus[0].getAttribute('aria-label'), menus[0].previousElementSibling?.matches('button.astryx-side-nav-heading__close-menu'),
      document.activeElement === menus[0], popup.offsetWidth >= document.getElementById('${mixed}').offsetWidth];
  })()`), ['true', null, 1, 'Analytics', true, true, true]);
  await press('ArrowDown', 40);
  assert.equal(await evaluate(`document.activeElement.matches('[role="menuitem"]')`), true);
  await press('Escape', 27);
  await waitFor(`!${isOpen(mixed)} && document.activeElement === ${menuButton(mixed)}`);
  assert.equal(await evaluate(`${menuButton(mixed)}.getAttribute('aria-expanded')`), 'false');

  const hasBox = selector => `(${query(selector)}?.getClientRects().length ?? 0) > 0`;
  const assertEndOrder = async id => {
    assert.equal(await evaluate(`(() => {
      const heading = document.getElementById('${id}');
      const [text, end, chevron] = ['text', 'end', 'chevron'].map(suffix =>
        heading.querySelector('.astryx-side-nav-heading__' + suffix).getBoundingClientRect());
      return end.width > 0 && text.right <= end.left && end.right <= chevron.left;
    })()`), true, `${id}: expanded end slot lies between text and chevron`);
  };
  for (const [id, rail, content] of [
    [menuOnly, '#side-nav-heading-menu-only-rail', badge],
    [mixed, '#side-nav-heading-menu-rail', endAction],
  ]) {
    const toggle = `${rail} .astryx-side-nav-collapse-button`;
    const railIsCollapsed = `${query(rail)}.getAttribute('data-collapsed') === 'true'`;
    const label = `${query(toggle)}.getAttribute('aria-label')`;
    await assertEndOrder(id);
    assert.equal(await evaluate(hasBox(content)), true, content);
    await click(toggle);
    await waitFor(`${railIsCollapsed} && ${label} === 'Expand sidebar'`);
    assert.equal(await evaluate(hasBox(endSlot(id))), false, `${id}: hidden end slot`);
    assert.equal(await evaluate(hasBox(content)), false, `${id}: hidden slot content`);
    if (id === mixed) {
      assert.equal(await evaluate(`(() => {
        ${query(toggle)}.focus();
        ${query(endAction)}?.focus();
        return document.activeElement === ${query(toggle)};
      })()`), true, 'collapsed end action cannot take focus');
    }
    await click(toggle);
    await waitFor(`!(${railIsCollapsed}) && ${label} === 'Collapse sidebar'`);
    await assertEndOrder(id);
    assert.equal(await evaluate(hasBox(content)), true, `${id}: restored slot content`);
  }

  assert.deepEqual(exceptions, []);
  console.log('SideNavHeading: showcase composition, link/action/menu boundaries, menu focus, and end-slot collapse passed');
});
