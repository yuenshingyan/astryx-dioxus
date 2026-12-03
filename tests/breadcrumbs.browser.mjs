import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8138'});
  const root = `document.getElementById('breadcrumbs-reactive')`;
  await waitFor(`${root}?.querySelector('a[aria-current="page"]')`);
  const labels = await evaluate(`[...document.querySelectorAll('#breadcrumbs-examples nav')].map(trail => trail.getAttribute('aria-label'))`);
  assert.ok(labels.every(Boolean));
  assert.equal(new Set(labels).size, labels.length);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === 'Reactive breadcrumb'));
  assert.deepEqual(await evaluate(`(() => {
    const trail = document.getElementById('breadcrumbs-default');
    return [trail.tagName, trail.getAttribute('aria-label'), trail.firstElementChild.tagName,
      getComputedStyle(trail.firstElementChild).listStyleType];
  })()`), ['NAV', 'Breadcrumb', 'OL', 'none']);
  assert.deepEqual(await evaluate(`['Chevron', 'Arrow', 'Dot'].map(name => {
    const trail = document.querySelector('nav[aria-label="Breadcrumb, ' + name + ' separator"]');
    return [...trail.querySelectorAll('.astryx-breadcrumb-item__separator')].map(node => node.textContent.trim());
  })`), ['›', '→', '·'].map(mark => [mark, mark, mark]));
  // Assert each catalog trail's destinations and static current page, not just its item count.
  for (const [id, labels, hrefs] of [
    ['breadcrumbs-default', ['Home', 'Projects', 'My Project'], ['/', '/projects']],
    ['breadcrumbs-deep', ['Home', 'Products', 'Electronics', 'Phones', 'iPhone 15 Pro'],
      ['/', '/products', '/products/electronics', '/products/electronics/phones']],
  ]) {
    assert.deepEqual(await evaluate(`(() => {
      const trail = document.getElementById(${JSON.stringify(id)});
      return [[...trail.querySelectorAll('li > .astryx-breadcrumb-item__content')].map(node => node.textContent.trim()),
        [...trail.querySelectorAll('a')].map(node => node.getAttribute('href')),
        [...trail.querySelectorAll('[aria-current="page"]')].map(node => [node.tagName, node.textContent.trim()])];
    })()`), [labels, hrefs, [['SPAN', labels.at(-1)]]]);
  }
  assert.deepEqual(await evaluate(`['Chevron', 'Arrow', 'Dot'].map(name => {
    const trail = document.querySelector('nav[aria-label="Breadcrumb, ' + name + ' separator"]');
    const separators = [...trail.querySelectorAll('.astryx-breadcrumb-item__separator')];
    return separators.map(node => [node.getAttribute('aria-hidden'), node.getClientRects().length > 0]);
  })`), Array.from({length: 3}, () => [['true', false], ['true', true], ['true', true]]));
  assert.deepEqual(await evaluate(`(() => {
    const trail = document.querySelector('nav[aria-label="Breadcrumb, Arrow separator"]');
    const arrow = trail.querySelector('li:nth-child(2) .astryx-breadcrumb-item__separator > span');
    trail.dir = 'ltr';
    const ltr = getComputedStyle(arrow).transform;
    trail.dir = 'rtl';
    const rtl = getComputedStyle(arrow).transform;
    trail.removeAttribute('dir');
    return [ltr, rtl];
  })()`), ['none', 'matrix(-1, 0, 0, 1, 0, 0)']);
  assert.deepEqual(await evaluate(`(() => {
    const trail = document.getElementById('breadcrumbs-default');
    const [first, second] = trail.querySelectorAll('.astryx-breadcrumb-item__separator');
    trail.dir = 'ltr';
    const ltr = getComputedStyle(second.firstElementChild).transform;
    trail.dir = 'rtl';
    const rtl = getComputedStyle(second.firstElementChild).transform;
    trail.removeAttribute('dir');
    return [first.getClientRects().length, second.textContent.trim(), ltr, rtl];
  })()`), [0, '/', 'none', 'matrix(-1, 0, 0, 1, 0, 0)']);
  assert.ok(await evaluate(`(() => {
    const fontSize = variant => parseFloat(getComputedStyle(document.querySelector(
      '#breadcrumbs-examples nav[aria-label="' + variant + '"] li')).fontSize);
    return fontSize('Supporting variant breadcrumb') < fontSize('Default breadcrumb');
  })()`));
  assert.deepEqual(await evaluate(`(() => {
    const trail = document.getElementById('breadcrumbs-deep');
    const items = [...trail.querySelectorAll('li')];
    trail.style.width = '140px';
    return [items.length, new Set(items.map(item => item.getBoundingClientRect().top)).size > 1];
  })()`), [5, true]);
  await evaluate(`window.lastCrumb = ${root}.querySelector('a[aria-current]'); document.getElementById('breadcrumbs-toggle').click()`);
  await waitFor(`${root}.querySelector('li')?.dataset.variant === 'supporting'`);
  assert.deepEqual(await evaluate(`[${root}.dataset.variant, ${root}.querySelector('li:nth-child(2) .astryx-breadcrumb-item__separator').textContent.trim(), ${root}.querySelector('a[aria-current]') === lastCrumb]`), ['supporting', '·', true]);
  const trigger = `document.querySelector('#breadcrumbs-menu button[aria-haspopup="menu"]')`;
  const menu = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  await waitFor(`${trigger}?.style.getPropertyValue('anchor-name')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.focus()`);
  const opened = `${menu}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'true' &&
    document.activeElement === ${menu}.querySelector('[role="menuitem"]')`;
  const closed = `!${menu}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'false' &&
    document.activeElement === ${trigger}`;
  for (const key of [['Enter', 'Enter', 13], [' ', 'Space', 32], ['ArrowDown', 'ArrowDown', 40]]) {
    await waitFor(closed);
    await press(...key);
    await waitFor(opened);
    assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Design');
    await press('Escape', 'Escape', 27);
    await waitFor(closed);
  }
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(opened);
  const {nodes: open_nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(open_nodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'Teams'));
  assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('[role="menuitem"]')].map(item => item.getAttribute('href'))`),
    ['/teams/design', '/teams/engineering', '/teams/data']);
  // Observe native link activation after the menu handles the click, without leaving the fixture.
  await evaluate(`window.addEventListener('click', event => {
    window.breadcrumbDestination = event.target.closest('a')?.getAttribute('href');
    event.preventDefault();
  }, {once: true})`);
  await press('Enter', 'Enter', 13);
  await waitFor(closed);
  assert.equal(await evaluate('window.breadcrumbDestination'), '/teams/design');
  assert.equal(await evaluate(`document.querySelector('#breadcrumbs-menu [aria-current="page"]').textContent.trim()`), 'Overview');
  assert.deepEqual(exceptions, []);
  console.log('Breadcrumbs: landmark names, separators and RTL, variants, wrapping, current page, and menu keyboard behavior passed');
});
