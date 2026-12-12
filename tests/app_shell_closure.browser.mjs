import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral contract only: this suite makes no pinned-paint comparison claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8240'});
  await waitFor(`document.querySelector('#app-shell-closure-examples')`);
  const resize = width => send('Emulation.setDeviceMetricsOverride', {
    width, height: 900, deviceScaleFactor: 1, mobile: false,
  });
  const key = async (key, code, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode: code, modifiers,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
      });
    }
  };
  const fixture = name => `document.querySelector('[data-closure-breakpoint="${name}"] .astryx-app-shell')`;
  // Both directions test actual matchMedia changes, not just initial DOM attributes.
  for (const [name, cutoff] of [['sm', 640], ['md', 768], ['lg', 1024], ['xl', 1280], ['2xl', 1536]]) {
    const root = fixture(name);
    for (const width of [cutoff, cutoff - 1, cutoff, cutoff - 1, cutoff + 1]) {
      await resize(width);
      const mobile = width < cutoff;
      await waitFor(`!!${root}.querySelector('dialog') === ${mobile} && !!${root}.querySelector('.astryx-app-shell-side') === ${!mobile}`);
      assert.equal(await evaluate(`!!${root}.querySelector('[data-testid="mobile-nav-toggle"]')`), mobile, `${name} at ${width}`);
    }
  }
  for (const width of [375, 1600]) {
    await resize(width);
    const none = fixture('none');
    await waitFor(`${none}.querySelector('.astryx-app-shell-side')`);
    assert.equal(await evaluate(`${none}.hasAttribute('data-mobile-width')`), false);
    assert.equal(await evaluate(`${none}.querySelector('dialog, [data-testid="mobile-nav-toggle"]')`), null);
    const disabled = `document.querySelector('.app-shell-closure-disabled')`;
    await waitFor(`!!${disabled}.querySelector('.astryx-app-shell-side') === ${width >= 768}`);
    assert.equal(await evaluate(`${disabled}.querySelector('dialog, [data-testid="mobile-nav-toggle"]')`), null);
    const custom = `document.querySelector('.app-shell-closure-custom')`;
    assert.equal(await evaluate(`${custom}.querySelectorAll('[data-caller-drawer]').length`), 1);
    assert.equal(await evaluate(`${custom}.querySelector('dialog, [data-testid="mobile-nav-toggle"]')`), null);
  }

  await resize(375);
  const controlled = `document.querySelector('.app-shell-closure-controlled')`;
  const drawer = `${controlled}.querySelector('dialog')`;
  const toggle = `${controlled}.querySelector('[data-testid="mobile-nav-toggle"]')`;
  await waitFor(`${toggle} && ${drawer}`);
  await evaluate(`${toggle}.click()`);
  await waitFor(`${controlled}.querySelector('output').textContent === 'open'`);
  // A request must not mutate a caller-controlled false state.
  assert.equal(await evaluate(`${drawer}.open`), false);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${controlled}.querySelector('[data-allow-change]').click()`);
  await evaluate(`${toggle}.click()`);
  await waitFor(`${drawer}.open`);
  assert.equal(await evaluate(`${drawer}.textContent.includes('Replaced destinations')`), false);
  const first = `${drawer}.querySelector('button')`;
  const last = `${drawer}.querySelector('nav button')`;
  const checkModalBoundary = async (start, modifiers, direction) => {
    await evaluate(`${start}.focus()`);
    await key('Tab', 9, modifiers);
    // Chromium can expose body as the active-element sentinel while traversing
    // browser chrome, even with hasFocus() true under CDP. No page control is
    // allowed, and the next Tab in the same direction must re-enter the modal.
    const isInside = await evaluate(`${drawer}.contains(document.activeElement)`);
    if (!isInside) {
      assert.equal(await evaluate(`document.activeElement === document.body`), true, `${direction}: no underlying page control`);
      await key('Tab', 9, modifiers);
    }
    assert.equal(await evaluate(`${drawer}.contains(document.activeElement)`), true, `${direction}: focus returns inside modal`);
  };
  await checkModalBoundary(first, 8, 'reverse Tab');
  await checkModalBoundary(last, 0, 'forward Tab');
  await evaluate(`${controlled}.querySelector('[data-allow-change]').focus()`);
  assert.equal(await evaluate(`${controlled}.querySelector('[data-allow-change]') === document.activeElement`), false);
  await evaluate(`${first}.focus()`);
  await key('Escape', 27);
  await waitFor(`!${drawer}.open && document.activeElement === ${toggle}`);
  assert.equal(await evaluate(`${controlled}.querySelector('output').textContent`), 'close');
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'false');

  await resize(1600);
  const shell = `document.querySelector('#app-shell-examples > .astryx-app-shell')`;
  const main = `${shell}.querySelector('[role="main"]')`;
  const skip = `${shell}.querySelector('.astryx-app-shell-skip')`;
  assert.equal(await evaluate(`${shell}.querySelectorAll('[role="main"], main').length`), 1);
  assert.equal(await evaluate(`${shell}.querySelectorAll('[role="banner"], header').length`), 1);
  assert.equal(await evaluate(`${shell}.querySelectorAll('h1').length`), 1);
  assert.equal(await evaluate(`${shell}.querySelector('h1').textContent`), 'Workspace overview');
  assert.equal(await evaluate(`${shell}.querySelector('a[href], button, input, [tabindex="0"]') === ${skip}`), true);
  await evaluate(`${skip}.focus()`);
  await key('Enter', 13);
  await waitFor(`document.activeElement === ${main}`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Workspace global navigation', 'Workspace page navigation']) {
    assert.equal(nodes.filter(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === name).length, 1, name);
  }

  for (const kind of ['button', 'form', 'nested']) {
    const root = `document.querySelector('[data-closure-focus="${kind}"] .astryx-app-shell')`;
    const region = `${root}.querySelector('[role="main"]')`;
    const before = `${root}.querySelector('.astryx-app-shell-side a')`;
    await waitFor(`${region}.tabIndex === 0`);
    await evaluate(`${before}.focus()`);
    await key('Tab', 9);
    assert.equal(await evaluate(`document.activeElement === ${kind === 'button' ? `${region}.querySelector('button')` : region}`), true, kind);
    if (kind === 'button') {
      await key('Tab', 9, 8);
      assert.equal(await evaluate(`document.activeElement === ${before}`), true);
    } else {
      await key('Tab', 9);
      assert.equal(await evaluate(`document.activeElement === ${region}.querySelector('${kind === 'form' ? 'input' : 'button'}')`), true);
    }
  }
  const buttonMain = `document.querySelector('[data-closure-focus="button"] [role="main"]')`;
  await evaluate(`${buttonMain}.querySelector('[data-overflow-filler]').style.blockSize = '0px'`);
  await waitFor(`${buttonMain}.tabIndex === -1`);
  await evaluate(`${buttonMain}.querySelector('[data-overflow-filler]').style.blockSize = '400px'`);
  await waitFor(`${buttonMain}.tabIndex === 0`);
  // AppShell:10/:12: exercise the actual catalog examples, not a second copy.
  const catalog = title => `Array.from(document.querySelectorAll('#app-shell-examples > .astryx-app-shell')).find(node => node.previousElementSibling?.textContent === ${JSON.stringify(title)})`;
  const contentOnly = `(${catalog('AppShell — Content Only')})`;
  const basic = `(${catalog('App Shell')})`;
  for (const width of [402, 874]) {
    await resize(width);
    await waitFor(`${contentOnly} && ${basic}`);
    assert.equal(await evaluate(`${contentOnly}.querySelectorAll('nav, [role="navigation"], [role="banner"], dialog, .astryx-app-shell-side, [data-testid="mobile-nav-toggle"]').length`), 0);
    assert.equal(await evaluate(`${contentOnly}.querySelectorAll('[role="main"]').length`), 1);
    for (const root of [contentOnly, basic]) {
      assert.equal(await evaluate(`getComputedStyle(${root}.querySelector('[role="main"]')).paddingInlineStart`), '24px');
      assert.equal(await evaluate(`${root}.querySelector('[role="main"] h1').textContent`), 'Page Content');
    }
    await waitFor(`!!${basic}.querySelector('.astryx-app-shell-side') === ${width >= 768}`);
    if (width >= 768) {
      assert.deepEqual(await evaluate(`Array.from(${basic}.querySelectorAll('.astryx-app-shell-side a .astryx-side-nav-item__label'), node => node.textContent)`), ['Home', 'Reports', 'Documents', 'Team']);
      assert.equal(await evaluate(`${basic}.querySelector('.astryx-app-shell-side [aria-current="page"]').textContent.trim()`), 'Home');
    }
  }

  // AppShell:13–16: verify the actual four catalog arrangements. These DOM,
  // keyboard and geometry assertions are not reference-image comparisons.
  const destinations = ['Dashboard', 'Analytics', 'Projects', 'Team', 'Settings'];
  const arrangements = [
    ['AppShell — Side Nav Only', false, true],
    ['AppShell — Top Nav Only', true, false],
    ['AppShell — Top Nav with Side Nav', true, true],
    ['AppShell — With Banner', true, true],
  ];
  for (const width of [874, 402]) {
    await resize(width);
    for (const [title, hasTop, hasSide] of arrangements) {
      const root = `(${catalog(title)})`;
      const header = `${root}.querySelector('[role="banner"]')`;
      const rail = `${root}.querySelector('.astryx-app-shell-side')`;
      const dialog = `${root}.querySelector('dialog')`;
      const trigger = `${root}.querySelector('[data-testid="mobile-nav-toggle"]')`;
      await waitFor(`!!${rail} === ${hasSide && width >= 768} && !!${dialog} === ${width < 768}`);
      assert.equal(await evaluate(`${root}.querySelectorAll('[role="main"]').length`), 1, title);
      assert.equal(await evaluate(`${root}.querySelector('[role="main"] h1').textContent`), 'Page Content', title);
      assert.equal(await evaluate(`getComputedStyle(${root}.querySelector('[role="main"]')).paddingInlineStart`), '24px', title);
      const identity = hasTop
        ? `${header}.querySelector('.astryx-top-nav-heading__title')`
        : width < 768
          ? `${header}.querySelector('.astryx-side-nav-heading__title')`
          : `${rail}.querySelector('.astryx-side-nav-heading__title')`;
      assert.equal(await evaluate(`${identity}.textContent`), 'App Shell', title);
      assert.equal(await evaluate(`${identity}.checkVisibility({checkVisibilityCSS: true})`), true, `${title}: visible identity`);
      assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-top-nav').length > 0`), hasTop, title);
      if (width >= 768) {
        assert.equal(await evaluate(`${header} !== null`), hasTop, `${title}: desktop header ownership`);
        assert.deepEqual(await evaluate(`Array.from(${root}.querySelectorAll('.astryx-top-nav-item'), node => node.textContent.trim())`), hasTop ? ['Home', 'Products', 'Docs'] : [], title);
        if (hasTop) {
          assert.equal(await evaluate(`${header}.querySelector('.astryx-top-nav-item[aria-current="page"]').textContent.trim()`), 'Home', title);
        }
      }
      if (width >= 768 && hasSide) {
        assert.deepEqual(await evaluate(`Array.from(${rail}.querySelectorAll('.astryx-side-nav-item__label'), node => node.textContent)`), destinations, title);
        assert.equal(await evaluate(`${rail}.querySelector('[aria-current="page"] .astryx-side-nav-item__label').textContent`), 'Dashboard', title);
        assert.equal(await evaluate(`${rail}.querySelector('.astryx-side-nav-heading__title') !== null`), !hasTop, `${title}: identity ownership`);
      }
      if (!hasSide) {
        assert.equal(await evaluate(`${root}.querySelector('.astryx-side-nav')`), null, `${title}: no SideNav anywhere`);
      }
      if (width < 768) {
        await evaluate(`${trigger}.focus()`);
        await key('Enter', 13);
        await waitFor(`${dialog}.open`);
        assert.deepEqual(await evaluate(`Array.from(${dialog}.querySelectorAll('.astryx-side-nav-item__label'), node => node.textContent)`), hasSide ? destinations : [], title);
        assert.deepEqual(await evaluate(`Array.from(${dialog}.querySelectorAll('.astryx-top-nav-item'), node => node.textContent.trim())`), hasTop ? ['Home', 'Products', 'Docs'] : [], title);
        await key('Escape', 27);
        await waitFor(`!${dialog}.open && document.activeElement === ${trigger}`);
      }
    }
  }
  const catalogBanner = `(${catalog('AppShell — With Banner')})`;
  const info = `${catalogBanner}.querySelector('.astryx-banner[data-status="info"]')`;
  const closeInfo = `${catalogBanner}.querySelector('button[aria-label="Dismiss System maintenance scheduled"]')`;
  assert.equal(await evaluate(`${info}.getAttribute('data-container')`), 'section');
  assert.equal(await evaluate(`${info}.querySelector('.astryx-banner-title').textContent.trim()`), 'System maintenance scheduled');
  assert.equal(await evaluate(`${info}.querySelector('.astryx-banner-description').textContent.trim()`), 'The system will undergo maintenance tonight at 10pm UTC.');
  assert.equal(await evaluate(`${catalogBanner}.querySelector('[role="banner"]').contains(${info})`), true);
  const headerHeight = await evaluate(`${catalogBanner}.querySelector('[role="banner"]').getBoundingClientRect().height`);
  await evaluate(`${closeInfo}.focus()`);
  await key('Enter', 13);
  await waitFor(`!${info}`);
  assert.ok(await evaluate(`${catalogBanner}.querySelector('[role="banner"]').getBoundingClientRect().height < ${headerHeight}`), 'dismissal reduces header height');
  await resize(874);
  await waitFor(`${catalogBanner}.querySelector('.astryx-app-shell-side')`);
  assert.equal(await evaluate(`${catalogBanner}.querySelectorAll('.astryx-top-nav, .astryx-side-nav').length`), 2, 'both navs survive dismissal');
  assert.equal(await evaluate(`${catalogBanner}.querySelector('[role="main"] h1').textContent`), 'Page Content');

  // AppShell:09: the consumer owns the document meta, so apply it only in
  // this test and restore it afterwards. This is protocol geometry evidence,
  // not a physical-device check or a pinned screenshot comparison.
  const previousViewport = await evaluate(`(() => {
    const old = document.querySelector('meta[name="viewport"]');
    const previous = old ? old.getAttribute('content') : null;
    const meta = old ?? document.head.appendChild(document.createElement('meta'));
    meta.name = 'viewport';
    meta.content = 'width=device-width, initial-scale=1, viewport-fit=cover';
    return {existed: !!old, content: previous};
  })()`);
  const emulateInsets = (top, left, right, bottom) => send('Emulation.setSafeAreaInsetsOverride', {
    insets: {top, topMax: top, left, leftMax: left, right, rightMax: right, bottom, bottomMax: bottom},
  });
  try {
    assert.ok(await evaluate(`document.querySelector('meta[name="viewport"]').content.includes('viewport-fit=cover')`));
    for (const [width, height, top, left, right, bottom] of [
      [402, 714, 62, 0, 0, 34],
      [874, 402, 0, 62, 62, 21],
      [874, 402, 0, 62, 0, 21],
    ]) {
      await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: true});
      await waitFor(`!!${shell}.querySelector('.astryx-app-shell-side') === ${width >= 768}`);
      for (const direction of ['ltr', 'rtl']) {
        await evaluate(`${shell}.dir = '${direction}'`);
        await emulateInsets(top, left, right, bottom);
        const geometry = await evaluate(`(() => {
          const root = ${shell};
          const header = root.querySelector('[role="banner"]');
          const bar = header.querySelector('.astryx-app-shell-top-bar');
          const main = root.querySelector('[role="main"]');
          const rail = root.querySelector('.astryx-app-shell-side');
          const h = getComputedStyle(header), m = getComputedStyle(main);
          const probe = document.createElement('div');
          probe.style.cssText = 'position:absolute;width:var(--container-padding-block-end);height:0';
          main.append(probe);
          const published = probe.getBoundingClientRect().width;
          probe.remove();
          const rect = header.getBoundingClientRect(), item = bar.getBoundingClientRect();
          return {
            header: [h.paddingTop, h.paddingLeft, h.paddingRight],
            topGap: rect.top - root.getBoundingClientRect().top,
            itemGaps: [item.top - rect.top, item.left - rect.left, rect.right - item.right],
            main: [m.paddingTop, m.paddingLeft, m.paddingRight, m.paddingBottom],
            published, boxSizing: m.boxSizing,
            rail: rail ? [getComputedStyle(rail).paddingLeft, getComputedStyle(rail).paddingRight] : null,
          };
        })()`);
        assert.deepEqual(geometry.header, [`${top}px`, `${left}px`, `${right}px`], direction);
        assert.ok(Math.abs(geometry.topGap) < 0.5, 'header background starts at shell edge');
        for (const [index, inset] of [top, left, right].entries()) {
          assert.ok(geometry.itemGaps[index] >= inset - 0.5, `header item clears inset ${index}`);
        }
        assert.deepEqual(geometry.main, ['16px', '16px', '16px', `${16 + bottom}px`]);
        assert.equal(geometry.published, 16, 'safe-area end is not published as bleedable padding');
        assert.equal(geometry.boxSizing, 'border-box');
        if (width >= 768) {
          assert.deepEqual(geometry.rail, ['0px', '0px'], 'inline rail side insets remain consumer-owned');
        }
      }
    }
    await emulateInsets(0, 0, 0, 0);
    assert.equal(await evaluate(`getComputedStyle(${main}).paddingBottom`), '16px', 'zero-inset control');
  } finally {
    await emulateInsets(0, 0, 0, 0);
    await evaluate(`${shell}.removeAttribute('dir')`);
    await evaluate(`(() => {
      const previous = ${JSON.stringify(previousViewport)};
      const meta = document.querySelector('meta[name="viewport"]');
      if (!previous.existed) meta.remove();
      else if (previous.content === null) meta.removeAttribute('content');
      else meta.setAttribute('content', previous.content);
    })()`);
  }
  assert.deepEqual(exceptions, []);
  console.log('AppShell closure: mobile ownership, keyboard focus, catalog navigation/banner contracts and emulated safe-area geometry passed');
});
