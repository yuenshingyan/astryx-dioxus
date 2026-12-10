import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8229'});
  const main = "document.getElementById('main-navigation-preview')";
  const balanced = "document.getElementById('balanced-navigation-preview')";
  const select = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const panel = trigger => `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const open = trigger => `(${trigger}.getAttribute('aria-expanded') === 'true' && ${panel(trigger)}.matches(':popover-open'))`;
  const closed = trigger => `(${trigger}.getAttribute('aria-expanded') === 'false' && !${panel(trigger)}.matches(':popover-open'))`;
  const hover = async (node, shouldScroll = true) => {
    const {x, y} = await evaluate(`(() => {
      const node = ${node};
      if (${shouldScroll}) node.scrollIntoView({block: 'center'});
      const bounds = node.getBoundingClientRect();
      return {x: bounds.left + bounds.width / 2, y: bounds.top + bounds.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
  };
  const pressEnter = async trigger => {
    await evaluate(`${trigger}.scrollIntoView({block: 'center'}); ${trigger}.focus()`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  };
  await waitFor(`${main}?.querySelector('[aria-current=page]')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${select('#top-nav-showcase-title')}.textContent`), 'Top Nav');
  assert.deepEqual(await evaluate(`[...${main}.querySelectorAll('a')].map(a => a.textContent.trim())`),
    ['Home', 'Products', 'About']);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === 'Main navigation'));
  const layout = await evaluate(`(() => {
    const nav = ${balanced}; nav.style.width = '720px';
    const [leading, center, end] = [...nav.children].map(node => node.getBoundingClientRect());
    const rect = nav.getBoundingClientRect();
    return [leading.x > end.x, Math.abs(center.x + center.width / 2 - (rect.x + rect.width / 2))];
  })()`);
  assert.ok(layout[0], 'leading slot is on the right in RTL');
  assert.ok(layout[1] <= 1, 'center slot stays centered with room for all slots');
  const wraps = await evaluate(`(() => {
    const nav = ${main}; nav.style.width = '300px';
    return nav.lastElementChild.getBoundingClientRect().top > nav.firstElementChild.getBoundingClientRect().top;
  })()`);
  assert.ok(wraps, 'end slot wraps below leading content when constrained');

  for (const [id, title] of [
    ['top-nav-centered-navigation', 'TopNav — Centered Navigation'],
    ['top-nav-enterprise-dashboard', 'TopNav — Enterprise Dashboard'],
    ['top-nav-hover-menu', 'TopNav — Hover Menu'],
    ['top-nav-marketing-navigation', 'TopNav — Mega Menu'],
    ['top-nav-multiple-dropdowns', 'TopNav — Multiple Dropdowns'],
    ['top-nav-with-logo', 'TopNav — With Logo'],
  ]) {
    assert.equal(await evaluate(`${select(`#${id} h3`)}.textContent`), title);
  }
  const centered = select('#top-nav-centered-navigation nav');
  assert.deepEqual(await evaluate(`[...${centered}.querySelector('.astryx-top-nav__center').querySelectorAll('a')].map(a => [a.textContent.trim(), a.getAttribute('aria-current')])`),
    [['Home', 'page'], ['Products', null], ['About', null]]);
  assert.deepEqual(await evaluate(`[...${centered}.lastElementChild.querySelectorAll('button')].map(button => button.getAttribute('aria-label'))`),
    ['Search', 'Profile']);
  const centeredLayout = await evaluate(`(() => {
    const nav = ${centered};
    nav.style.width = '720px';
    const [heading, links, actions] = [...nav.children].map(node => node.getBoundingClientRect());
    const bar = nav.getBoundingClientRect();
    nav.style.width = '220px';
    const wraps = [...nav.children].some(node => node.getBoundingClientRect().top >= nav.firstElementChild.getBoundingClientRect().bottom);
    return {flanks: heading.right <= links.left && links.right <= actions.left,
      offset: Math.abs((links.left + links.right - bar.left - bar.right) / 2), wraps};
  })()`);
  assert.ok(centeredLayout.flanks && centeredLayout.offset <= 1 && centeredLayout.wraps,
    'heading and controls flank centered links at wide widths and wrap at narrow widths');

  const dashboard = select('#top-nav-enterprise-dashboard nav');
  assert.deepEqual(await evaluate(`[...${dashboard}.querySelectorAll('a:has(svg)')].map(a => a.textContent.trim())`),
    ['My App', 'Dashboard', 'Reports']);
  assert.deepEqual(await evaluate(`[...${dashboard}.querySelectorAll('button[aria-label]')].map(button => button.getAttribute('aria-label'))`),
    ['Search', 'Notifications']);
  assert.equal(await evaluate(`${dashboard}.lastElementChild.querySelector('a').textContent.trim()`), 'Upgrade');
  assert.ok(await evaluate(`${dashboard}.lastElementChild.querySelector('a').classList.contains('astryx-button--primary')`),
    'Upgrade is the primary CTA');
  assert.equal(await evaluate(`${dashboard}.querySelector('[aria-current=page]').textContent.trim()`), 'Dashboard');
  for (const [scope, label, message] of [
    [centered, 'Search', 'Demo: search would open here'],
    [centered, 'Profile', 'Demo: your profile menu would open here'],
    [dashboard, 'Search', 'Demo: search would open here'],
    [dashboard, 'Notifications', 'Demo: your notifications would open here'],
  ]) {
    // Mark prior feedback so a repeated Search action must produce a fresh toast.
    await evaluate(`document.querySelectorAll('.astryx-hosted-toast').forEach(toast => toast.dataset.topNavPrior = 'true')`);
    const utility = `${scope}.querySelector('button[aria-label="${label}"]')`;
    assert.ok(await evaluate(`!!${utility}.querySelector('svg')`), `${label} has artwork`);
    await pressEnter(utility);
    await waitFor(`[...document.querySelectorAll('.astryx-hosted-toast:not([data-top-nav-prior])')].some(toast => toast.textContent.includes(${JSON.stringify(message)}))`);
  }

  const richMenu = select('#top-nav-hover-menu button[aria-haspopup=menu]');
  await hover(richMenu);
  await waitFor(open(richMenu));
  const firstRow = `${panel(richMenu)}.querySelector('[role=menuitem]')`;
  assert.match(await evaluate(`${firstRow}.textContent`), /Track and analyze user behavior/);
  assert.ok(await evaluate(`!!${firstRow}.querySelector('svg')`));
  assert.deepEqual(await evaluate(`[...${panel(richMenu)}.querySelectorAll('[role=menuitem]')].map(row => [
    row.querySelector('.astryx-nav-heading-menu-item__label').textContent,
    row.querySelector('.astryx-nav-heading-menu-item__description').textContent,
    !!row.querySelector('svg[aria-hidden=true]'), row.getAttribute('href')])`), [
    ['Analytics', 'Track and analyze user behavior', true, '#top-nav-hover-menu'],
    ['Security', 'Enterprise-grade protection', true, '#top-nav-hover-menu'],
    ['Automation', 'Streamline your workflows', true, '#top-nav-hover-menu'],
    ['Developer Tools', 'APIs, SDKs, and CLI tools', true, '#top-nav-hover-menu'],
  ], 'all four hover products retain ordered descriptions, decorative icons and local destinations');
  assert.equal(await evaluate(`${panel(richMenu)}.contains(document.activeElement)`), false,
    'hover preview does not move keyboard focus');
  await hover(firstRow, false);
  await pause(250);
  assert.ok(await evaluate(open(richMenu)), 'hover can transfer from trigger to menu');
  await hover(select('#top-nav-hover-menu h3'));
  await waitFor(closed(richMenu));

  const [products, resources] = [0, 1].map(index =>
    `document.querySelectorAll('#top-nav-multiple-dropdowns button[aria-haspopup=menu]')[${index}]`);
  await pressEnter(products);
  await waitFor(`${open(products)} && ${panel(products)}.contains(document.activeElement)`);
  await hover(resources);
  await waitFor(`${open(resources)} && ${closed(products)}`);
  assert.deepEqual(await evaluate(`[...${panel(resources)}.querySelectorAll('[role=menuitem]')].map(row => [
    row.textContent.trim(), row.getAttribute('href'), !!row.querySelector('svg'),
    !!row.querySelector('.astryx-nav-heading-menu-item__description')])`), [
    ['Documentation', '#top-nav-multiple-dropdowns', false, false],
    ['API Reference', '#top-nav-multiple-dropdowns', false, false],
    ['Community Forum', '#top-nav-multiple-dropdowns', false, false],
  ]);
  assert.deepEqual(await evaluate(`[...${panel(products)}.querySelectorAll('[role=menuitem]')].map(row => [
    row.querySelector('.astryx-nav-heading-menu-item__label').textContent,
    row.querySelector('.astryx-nav-heading-menu-item__description').textContent,
    !!row.querySelector('svg[aria-hidden=true]'), row.getAttribute('href')])`), [
    ['Analytics', 'Track behavior', true, '#top-nav-multiple-dropdowns'],
    ['Security', 'Enterprise protection', true, '#top-nav-multiple-dropdowns'],
  ]);
  const multiple = select('#top-nav-multiple-dropdowns nav');
  const assertOnlyOpen = async trigger => {
    assert.ok(await evaluate(open(trigger)));
    assert.equal(await evaluate(`${multiple}.querySelectorAll('[popover]:popover-open').length`), 1,
      'exactly one peer popup is visible');
  };
  await assertOnlyOpen(resources);
  // End the first keyboard-to-hover case before exercising pure hover switches.
  await hover(select('#top-nav-multiple-dropdowns h3'));
  await waitFor(closed(resources));
  // The controller deliberately suppresses re-entry for 300ms after closing.
  await pause(350);
  const pricing = `${multiple}.querySelector('.astryx-top-nav__start > a')`;
  await evaluate(`${pricing}.focus()`);
  for (const [next, previous] of [[products, resources], [resources, products], [products, resources]]) {
    await hover(next);
    await waitFor(`${open(next)} && ${closed(previous)}`);
    await assertOnlyOpen(next);
    assert.ok(await evaluate(`document.activeElement === ${pricing}`), 'hover switching does not steal focus');
    await pause(350);
  }
  // Activating either peer must also replace the current popup and focus its first row.
  for (const [next, previous] of [[resources, products], [products, resources]]) {
    await pressEnter(next);
    await waitFor(`${open(next)} && ${closed(previous)} && document.activeElement === ${panel(next)}.querySelector('[role=menuitem]')`);
    await assertOnlyOpen(next);
  }

  // End the keyboard-opened case before scrolling into another recipe.
  await pressEnter(products);
  await waitFor(`${closed(products)} && ${closed(resources)}`);

  const marketing = select('#top-nav-marketing-navigation nav');
  const mega = select('#top-nav-marketing-navigation button[aria-controls]');
  await evaluate(`${marketing}.style.width = '760px'`);
  await hover(mega);
  await waitFor(open(mega));
  const panelLayout = await evaluate(`(() => {
    const bar = ${marketing}.getBoundingClientRect();
    const [items, featured] = ${panel(mega)}.children;
    const box = ${panel(mega)}.getBoundingClientRect();
    return {edgeError: Math.max(Math.abs(bar.left - box.left), Math.abs(bar.right - box.right)),
      featuredAtEnd: featured.getBoundingClientRect().left >= items.getBoundingClientRect().right,
      promotion: featured.textContent, image: featured.querySelector('img')?.alt};
  })()`);
  assert.ok(panelLayout.edgeError <= 1, 'mega panel spans its own navigation bar');
  assert.ok(panelLayout.featuredAtEnd, 'promotion is beside the destinations at desktop widths');
  assert.match(panelLayout.promotion, /Read the announcement/);
  assert.equal(panelLayout.image, 'Team collaboration');
  assert.deepEqual(await evaluate(`[...${panel(mega)}.querySelectorAll('.astryx-top-nav-mega-menu-item')].map(row => [
    row.querySelector('.astryx-top-nav-mega-menu-item__title').textContent,
    row.querySelector('.astryx-top-nav-mega-menu-item__description').textContent,
    !!row.querySelector('svg[aria-hidden=true]')])`), [
    ['Analytics', 'Track and analyze user behavior across your apps', true],
    ['Security', 'Enterprise-grade protection for your data', true],
    ['Automation', 'Streamline workflows with intelligent tools', true],
    ['Developer Tools', 'APIs, SDKs, and CLI for integration', true],
    ['Global Network', 'Low-latency edge infra in 40+ regions', true],
  ], 'all five mega destinations retain ordered rich content');
  assert.match(panelLayout.promotion, /What's new in v4\.0/);
  assert.match(panelLayout.promotion, /AI-powered analytics and real-time collaboration\./);
  assert.ok(await evaluate(`${panel(mega)}.lastElementChild.querySelector('img').complete && ${panel(mega)}.lastElementChild.querySelector('img').naturalWidth > 0`),
    'promotion image has loaded, not merely an alt attribute');
  assert.equal(await evaluate(`${panel(mega)}.lastElementChild.querySelector('a').getAttribute('href')`), '#top-nav-marketing-navigation');
  assert.deepEqual(await evaluate(`[...${marketing}.lastElementChild.querySelectorAll('a')].map(a => a.textContent.trim())`), ['Sign in', 'Get started']);
  // A manual popover remains in the top layer while its anchor scrolls away.
  // Finish its hover lifecycle before pointer-testing the following recipe.
  await hover(select('#top-nav-marketing-navigation h3'));
  await waitFor(closed(mega));

  const logo = select('#top-nav-with-logo .astryx-top-nav__heading a');
  assert.equal(await evaluate(`${logo}.getAttribute('href')`), '#top-nav-with-logo');
  assert.ok(await evaluate(`!!${logo}.querySelector('svg[aria-hidden=true]')`));
  assert.equal(await evaluate(`${logo}.textContent.trim()`), 'My App');
  assert.equal(await evaluate(`${logo}.querySelectorAll('a,button,input,[tabindex]').length`), 0,
    'brand is one link, without nested interactive controls');
  const workspace = select('#top-nav-with-logo nav');
  assert.deepEqual(await evaluate(`[...${workspace}.querySelector('.astryx-top-nav__start').querySelectorAll('a')].map(a => [a.textContent.trim(), a.getAttribute('aria-current')])`),
    [['Overview', 'page'], ['Analytics', null], ['Reports', null]]);
  const click = async node => {
    await evaluate(`${node}.scrollIntoView({block: 'center', behavior: 'instant'})`);
    await hover(node, false);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    // Check the hit area, not just DOM presence: top-layer panels can cover it.
    const point = `(() => {
      const node = ${node};
      const r = node.getBoundingClientRect();
      const x = r.x + r.width / 2, y = r.y + r.height / 2;
      const control = node.closest('a,button') ?? node;
      return {x, y, reachable: control.contains(document.elementFromPoint(x, y))};
    })()`;
    assert.ok(await evaluate(`${point}.reachable`), `${node} is reachable by pointer`);
    const {x, y} = await evaluate(point);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, x, y});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', buttons: 0, clickCount: 1, x, y});
  };
  // Observe native activation, then cancel only navigation to keep the fixture mounted.
  await evaluate(`window.topNavBrandPicks = []; ${logo}.addEventListener('click', event => {
    window.topNavBrandPicks.push({href: event.currentTarget.getAttribute('href'),
      trusted: event.isTrusted, cancelled: event.defaultPrevented});
    event.preventDefault();
  })`);
  const brandTargets = [`${logo}.querySelector('svg')`, `${logo}.querySelector('.astryx-top-nav-heading__title')`];
  for (const [index, target] of brandTargets.entries()) {
    await click(target);
    assert.equal(await evaluate('window.topNavBrandPicks.length'), index + 1,
      `${target} produces its own native brand activation`);
  }
  await pressEnter(logo);
  assert.deepEqual(await evaluate('window.topNavBrandPicks'), Array.from({length: 3}, () =>
    ({href: '#top-nav-with-logo', trusted: true, cancelled: false})),
  'logo artwork, title and Enter activate the brand link');
  const profile = select('#top-nav-with-logo button[aria-label=Profile]');
  assert.ok(await evaluate(`${profile}.classList.contains('astryx-button--ghost') && !!${profile}.querySelector('svg[aria-hidden=true]')`));
  for (const activate of [pressEnter, click]) {
    await evaluate(`document.querySelectorAll('.astryx-hosted-toast').forEach(toast => toast.dataset.topNavPrior = 'true')`);
    await activate(profile);
    await waitFor("[...document.querySelectorAll('.astryx-hosted-toast:not([data-top-nav-prior])')].some(toast => toast.textContent.includes('Demo: your profile menu would open here'))");
  }
  assert.deepEqual(exceptions, []);
  console.log('TopNav: landmark, wrapping, and seven showcase compositions passed');
});
