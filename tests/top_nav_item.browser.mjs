import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8219'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const basic = '#top-nav-item-basic';
  const showcase = '#top-nav-item-showcase';
  const fixture = '#top-nav-item-interactions';
  await waitFor(`!!${query(`${fixture} button`)}`);
  await send('Page.bringToFront');
  assert.deepEqual(await evaluate(`(() => {
    const items = section => [...document.querySelectorAll(section + ' .astryx-top-nav__start > a')];
    const states = section => items(section).map(node => [node.textContent.trim(), node.getAttribute('aria-current'),
      node.getAttribute('href'), node.getAttribute('aria-disabled'), node.getAttribute('data-icon-only')]);
    const nav = ${query(`${showcase} nav`)};
    const [dashboard, projects, reports, archived] = items('${showcase}');
    const search = nav.querySelector('.astryx-top-nav__end svg');
    return {
      basicTitle: ${query(`${basic} h3`)}.textContent,
      basicLinks: states('${basic}'),
      showcaseTitles: [${query('#top-nav-item-examples > h2')}.textContent, ${query(`${showcase} h3`)}.textContent],
      landmark: nav.getAttribute('aria-label'),
      heading: nav.querySelector('.astryx-top-nav__heading').textContent.trim(),
      showcaseLinks: states('${showcase}'),
      iconsPerLink: [dashboard, projects, reports, archived].map(node => node.querySelectorAll('svg').length),
      decorativeHome: !!dashboard.querySelector('svg')?.closest('[aria-hidden="true"]'),
      decorativeEndSearch: !!search?.querySelector('circle') && !!search.closest('[aria-hidden="true"]'),
      archivedLink: [archived.getAttribute('role'), archived.tabIndex],
    };
  })()`), {
    basicTitle: 'TopNavItem — Basic',
    basicLinks: [['Dashboard', 'page', basic, null, null], ['Projects', null, basic, null, null],
      ['Reports', null, basic, null, null]],
    showcaseTitles: ['TopNavItem', 'Top Nav Item'],
    landmark: 'Navigation items demo',
    heading: 'App',
    showcaseLinks: [['Dashboard', 'page', showcase, null, null], ['Projects', null, showcase, null, null],
      ['Reports', null, showcase, null, null], ['Archived', null, null, 'true', null]],
    iconsPerLink: [1, 0, 0, 0],
    decorativeHome: true,
    decorativeEndSearch: true,
    archivedLink: ['link', 0],
  });

  const iconOnly = query(`${fixture} [aria-label="Open Basic example"]`);
  const replacement = query(`${fixture} a[href="${showcase}"]`);
  assert.ok(await evaluate(`(() => {
    const item = ${iconOnly};
    const box = item.getBoundingClientRect();
    const glyph = item.querySelector('svg').getBoundingClientRect();
    return item.textContent.trim() === '' && box.width > 0 && Math.abs(box.width - box.height) < 0.1 &&
      Math.abs(box.left + box.width / 2 - glyph.left - glyph.width / 2) < 0.1 &&
      Math.abs(box.top + box.height / 2 - glyph.top - glyph.height / 2) < 0.1;
  })()`), 'icon-only item must be square with centered artwork and no visible label');
  assert.equal(await evaluate(`${replacement}.textContent.trim()`), 'All projects');

  const selected = query(`${showcase} [aria-current=page]`);
  const ordinary = query(`${showcase} .astryx-top-nav__start > a:nth-child(2)`);
  const archived = query(`${showcase} [aria-disabled=true]`);
  const background = node => evaluate(`getComputedStyle(${node}).backgroundColor`);
  const selectedFill = await background(selected);
  const normalFill = await background(ordinary);
  const disabledFill = await background(archived);
  assert.notEqual(selectedFill, normalFill);
  const hoverFill = await evaluate(`(() => {
    const probe = document.createElement('span');
    probe.style.backgroundColor = 'var(--color-overlay-hover)';
    ${ordinary}.append(probe);
    const color = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return color;
  })()`);
  assert.notEqual(hoverFill, normalFill);
  for (const [node, fill] of [[ordinary, hoverFill], [selected, selectedFill], [archived, disabledFill]]) {
    const {x, y} = await evaluate(`(() => {
      ${node}.scrollIntoView({block: 'center', behavior: 'instant'});
      const rect = ${node}.getBoundingClientRect();
      return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await waitFor(`${node}.matches(':hover')`);
    assert.equal(await background(node), fill);
  }

  const disabled = query(`${fixture} [aria-disabled=true]`);
  const action = query(`${fixture} button`);
  const count = `${query('#top-nav-item-count')}.textContent.trim()`;
  assert.deepEqual(await evaluate(`[${disabled}.hasAttribute('href'), ${disabled}.hasAttribute('target'), ${disabled}.tabIndex]`), [false, false, 0]);
  assert.equal(await evaluate(`${disabled}.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true}))`), false);
  const disabledCenter = await evaluate(`(() => {
    const item = ${disabled};
    item.scrollIntoView({block: 'center', behavior: 'instant'});
    const box = item.getBoundingClientRect();
    return {x: box.left + box.width / 2, y: box.top + box.height / 2};
  })()`);
  assert.ok(await evaluate(`${disabled}.contains(document.elementFromPoint(${disabledCenter.x}, ${disabledCenter.y}))`));
  for (const [button, buttons] of [['left', 1], ['middle', 4]]) {
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...disabledCenter, button, buttons, clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...disabledCenter, button, clickCount: 1});
  }
  async function press(key, code, windowsVirtualKeyCode, text) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  }
  await evaluate(`${disabled}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await press(' ', 'Space', 32, ' ');
  assert.equal(await evaluate(count), '0');
  assert.equal(await evaluate('location.hash'), '');
  await evaluate(`${action}.focus()`);
  await press(' ', 'Space', 32, ' ');
  await waitFor(`${count} === '1'`);
  assert.ok(await evaluate(`document.activeElement === ${action}`));

  const {nodes} = await send('Accessibility.getFullAXTree');
  const linksNamed = name => nodes.filter(node => !node.ignored && node.role?.value === 'link' && node.name?.value === name);
  assert.ok(linksNamed('Open Basic example').length);
  assert.ok(linksNamed('All projects').length);
  assert.ok(linksNamed('Archived').some(node => node.properties?.some(property => property.name === 'disabled' && property.value.value === true)));
  assert.deepEqual(exceptions, []);
  console.log('TopNavItem: named examples, icon-only layout, accessible names, hover, and disabled activation passed');
});
