import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, pause, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8264'});
  const triggerFor = label =>
    `document.querySelector('#top-nav-mega-menu-examples nav[aria-label="${label}"] button[aria-controls]')`;
  const disclosure = trigger => `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const trigger = triggerFor('Mega menu demo');
  const panel = disclosure(trigger);
  const isOpen = panel => `${panel}.matches(':popover-open')`;
  const pointer = (element, type) => `${element}.dispatchEvent(new PointerEvent('${type}', {pointerType:'mouse'}))`;
  const timedChange = async (target, surface, type, expanded, delay) => {
    const elapsed = await evaluate(`new Promise((resolve, reject) => {
      const start = performance.now();
      const observer = new MutationObserver(() => {
        if (${surface}.matches(':popover-open') !== ${expanded}) return;
        observer.disconnect();
        clearTimeout(timeout);
        resolve(performance.now() - start);
      });
      observer.observe(${surface}, {attributeFilter: ['data-open']});
      const timeout = setTimeout(() => {
        observer.disconnect();
        reject(new Error('Expected hover transition did not occur'));
      }, 5000);
      ${pointer(target, type)};
    })`);
    assert.ok(elapsed >= delay - 1, `Expected at least ${delay} ms for ${type}, observed ${elapsed}`);
  };
  const key = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code:key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code:key, windowsVirtualKeyCode});
  };
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await key('Enter', 13, '\r');
  await waitFor(`${panel}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(`[...${panel}.querySelectorAll('a[href]')].map(link => link.hash)`),
    ['#mega-deploy', '#mega-docs', '#mega-api', '#mega-security', '#mega-changelog']);
  // Pinned Showcase content/composition contract, not a visual-parity test.
  assert.deepEqual(await evaluate(`(() => {
    const nav = ${trigger}.closest('nav');
    const items = ${panel}.querySelector(':scope > .astryx-top-nav-mega-menu__items');
    const featured = ${panel}.querySelector(':scope > .astryx-top-nav-mega-menu__featured');
    const card = featured.querySelector(':scope > .astryx-top-nav-mega-menu-featured-card');
    const cta = card.querySelector('a');
    return {
      trigger: ${trigger}.textContent.trim(),
      items: [...items.querySelectorAll('a')].map(link => ({
        title: link.querySelector('.astryx-top-nav-mega-menu-item__title').textContent,
        description: link.querySelector('.astryx-top-nav-mega-menu-item__description').textContent,
        artwork: !!link.querySelector('svg[aria-hidden="true"][width="20"][height="20"]'),
      })),
      featuredCount: featured.children.length,
      title: card.querySelector('.astryx-top-nav-mega-menu-featured-card__title').textContent,
      description: card.querySelector('.astryx-top-nav-mega-menu-featured-card__description').textContent,
      label: cta.firstElementChild.textContent,
      href: cta.getAttribute('href'),
      image: card.querySelector('img') !== null,
      searchArtwork: !!nav.querySelector('svg[aria-hidden="true"] path[d^="M21 21"]'),
    };
  })()`), {
    trigger: 'Products',
    items: [
      {title:'Deploy', description:'Ship to production in seconds', artwork:true},
      {title:'Documentation', description:'Guides, references, and tutorials', artwork:true},
      {title:'API', description:'Programmatic access to all features', artwork:true},
      {title:'Security', description:'Enterprise-grade protection', artwork:true},
    ],
    featuredCount: 1,
    title: "What's New",
    description: 'Check out our latest features and improvements in the Q2 release.',
    label: 'Read the changelog', href: '#mega-changelog', image: false, searchArtwork: true,
  });
  const geometry = await evaluate(`(() => {
    const nav = ${trigger}.closest('nav').getBoundingClientRect();
    const surface = ${panel}.getBoundingClientRect();
    const [items, featured] = [...${panel}.children].map(node => node.getBoundingClientRect());
    return {width: surface.width - nav.width, left: surface.left - nav.left,
      top: surface.top - nav.bottom, gap: featured.left - items.right};
  })()`);
  assert.ok(Math.abs(geometry.width) <= 1 && Math.abs(geometry.left) <= 1, JSON.stringify(geometry));
  assert.ok(Math.abs(geometry.top) <= 1 && geometry.gap > 0, JSON.stringify(geometry));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Products'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'link' && node.name?.value.startsWith('Read the changelog')));
  await key('Tab', 9);
  await waitFor(`document.activeElement === ${panel}.querySelector('a')`);
  await key('Escape', 27);
  const closed = `!${panel}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'false'`;
  await waitFor(`${closed} && document.activeElement === ${trigger}`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${panel}.matches(':popover-open')`);
  await evaluate("document.getElementById('mega-deploy').click()");
  await waitFor(closed);
  await evaluate(`${trigger}.click()`);
  await waitFor(isOpen(panel));
  await evaluate(`${panel}.querySelector('.astryx-top-nav-mega-menu__featured a').click()`);
  await waitFor("location.hash === '#mega-changelog' && document.querySelector('#mega-changelog:target') !== null");
  // The card's parent-dismissal contract is separate from this showcase recipe.
  await evaluate(`${trigger}.focus()`);
  await key('Escape', 27);
  await waitFor(closed);

  const basic = triggerFor('Main navigation');
  const basicPanel = disclosure(basic);
  await evaluate(`${basic}.scrollIntoView({block:'center'}); ${basic}.focus()`);
  await timedChange(basic, basicPanel, 'pointerenter', true, 150);
  assert.equal(await evaluate(`document.activeElement === ${basic}`), true);
  assert.deepEqual(await evaluate(`[...${basicPanel}.querySelectorAll('a[href]')].map(link => link.hash)`),
    ['#mega-deploy', '#mega-docs']);
  assert.equal(await evaluate(`${basic}.textContent.trim()`), 'Products');
  assert.deepEqual(await evaluate(`[...${basicPanel}.querySelectorAll('a[href]')].map(link => ({
    title: link.querySelector('.astryx-top-nav-mega-menu-item__title').textContent,
    description: link.querySelector('.astryx-top-nav-mega-menu-item__description').textContent,
    artwork: !!link.querySelector('svg[aria-hidden="true"]'),
  }))`), [
    {title:'Deploy', description:'Ship to production in seconds', artwork:true},
    {title:'Documentation', description:'Guides, references, and tutorials', artwork:true},
  ]);
  assert.equal(await evaluate(`${basicPanel}.querySelector('.astryx-top-nav-mega-menu__featured') === null`), true);
  // Cross the gap between trigger and panel without closing the hover preview.
  await evaluate(`${pointer(basic, 'pointerleave')}; ${pointer(basicPanel, 'pointerenter')}`);
  await pause(300);
  assert.equal(await evaluate(isOpen(basicPanel)), true);
  await timedChange(basicPanel, basicPanel, 'pointerleave', false, 250);

  const custom = triggerFor('Custom slot navigation');
  const customPanel = disclosure(custom);
  const changes = "document.querySelector('#top-nav-mega-menu-custom-slots output').textContent.trim()";
  await evaluate(`${custom}.scrollIntoView({block:'center'}); ${pointer(custom, 'pointerenter')}; ${pointer(custom, 'pointerleave')}`);
  await pause(370);
  assert.equal(await evaluate(isOpen(customPanel)), false);
  assert.equal(await evaluate(changes), '');
  await timedChange(custom, customPanel, 'pointerenter', true, 320);
  assert.equal(await evaluate(`${customPanel}.querySelector('a').textContent`), 'Documentation index');
  assert.equal(await evaluate(`${customPanel}.querySelector('aside').textContent`), 'Latest resources');
  await timedChange(custom, customPanel, 'pointerleave', false, 420);
  assert.equal(await evaluate(changes), 'open closed');
  // The controller ignores re-entry for 300 ms after a close to prevent a
  // disappearing panel from reopening itself. Start a separate hover gesture
  // after that guard, rather than treating an ignored enter as a lost timer.
  await pause(350);
  // Confirming a hover preview must not emit a duplicate open notification.
  await timedChange(custom, customPanel, 'pointerenter', true, 320);
  await evaluate(`${custom}.click(); ${pointer(custom, 'pointerleave')}`);
  await pause(470);
  assert.equal(await evaluate(isOpen(customPanel)), true);
  assert.equal(await evaluate(changes), 'open closed open');
  await evaluate(`${custom}.click()`);
  await waitFor(`!${isOpen(customPanel)}`);
  await waitFor(`${changes} === 'open closed open closed'`);

  await send('Emulation.setDeviceMetricsOverride', {width:400, height:800, deviceScaleFactor:1, mobile:false});
  const drawer = "document.getElementById('mega-menu-demo-drawer')";
  const drawerTrigger = `${drawer}.querySelector('nav button[aria-controls]')`;
  const drawerContent = disclosure(drawerTrigger);
  const firstDrawerItem = `${drawerContent}.querySelector('a')`;
  await evaluate("document.querySelector('button[aria-controls=mega-menu-demo-drawer]').click()");
  await waitFor(`${drawer}.open`);
  assert.equal(await evaluate(`${drawerContent}.inert && !${drawerContent}.hasAttribute('popover')`), true);
  await evaluate(`${drawerTrigger}.focus(); ${firstDrawerItem}.focus()`);
  assert.equal(await evaluate(`document.activeElement === ${drawerTrigger}`), true);
  await key('Enter', 13, '\r');
  await waitFor(`${drawerTrigger}.getAttribute('aria-expanded') === 'true' && !${drawerContent}.inert`);
  await key('Tab', 9);
  await waitFor(`document.activeElement === ${firstDrawerItem}`);
  // Drawer entrance translation can round transformed bounds before it finishes.
  await waitFor(`${drawer}.querySelector('.astryx-mobile-nav__drawer').getAnimations().every(animation => animation.playState === 'finished')`);
  const drawerLayout = await evaluate(`(() => {
    const links = ${drawerContent}.querySelectorAll('a');
    const security = links[3].getBoundingClientRect();
    const cta = links[4].getBoundingClientRect();
    return {iconWidth: links[0].querySelector('svg').parentElement.getBoundingClientRect().width,
      featuredBelow: cta.top > security.bottom};
  })()`);
  assert.deepEqual(drawerLayout, {iconWidth:32, featuredBelow:true});
  await evaluate(`${drawerTrigger}.focus()`);
  await key('Enter', 13, '\r');
  await waitFor(`${drawerContent}.inert && ${drawerTrigger}.getAttribute('aria-expanded') === 'false'`);
  assert.deepEqual(exceptions, []);
  console.log('TopNavMegaMenu: desktop disclosure, slot layout, named examples, hover delays, notifications, and inline drawer passed');
});
