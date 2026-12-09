import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8149'});
  await waitFor(`!!document.getElementById('top-nav-narrow-links')`);
  assert.deepEqual(await evaluate(`(() => {
    const templateHeadings = ['Product navigation', 'Plain heading example', 'Linked heading example']
      .map(label => document.querySelector('nav[aria-label="' + label + '"] .astryx-top-nav__heading > *'));
    const logo = document.getElementById('top-nav-logo-only');
    const row = document.getElementById('top-nav-narrow');
    const link = row.querySelector('a');
    const title = link.querySelector('.astryx-top-nav-heading__title');
    const trailing = row.querySelector('button');
    const linked = [...document.querySelectorAll('#top-nav-narrow-links .astryx-link')];
    trailing.focus();
    return [
      templateHeadings.map(node => [node.tagName, node.getAttribute('href'), !!node.querySelector('.astryx-nav-icon')]),
      getComputedStyle(logo).gridTemplateColumns.trim().split(/\\s+/).length,
      logo.querySelector('svg').getBoundingClientRect().width,
      row.offsetHeight >= 32,
      title.scrollWidth > title.clientWidth && getComputedStyle(title).textOverflow === 'ellipsis',
      trailing.getBoundingClientRect().right <= link.getBoundingClientRect().left,
      trailing === document.activeElement && !link.contains(trailing),
      row.querySelectorAll('a').length === 1 && link.getAttribute('href') === '#top-nav-heading-examples',
      linked.length === 2 && linked.every(node => node.clientWidth > 0 && node.scrollWidth <= node.clientWidth),
    ];
  })()`), [[['A', '/', true], ['DIV', null, true], ['A', '/', false]], 1, 20, true, true, true, true, true, true]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const hasAXNode = (role, name) => nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name);
  assert.ok(hasAXNode('link', 'Acme home'));
  assert.ok(hasAXNode('link', 'Acme Platform product and account'));
  assert.ok(!hasAXNode('heading', 'Acme Platform'));

  async function press(key, windowsVirtualKeyCode) {
    const text = key === 'Enter' ? '\r' : undefined;
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode});
  }
  await evaluate(`document.querySelector('#top-nav-narrow a').focus()`);
  await press('Tab', 9);
  assert.ok(await evaluate(`document.activeElement === document.querySelector('#top-nav-narrow button')`));
  await press('Enter', 13);
  await waitFor(`document.getElementById('top-nav-settings-activations').textContent.trim() === '1'`);
  assert.equal(await evaluate('location.hash'), '');
  await evaluate(`document.querySelector('#top-nav-narrow a').focus()`);
  await press('Enter', 13);
  await waitFor(`location.hash === '#top-nav-heading-examples'`);
  assert.equal(await evaluate(`document.getElementById('top-nav-settings-activations').textContent.trim()`), '1');
  const whole = '#top-nav-heading-whole-menu';
  const mixed = '#top-nav-heading-linked-menu';
  const trigger = row => `${row} button[aria-haspopup="menu"]`;
  const panel = row => `document.getElementById(document.querySelector(${JSON.stringify(trigger(row))}).getAttribute('aria-controls'))`;
  const shown = row => `${panel(row)}.matches(':popover-open')`;
  const focusedTrigger = row => `document.activeElement === document.querySelector(${JSON.stringify(trigger(row))})`;
  async function click(selector) {
    const {x, y} = await evaluate(`(() => {
      const node = document.querySelector(${JSON.stringify(selector)});
      node.scrollIntoView({block: 'center', behavior: 'instant'});
      const rect = node.getBoundingClientRect();
      return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, x, y});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, x, y});
  }

  assert.deepEqual(await evaluate(`(${JSON.stringify([trigger(whole), trigger(mixed)])}).map(selector => {
    const button = document.querySelector(selector);
    const rect = button.getBoundingClientRect();
    return [rect.width, rect.height, !!button.querySelector('svg')];
  })`), [[28, 28, true], [28, 28, true]]);

  // Use real pointer hit testing: a synthetic click on the title would bypass
  // the chevron's full-row hit area and would not test the interaction boundary.
  await click(`${whole} .astryx-top-nav-heading__title`);
  await waitFor(shown(whole));
  assert.ok(await evaluate(`(${panel(whole)}).querySelectorAll('[role="menu"]').length === 1`));
  assert.ok(await evaluate(`document.activeElement === (${panel(whole)}).querySelector('[role="menu"]')`));
  await press('Escape', 27);
  await waitFor(`!${shown(whole)} && ${focusedTrigger(whole)}`);
  await click(`${whole} .astryx-top-nav-heading__end`);
  await waitFor(shown(whole));
  await click('.astryx-top-nav-heading__popover:popover-open .astryx-top-nav-heading__close-menu');
  await waitFor(`!${shown(whole)} && ${focusedTrigger(whole)}`);

  // Every passive part of a no-href header is a real pointer target, not
  // just the title and badge. Closing between hits proves each opens it.
  for (const part of [
    '.astryx-top-nav-heading__logo',
    '.astryx-top-nav-heading__secondary:first-child',
    '.astryx-top-nav-heading__secondary:last-child',
    'button[aria-haspopup="menu"]',
  ]) {
    await click(`${whole} ${part}`);
    await waitFor(shown(whole));
    await press('Escape', 27);
    await waitFor(`!${shown(whole)} && ${focusedTrigger(whole)}`);
  }

  // The unlinked padding in mixed mode must still open the menu. Dispatch
  // a physical hit in the row's end padding, outside every inline link.
  const paddingPoint = await evaluate(`(() => {
    const row = document.querySelector(${JSON.stringify(mixed)});
    row.scrollIntoView({block: 'center', behavior: 'instant'});
    const rect = row.getBoundingClientRect();
    return {x: rect.right - 2, y: rect.top + rect.height / 2};
  })()`);
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, button: 'left', clickCount: 1, ...paddingPoint});
  }
  await waitFor(shown(mixed));
  await press('Escape', 27);
  await waitFor(`!${shown(mixed)} && ${focusedTrigger(mixed)}`);

  for (const [link, hash] of [
    ['.astryx-top-nav-heading__logo', '#top-nav-heading-crowded'],
    ['a[href="#top-nav-workspace-suite"]', '#top-nav-workspace-suite'],
    ['a[href="#top-nav-heading-crowded"].astryx-top-nav-heading__title', '#top-nav-heading-crowded'],
    ['a[href="#top-nav-production-account"]', '#top-nav-production-account'],
  ]) {
    await click(`${mixed} ${link}`);
    await waitFor(`location.hash === ${JSON.stringify(hash)}`);
    assert.equal(await evaluate(shown(mixed)), false, `${link} must not open the menu`);
  }
  await evaluate(`document.querySelector(${JSON.stringify(trigger(mixed))}).focus()`);
  await press('Enter', 13);
  await waitFor(shown(mixed));
  await press('ArrowDown', 40);
  assert.ok(await evaluate(`document.activeElement === (${panel(mixed)}).querySelector('[role="menuitem"]')`));
  await press('Escape', 27);
  await waitFor(`!${shown(mixed)} && ${focusedTrigger(mixed)}`);

  assert.deepEqual(exceptions, []);
  console.log('TopNavHeading: named examples, RTL geometry, native links, and both menu boundaries passed');
});
