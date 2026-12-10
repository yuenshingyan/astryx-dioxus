import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8239'});
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const basic = 'mobile-nav-preview';
  const dialog = byId(basic);
  const trigger = byId(`open-${basic}`);
  const panel = `${dialog}.firstElementChild`;
  const closeButton = `${dialog}.querySelector('button[aria-label="Close navigation"]')`;
  const resize = width => send('Emulation.setDeviceMetricsOverride', {
    width, height: 900, deviceScaleFactor: 1, mobile: false,
  });
  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {})});
    }
  };
  const open = async (id, shouldFocus = true) => {
    const button = byId(`open-${id}`);
    const target = byId(id);
    // Resolve as soon as the native dialog opens, not one polling interval into the slide.
    await evaluate(`new Promise(resolve => {
      const dialog = ${target};
      const observer = new MutationObserver(() => {
        if (dialog.matches(':modal')) { observer.disconnect(); resolve(); }
      });
      observer.observe(dialog, {attributes: true, attributeFilter: ['open']});
      ${button}.${shouldFocus ? 'focus' : 'blur'}();
      ${button}.click();
    })`);
  };
  const settled = id => waitFor(`${byId(id)}.firstElementChild.getAnimations().length === 0`);
  const edge = async (id, physicalEdge) => {
    await settled(id);
    const node = byId(id);
    assert.ok(await evaluate(`Math.abs(${node}.firstElementChild.getBoundingClientRect().${physicalEdge} - ${node}.getBoundingClientRect().${physicalEdge}) < 1`));
  };
  const closedAndRestored = id => waitFor(`!${byId(id)}.open && document.activeElement === ${byId(`open-${id}`)}`);
  const placeTrigger = side => evaluate(`${trigger}.style.cssText = 'position: fixed; top: 20px; ${side}: 16px'`);
  const direction = dir => evaluate(`document.getElementById('mobile-nav-examples').dir = '${dir}'`);

  await waitFor(`${trigger} && ${dialog} && !${dialog}.open`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#mobile-nav-examples > h3'), heading => heading.textContent)`), [
    'MobileNav — Basic Drawer', 'MobileNav — End Side Drawer', 'MobileNav', 'MobileNav — Without Title',
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const button = ${trigger};
    return [button.tagName, button.getAttribute('aria-label'), button.getAttribute('aria-controls'),
      button.getAttribute('aria-haspopup'), button.querySelector('svg path')?.getAttribute('d')];
  })()`), ['BUTTON', 'Open Navigation', basic, 'dialog', 'M4 6h16M4 12h16M4 18h16']);
  await placeTrigger('left');
  await open(basic);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'true');
  assert.deepEqual(await evaluate(`Array.from(${dialog}.querySelectorAll('.astryx-side-nav-section'), section => ({
    title: section.querySelector('.astryx-side-nav-section__title').textContent,
    items: Array.from(section.querySelectorAll('a'), link => link.textContent.trim()),
    localLinks: Array.from(section.querySelectorAll('a'), link => link.getAttribute('href')),
  }))`), [
    {title: 'Main', items: ['Dashboard', 'Projects', 'Analytics'], localLinks: Array(3).fill('#mobile-nav-examples')},
    {title: 'Settings', items: ['General', 'Team'], localLinks: Array(2).fill('#mobile-nav-examples')},
  ], 'Basic Drawer preserves the pinned section/item recipe with offline local links');
  assert.equal(await evaluate(`${dialog}.querySelector('a[aria-current="page"]').textContent.trim()`), 'Dashboard');
  assert.ok(await evaluate(`${dialog}.contains(document.activeElement)`));
  await edge(basic, 'left');
  assert.equal(await evaluate(`${panel}.getBoundingClientRect().width`), 320);
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const role of ['dialog', 'navigation']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === 'Navigation'));
  }
  await key('Escape', 27);
  await closedAndRestored(basic);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'false');

  // Reopening from the other half recomputes placement. RTL flips logical side,
  // and an unfocused trigger can be found via its aria-controls reference.
  await placeTrigger('right');
  await open(basic);
  await edge(basic, 'right');
  assert.equal(await evaluate(`${dialog}.dataset.resolvedSide`), 'end');
  await evaluate(`${closeButton}.click()`);
  await closedAndRestored(basic);
  await direction('rtl');
  await open(basic, false);
  await edge(basic, 'right');
  assert.equal(await evaluate(`${dialog}.dataset.resolvedSide`), 'start');
  await key('Escape', 27);
  await waitFor(`!${dialog}.open`);

  const end = 'mobile-nav-end';
  const endPanel = `${byId(end)}.firstElementChild`;
  const assertRecipe = async (id, title, sections, iconCount) => {
    const target = byId(id);
    assert.equal(await evaluate(`${target}.querySelector('.astryx-mobile-nav__title')?.textContent ?? null`), title);
    assert.deepEqual(await evaluate(`Array.from(${target}.querySelectorAll('.astryx-side-nav-section'), section => ({
      title: section.querySelector('.astryx-side-nav-section__title').textContent,
      items: Array.from(section.querySelectorAll('a'), link => link.textContent.trim()),
    }))`), sections, `${id}: ordered section and item recipe`);
    assert.equal(await evaluate(`${target}.querySelectorAll('.astryx-side-nav-item__icon svg').length`), iconCount);
    assert.ok(await evaluate(`Array.from(${target}.querySelectorAll('a')).every(link => link.getAttribute('href') === '#mobile-nav-examples')`),
      `${id}: offline local-link adaptation`);
  };
  const assertMenuTrigger = async id => {
    assert.deepEqual(await evaluate(`(() => {
      const button = ${byId(`open-${id}`)};
      return [button.tagName, button.getAttribute('aria-label'), button.getAttribute('aria-controls'),
        button.getAttribute('aria-haspopup'), button.classList.contains('astryx-button--ghost'),
        button.getAttribute('data-icon-only'), button.querySelector('svg path')?.getAttribute('d')];
    })()`), ['BUTTON', 'Open Navigation', id, 'dialog', true, 'true', 'M4 6h16M4 12h16M4 18h16']);
  };
  assert.equal(await evaluate(`${byId(`open-${end}`)}.textContent.trim()`), 'Open from Right');
  assert.equal(await evaluate(`${byId(end)}.dataset.side`), 'end');
  await open(end);
  await assertRecipe(end, 'Settings', [{title: 'Settings', items: ['General', 'Team']}], 2);
  await edge(end, 'left');
  await key('Escape', 27);
  await closedAndRestored(end);
  await direction('ltr');
  await open(end);
  assert.ok(await evaluate(`(() => {
    const drawer = ${endPanel};
    const slide = drawer.getAnimations()[0];
    if (!slide) return false;
    slide.pause();
    slide.currentTime = 0;
    const from = drawer.getBoundingClientRect().left;
    slide.finish();
    return from > drawer.getBoundingClientRect().left;
  })()`), 'the end drawer travels in from the right in LTR');
  await edge(end, 'right');
  await key('Escape', 27);
  await closedAndRestored(end);

  await assertMenuTrigger('mobile-nav-showcase');
  await open('mobile-nav-showcase');
  await assertRecipe('mobile-nav-showcase', 'Navigation', [
    {title: 'Main', items: ['Dashboard', 'Projects', 'Analytics']},
    {title: 'Settings', items: ['General', 'Team']},
  ], 0);
  assert.equal(await evaluate(`${byId('mobile-nav-showcase')}.querySelector('a[aria-current="page"]').textContent.trim()`), 'Dashboard');
  assert.equal(await evaluate(`${byId('open-mobile-nav-showcase')}.getAttribute('aria-expanded')`), 'true');
  await key('Escape', 27);
  await closedAndRestored('mobile-nav-showcase');
  const untitled = 'mobile-nav-without-title';
  await assertMenuTrigger(untitled);
  await open(untitled);
  await assertRecipe(untitled, null, [{title: 'Main', items: ['Dashboard', 'Projects']}], 2);
  assert.equal(await evaluate(`${byId(untitled)}.querySelector('h2')`), null,
    'Without Title omits the heading, not the dismiss control');
  assert.equal(await evaluate(`${byId(untitled)}.querySelector('.astryx-mobile-nav__header').childElementCount`), 1);
  assert.equal(await evaluate(`${byId(untitled)}.querySelector('.astryx-mobile-nav__header').firstElementChild.getAttribute('aria-label')`), 'Close navigation');
  assert.equal(await evaluate(`${byId(untitled)}.querySelector('nav').getAttribute('aria-label')`), 'Navigation');
  assert.equal(await evaluate(`${byId(untitled)}.getAttribute('aria-label')`), 'Navigation');
  await key('Escape', 27);
  await closedAndRestored(untitled);

  // Exercise explicit logical sides independently of auto, and arbitrary widths
  // on both sides of the cap. SSR tests verify these values enter via props;
  // these runtime overrides isolate the existing controller/CSS geometry contract.
  const originalStyle = await evaluate(`${dialog}.getAttribute('style')`);
  for (const dir of ['ltr', 'rtl']) {
    await direction(dir);
    for (const side of ['start', 'end']) {
      for (const viewport of [1000, 360]) {
        await resize(viewport);
        for (const width of [217, 413, 537]) {
          await evaluate(`${dialog}.dataset.side = '${side}'; ${dialog}.style.setProperty('--_mobile-nav-width', '${width}px')`);
          await open(basic);
          const physicalEdge = (side === 'start') === (dir === 'ltr') ? 'left' : 'right';
          await edge(basic, physicalEdge);
          const actual = await evaluate(`${panel}.getBoundingClientRect().width`);
          assert.ok(Math.abs(actual - Math.min(width, viewport * 0.85)) < 1,
            `${dir}/${side}: width ${width} at ${viewport}px, got ${actual}`);
          await key('Escape', 27);
          await closedAndRestored(basic);
        }
      }
    }
  }
  await evaluate(`${dialog}.dataset.side = 'auto'; ${dialog}.setAttribute('style', ${JSON.stringify(originalStyle)})`);
  await direction('ltr');

  await resize(360);
  await placeTrigger('left');
  await open(basic);
  await edge(basic, 'left');
  assert.ok(await evaluate(`Math.abs(${panel}.getBoundingClientRect().width - 0.85 * innerWidth) < 1`));
  const backdrop = {x: 348, y: 450};
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {...backdrop, type, button: 'left', clickCount: 1});
  }
  await closedAndRestored(basic);

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse)').matches`);
  const touch = (type, point) => send('Input.dispatchTouchEvent', {
    type, touchPoints: point ? [{...point, id: 1}] : [],
  });
  const tap = async point => {
    await touch('touchStart', point);
    await touch('touchEnd');
  };
  // Use the long end of the source's motion scale to leave time for CDP input.
  await evaluate(`(() => {
    ${dialog}.style.setProperty('--duration-medium', '545ms');
    const filler = document.createElement('div');
    filler.style.blockSize = '1200px';
    ${dialog}.querySelector('nav').append(filler);
  })()`);
  await open(basic);
  assert.ok(await evaluate(`(() => {
    const content = ${dialog}.querySelector('nav');
    return content.scrollHeight > content.clientHeight && ${dialog}.hasAttribute('data-entering') &&
      document.elementFromPoint(80, 300) === ${dialog};
  })()`));
  await tap(backdrop);
  assert.ok(await evaluate(`${dialog}.open && ${dialog}.dataset.open === 'true' && ${dialog}.hasAttribute('data-entering')`));
  await touch('touchStart', {x: 80, y: 360});
  await touch('touchMove', {x: 80, y: 260});
  assert.ok(await evaluate(`${dialog}.hasAttribute('data-entering')`));
  await settled(basic);
  await touch('touchMove', {x: 80, y: 190});
  await touch('touchEnd');
  assert.equal(await evaluate(`${dialog}.querySelector('nav').scrollTop`), 0);
  assert.ok(await evaluate(`${dialog}.open && !${dialog}.hasAttribute('data-entering')`));
  await tap(backdrop);
  await closedAndRestored(basic);

  await open(basic);
  assert.ok(await evaluate(`${dialog}.hasAttribute('data-entering') && !${closeButton}.closest('[inert], [aria-hidden="true"]')`));
  await evaluate(`${closeButton}.focus()`);
  await key('Enter', 13);
  await closedAndRestored(basic);
  await open(basic);
  assert.ok(await evaluate(`${dialog}.hasAttribute('data-entering')`));
  await evaluate(`${closeButton}.click()`); // Pointer-independent activation, as used by some AT.
  await closedAndRestored(basic);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await open(basic);
  assert.equal(await evaluate(`${dialog}.hasAttribute('data-entering')`), false);
  await tap(backdrop);
  await closedAndRestored(basic);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  // Exercise the actual AppShell provider, not an inline mock panel.
  const shell = `document.querySelector('#app-shell-examples .astryx-app-shell')`;
  const shellToggle = `${shell}.querySelector('[data-testid="mobile-nav-toggle"]')`;
  const shellDialog = `${shell}.querySelector('dialog')`;
  const shellRail = `${shell}.querySelector('.astryx-app-shell-side .astryx-side-nav')`;
  await resize(767);
  await waitFor(`${shellToggle} && ${shellDialog} && !${shellRail}`);
  assert.ok(await evaluate(`${shellToggle}.getAttribute('aria-controls') === ${shellDialog}.id`));
  await evaluate(`${shellToggle}.focus(); ${shellToggle}.click()`);
  await waitFor(`${shellDialog}.matches(':modal') && ${shellToggle}.getAttribute('aria-expanded') === 'true'`);
  await evaluate(`${shellDialog}.querySelector('button[aria-label="Close navigation"]').click()`);
  await waitFor(`!${shellDialog}.open && ${shellToggle}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${shellToggle}`);
  await resize(768);
  await waitFor(`${shellRail} && !${shellToggle} && !${shellDialog}`);
  assert.equal(await evaluate(`${shellRail}.closest('dialog')`), null,
    'desktop SideNav is persistent page navigation, not a modal drawer');
  await evaluate(`window.__mobileNavDesktopRail = ${shellRail}`);
  await resize(1024);
  await waitFor(`${shellRail} && !${shellToggle} && !${shellDialog}`);
  assert.ok(await evaluate(`window.__mobileNavDesktopRail === ${shellRail}`),
    'desktop resize retains the same SideNav instance');
  await evaluate('delete window.__mobileNavDesktopRail');
  assert.deepEqual(exceptions, []);
  console.log('MobileNav: catalog drawers, logical placement, width cap, dismissal, touch hold, and responsive AppShell');
});
