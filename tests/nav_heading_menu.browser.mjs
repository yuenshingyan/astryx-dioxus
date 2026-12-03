import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8178'});
  const menu = `document.getElementById('heading-menu-products')`;
  const hostEvents = `document.getElementById('heading-menu-host-events')`;
  await waitFor(`${hostEvents}?.dataset.mountedId === 'heading-menu-products'`);
  assert.deepEqual(await evaluate(`[getComputedStyle(${menu}).minWidth, ${menu}.firstElementChild.dataset.size, getComputedStyle(${menu}.firstElementChild).paddingBlockStart]`), ['160px', 'sm', '4px']);
  await evaluate(`${menu}.focus()`);
  const key = async (key, code, windowsVirtualKeyCode) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const assertFocusOutline = async (id) => {
    assert.equal(await evaluate(`(() => {
      const row = document.getElementById('${id}');
      const style = getComputedStyle(row);
      return row.matches(':focus-visible') &&
        style.outlineStyle === style.getPropertyValue('--focus-outline-style').trim() &&
        style.outlineWidth === style.getPropertyValue('--focus-outline-width').trim() &&
        parseFloat(style.outlineOffset) === -parseFloat(style.outlineWidth);
    })()`), true, `${id} should show the shared inset keyboard focus outline`);
  };
  await key('ArrowDown', 'ArrowDown', 40);
  await waitFor(`document.activeElement.id === 'heading-menu-dashboard'`);
  assert.deepEqual(await evaluate(`[${hostEvents}.dataset.captureKey, ${hostEvents}.dataset.bubbleKey]`),
    ['ArrowDown', 'ArrowDown'], 'non-cancelling host handlers compose with menu movement');
  await assertFocusOutline('heading-menu-dashboard');
  await evaluate(`document.activeElement.addEventListener('keydown', event => {
    ${hostEvents}.dataset.preventedAtRow = String(event.defaultPrevented);
  }, {once: true})`);
  await key('a', 'KeyA', 65);
  await waitFor(`${hostEvents}.dataset.captured === '1'`);
  assert.equal(await evaluate(`${hostEvents}.dataset.bubbleKey`), 'a',
    'capture cancellation does not silently remove the caller bubble handler');
  assert.equal(await evaluate(`${hostEvents}.dataset.preventedAtRow`), 'true');
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-dashboard');
  await evaluate(`document.activeElement.addEventListener('keydown', event => {
    if (event.key === 'ArrowUp') event.preventDefault();
  }, {once: true})`);
  await key('ArrowUp', 'ArrowUp', 38);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-disabled');
  await assertFocusOutline('heading-menu-disabled');
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('heading-menu-dashboard')).outlineStyle`), 'none');
  await key('Enter', 'Enter', 13);
  assert.equal(await evaluate('location.hash'), '');
  await key('d', 'KeyD', 68);
  await waitFor(`${hostEvents}.dataset.bubbled === '1'`);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-disabled');
  await key('s', 'KeyS', 83);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-settings');
  await key(' ', 'Space', 32);
  await waitFor(`document.getElementById('heading-menu-selection')?.textContent === 'Settings selected'`);
  await key('Home', 'Home', 36);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-dashboard');
  await key('End', 'End', 35);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-disabled');
  await key('Home', 'Home', 36);
  await key('u', 'KeyU', 85);
  assert.equal(await evaluate('document.activeElement.id'), 'heading-menu-disabled');
  await key(' ', 'Space', 32);
  assert.equal(await evaluate('location.hash'), '');

  await evaluate(`${menu}.scrollIntoView({block: 'center', behavior: 'instant'})`);
  const point = async id => evaluate(`new Promise(resolve => requestAnimationFrame(() => {
    const rect = document.getElementById('${id}').getBoundingClientRect();
    resolve({x: rect.left + rect.width / 2, y: rect.top + rect.height / 2});
  }))`);
  const mouse = (type, point, params = {}) => send('Input.dispatchMouseEvent', {type, ...point, ...params});
  const press = point => mouse('mousePressed', point, {button: 'left', buttons: 1, clickCount: 1});
  const release = point => mouse('mouseReleased', point, {button: 'left', buttons: 0, clickCount: 1});
  const dashboard = await point('heading-menu-dashboard');
  const settings = await point('heading-menu-settings');
  const disabled = await point('heading-menu-disabled');
  const divider = await point('heading-menu-divider');
  const highlighted = `${menu}.querySelector('[data-astryx-nav-menu-highlight]')`;
  const selection = `document.getElementById('heading-menu-selection').dataset.selectionCount`;
  await mouse('mouseMoved', dashboard);
  await press(dashboard);
  await waitFor(`${highlighted}?.id === 'heading-menu-dashboard'`);
  await mouse('mouseMoved', divider, {buttons: 1});
  assert.equal(await evaluate(`!${highlighted}`), true);
  await mouse('mouseMoved', settings, {buttons: 1});
  await waitFor(`${highlighted}?.id === 'heading-menu-settings'`);
  assert.equal(await evaluate(`getComputedStyle(${highlighted}).backgroundColor ===
    getComputedStyle(${menu}.firstElementChild).backgroundColor`), false);
  await release(settings);
  await waitFor(`${selection} === '2'`);
  assert.equal(await evaluate(`!${highlighted} && !${menu}.hasAttribute('data-astryx-nav-menu-held')`), true,
    'release clears the transient held highlight');
  // No move event: activation must hit-test the release rather than reuse the painted row.
  await press(dashboard);
  await release(settings);
  await waitFor(`${selection} === '3'`);
  assert.equal(await evaluate('location.hash'), '', 'the pressed link must not activate on a different release row');
  await press(settings);
  await release(settings);
  await waitFor(`${selection} === '4'`);
  await press(settings);
  await mouse('mouseMoved', disabled, {buttons: 1});
  assert.equal(await evaluate(`!${highlighted}`), true);
  await release(disabled);
  assert.equal(await evaluate(selection), '4');
  assert.equal(await evaluate(`!${highlighted} && !${menu}.hasAttribute('data-astryx-nav-menu-held')`), true);
  assert.equal(await evaluate('location.hash'), '');
  const outside = {x: 1, y: 1};
  assert.equal(await evaluate(`${menu}.contains(document.elementFromPoint(1, 1))`), false,
    'the outside release point is not inside the menu');
  await press(settings);
  await mouse('mouseMoved', outside, {buttons: 1});
  assert.equal(await evaluate(`!${highlighted}`), true);
  await release(outside);
  assert.equal(await evaluate(selection), '4', 'an outside release activates no row');
  assert.equal(await evaluate(`!${menu}.hasAttribute('data-astryx-nav-menu-held')`), true);

  const trigger = `document.querySelector('#nav-heading-menu-switcher button[aria-haspopup="menu"]')`;
  const popup = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const destinations = `document.getElementById('nav-heading-menu-destinations')`;
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${popup}.matches(':popover-open') && ${popup}.contains(document.activeElement)`);
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...${destinations}.children];
    return [getComputedStyle(${destinations}).minWidth,
      rows.map(row => [row.textContent, row.dataset.size, getComputedStyle(row).paddingBlockStart])];
  })()`), ['240px', [
    ['Dashboard', 'lg', '12px'], ['Analytics', 'lg', '12px'], ['Settings', 'lg', '12px'],
  ]]);
  await key('ArrowDown', 'ArrowDown', 40);
  await waitFor(`document.activeElement === ${destinations}.firstElementChild`);
  await key('Escape', 'Escape', 27);
  await waitFor(`!${popup}.matches(':popover-open') && document.activeElement === ${trigger}`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${popup}.matches(':popover-open') && ${popup}.contains(document.activeElement)`);
  await key('a', 'KeyA', 65);
  await waitFor(`document.activeElement.textContent === 'Analytics'`);
  await key('Enter', 'Enter', 13);
  await waitFor(`location.hash === '#nav-heading-menu-analytics'`);
  assert.equal(await evaluate(`${popup}.matches(':popover-open')`), true,
    'expanded SideNavHeading preserves the popup after destination selection');
  for (const destination of ['dashboard', 'settings']) {
    await evaluate(`${destinations}.querySelector('[href="#nav-heading-menu-${destination}"]').focus()`);
    await key('Enter', 'Enter', 13);
    await waitFor(`location.hash === '#nav-heading-menu-${destination}'`);
    assert.equal(await evaluate(`${popup}.matches(':popover-open')`), true);
  }
  assert.deepEqual(exceptions, []);
  console.log('NavHeadingMenu: sizing, keyboard/ref composition, held press selection, and product switcher assertions passed');
});
