import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8137'});
  await send('Page.bringToFront');
  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  await waitFor(`document.querySelector('#breadcrumb-auto [aria-current="page"]')?.textContent === 'Details'`);
  assert.equal(await evaluate(`document.querySelector('#breadcrumb-auto [aria-current]').matches('a[data-breadcrumb-router]')`), true);
  await evaluate(`document.getElementById('breadcrumb-explicit-toggle').click()`);
  await waitFor(`document.querySelectorAll('#breadcrumb-auto [aria-current="page"]').length === 1 &&
    document.querySelector('#breadcrumb-auto span[aria-current="page"]')?.textContent === 'Home'`);
  await evaluate(`document.getElementById('breadcrumb-explicit-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto a[data-breadcrumb-router][aria-current="page"]')`);
  await evaluate(`document.getElementById('breadcrumb-exclude-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto li:last-child').dataset.current === 'excluded' &&
    !document.querySelector('#breadcrumb-auto [aria-current="page"]')`);
  await evaluate(`document.getElementById('breadcrumb-exclude-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto a[data-breadcrumb-router][aria-current="page"]')`);
  await evaluate(`document.querySelector('#breadcrumb-auto [data-breadcrumb-router]').setAttribute('aria-current', 'step')`);
  await evaluate(`document.getElementById('breadcrumb-explicit-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto span[aria-current="page"]')?.textContent === 'Home'`);
  assert.equal(await evaluate(`document.querySelector('#breadcrumb-auto [data-breadcrumb-router]').getAttribute('aria-current')`), 'step');
  await evaluate(`document.getElementById('breadcrumb-explicit-toggle').click();
    document.querySelector('#breadcrumb-auto [data-breadcrumb-router]').removeAttribute('aria-current')`);
  await waitFor(`document.querySelector('#breadcrumb-auto a[data-breadcrumb-router][aria-current="page"]')`);
  await evaluate(`document.getElementById('breadcrumb-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto [aria-current="page"]')?.textContent === 'Home'`);
  await evaluate(`document.getElementById('breadcrumb-toggle').click()`);
  await waitFor(`document.querySelector('#breadcrumb-auto [aria-current="page"]')?.textContent === 'Details'`);
  assert.equal(await evaluate(`document.querySelectorAll('#breadcrumb-auto [aria-current]').length`), 1);
  await evaluate(`document.querySelector('#breadcrumb-auto a[data-breadcrumb-router]').focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`location.hash === '#breadcrumb-auto'`);
  assert.deepEqual(await evaluate(`(() => {
    const nav = document.querySelector('[aria-label="Settings breadcrumbs"]');
    return [...nav.querySelectorAll('ol > li > .astryx-breadcrumb-item__content')].map(root =>
      [root.tagName, root.textContent, root.getAttribute('href'), root.getAttribute('aria-current')]);
  })()`), [
    ['A', 'Home', '/', null],
    ['A', 'Settings', '/settings', null],
    ['SPAN', 'Profile', null, 'page'],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const nav = document.querySelector('[aria-label="Settings breadcrumbs"]');
    nav.dir = 'rtl';
    const separators = [...nav.querySelectorAll('.astryx-breadcrumb-item__separator')];
    return [nav.querySelector('[aria-current]').tagName, getComputedStyle(separators[0]).display,
      separators[1].getAttribute('aria-hidden'), getComputedStyle(separators[1].firstElementChild).transform];
  })()`), ['SPAN', 'none', 'true', 'matrix(-1, 0, 0, 1, 0, 0)']);
  await evaluate(`document.querySelector('#breadcrumb-projects button').focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`document.getElementById('breadcrumb-action-result').textContent === 'Projects'`);
  await evaluate(`document.querySelector('[aria-label="Breadcrumb with click handlers"] button').focus()`);
  await press(' ', 'Space', 32, ' ');
  await waitFor(`document.getElementById('breadcrumb-action-result').textContent === 'Dashboard'`);
  assert.equal(await evaluate(`document.querySelectorAll('#breadcrumb-item-examples nav').length`), 5);
  assert.deepEqual(await evaluate(`(() => {
    const stacks = [...document.getElementById('breadcrumb-item-showcase').children];
    return stacks.map(stack => [stack.firstElementChild.textContent,
      [...stack.querySelectorAll('li > .astryx-breadcrumb-item__content')].map(root => root.textContent)]);
  })()`), [
    ['With start icon', ['Home', 'Docs', 'Components']],
    ['As current page (non-link)', ['Home', 'Settings', 'Profile']],
    ['Supporting variant', ['Home', 'Admin', 'Users', 'Permissions']],
    ['With onClick handler (no href)', ['Dashboard', 'Projects', 'Project Alpha']],
  ]);
  // Compare the pinned recipes' semantic branches and destinations, not only labels.
  // This is behavior coverage; visual parity requires separate reference captures.
  assert.deepEqual(await evaluate(`(() => {
    const stacks = [...document.getElementById('breadcrumb-item-showcase').children];
    return stacks.map(stack => {
      const trail = stack.querySelector('nav');
      return [trail.dataset.variant,
        [...trail.querySelectorAll('ol > li > .astryx-breadcrumb-item__content')].map(root =>
          [root.tagName, root.getAttribute('href'), root.getAttribute('aria-current')]),
        trail.querySelectorAll('[aria-current="page"]').length];
    });
  })()`), [
    ['default', [['A', '/', null], ['A', '/docs', null], ['SPAN', null, 'page']], 1],
    ['default', [['A', '/', null], ['A', '/settings', null], ['SPAN', null, 'page']], 1],
    ['supporting', [['A', '/', null], ['A', '/admin', null], ['A', '/admin/users', null],
      ['SPAN', null, 'page']], 1],
    ['default', [['BUTTON', null, null], ['BUTTON', null, null], ['SPAN', null, 'page']], 1],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const trail = document.querySelector('[aria-label="Breadcrumb with a start icon"]');
    const link = trail.querySelector('a');
    const action = document.querySelector('#breadcrumb-projects button');
    trail.style.writingMode = action.style.writingMode = 'vertical-rl';
    const padding = node => {
      const css = getComputedStyle(node);
      return [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft];
    };
    const icon = link.querySelector('.astryx-icon');
    return [icon.dataset.size, icon.getAttribute('aria-hidden'), padding(link), padding(action)];
  })()`), ['sm', 'true', ['0px', '4px', '0px', '4px'], ['0px', '4px', '0px', '4px']]);
  // The sibling-menu trigger lives in the parent catalog fixture, but is a BreadcrumbItem.
  assert.deepEqual(await evaluate(`(() => {
    const trigger = document.querySelector('#breadcrumbs-menu button[aria-haspopup="menu"]');
    const menu = document.getElementById(trigger.getAttribute('aria-controls'));
    const chevron = trigger.querySelector('.astryx-breadcrumb-item__chevron');
    return [trigger.tagName, trigger.type, trigger.textContent.trim(), trigger.getAttribute('href'),
      trigger.getAttribute('aria-expanded'), chevron?.getAttribute('aria-hidden'),
      menu?.getAttribute('role'), menu?.getAttribute('aria-labelledby') === trigger.id];
  })()`), ['BUTTON', 'button', 'Teams', null, 'false', 'true', 'menu', true]);
  assert.deepEqual(exceptions, []);
  console.log('BreadcrumbItem: arrangements, activation, current-state changes, separators and logical padding passed');
});
