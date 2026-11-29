import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const url = new URL(process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8218');
  const root = `document.getElementById('payment-banner')`;
  const dismiss = `${root}.querySelector('button[aria-label="Dismiss Payment failed."]')`;
  const origin = `document.getElementById('banner-test-origin')`;
  const enter = async target => {
    await evaluate(`${target}.focus()`);
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Enter', code:'Enter', windowsVirtualKeyCode:13, text:'\r'});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
  };
  const open = async scenario => {
    url.searchParams.set('banner-test', scenario);
    await send('Page.navigate', {url: url.href});
    await waitFor(`location.href === ${JSON.stringify(url.href)} && ${root}?.querySelector('[role=alert]')`);
    await send('Page.bringToFront');
    await waitFor('document.hasFocus()');
    await evaluate(`(() => {
      const button = document.createElement('button');
      button.id = 'banner-test-origin';
      button.textContent = 'Previous control';
      ${root}.before(button);
      button.addEventListener('focus', () => {
        button.dataset.bannerStillMounted = String(!!${root});
      });
      button.focus();
      delete button.dataset.bannerStillMounted;
    })()`);
    assert.equal(await evaluate(`document.activeElement === ${origin}`), true);
  };

  await open('keyboard');
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#banner-status-showcase [data-status]'), node => node.dataset.status)`), ['info', 'success', 'warning', 'error']);
  const paymentToggle = `${root}.querySelector('[aria-expanded]')`;
  assert.equal(await evaluate(`${paymentToggle}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${paymentToggle}.hasAttribute('aria-controls')`), false);
  assert.equal(await evaluate(`${root}.querySelector('.astryx-banner-content') === null`), true);
  await enter(paymentToggle);
  await waitFor(`${paymentToggle}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${root}.querySelector('[role=alert]').textContent`), 'Payment failed. Check your payment details.');
  assert.equal(await evaluate(`${root}.querySelector('.astryx-banner-content').textContent`), 'Retrying will not charge you twice.');
  assert.equal(await evaluate(`${root}.querySelector('[role=alert] button, [role=alert] [role=tooltip]') === null`), true);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'alert'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Dismiss Payment failed.'));
  await evaluate(`${root}.querySelector('button').click()`);
  await waitFor(`document.getElementById('banner-demo-result').textContent === 'Retry requested'`);
  await evaluate(`${root}.querySelector('button').focus()`);
  // Moving within the Banner must not replace the external origin.
  await enter(dismiss);
  await waitFor(`${root} === null`);
  assert.equal(await evaluate(`document.activeElement === ${origin}`), true);
  assert.equal(await evaluate(`${origin}.dataset.bannerStillMounted`), 'true');

  await open('pointer');
  // Model a pointer press that clears focus before the dismiss button receives it.
  // The later focusin has no valid relatedTarget; pointerdown must supply the origin.
  await evaluate(`
    ${dismiss}.dispatchEvent(new PointerEvent('pointerdown', {bubbles: true, pointerType: 'mouse'}));
    ${origin}.blur();
    ${dismiss}.focus();
    for (const relatedTarget of [document.body, document.createElementNS('http://www.w3.org/2000/svg', 'svg')]) {
      ${dismiss}.dispatchEvent(new FocusEvent('focusin', {bubbles: true, relatedTarget}));
    }
    ${dismiss}.click();
  `);
  await waitFor(`${root} === null`);
  assert.equal(await evaluate(`document.activeElement === ${origin}`), true);

  await open('detached');
  await evaluate(`(() => {
    const previous = ${origin};
    ${dismiss}.focus();
    previous.remove();
    window.detachedOriginWasFocused = false;
    previous.focus = () => { window.detachedOriginWasFocused = true; };
    ${dismiss}.click();
  })()`);
  await waitFor(`${root} === null`);
  assert.equal(await evaluate('window.detachedOriginWasFocused'), false);
  await open('contract');
  const paints = await evaluate(`Array.from(document.querySelectorAll('#banner-status-showcase [data-status]'), header => ({
    icon: header.querySelector('.astryx-banner-icon svg path')?.getAttribute('d'),
    fill: getComputedStyle(header).backgroundColor,
    live: !!header.closest('[aria-live], [role=alert], [role=status]') || !!header.querySelector('[aria-live], [role=alert], [role=status]'),
    dismissable: !!header.querySelector('.astryx-banner-dismiss'),
  }))`);
  assert.ok(paints.every(paint => paint.icon && !paint.live && !paint.dismissable));
  assert.equal(new Set(paints.map(paint => paint.icon)).size, 4);
  assert.equal(new Set(paints.map(paint => paint.fill)).size, 4);
  assert.equal(await evaluate(`(() => {
    const showcase = document.getElementById('banner-status-showcase');
    const info = showcase.querySelector('[data-status=info]');
    showcase.dataset.astryxTheme = 'neutral';
    showcase.style.colorScheme = 'light';
    const result = getComputedStyle(info).backgroundColor;
    delete showcase.dataset.astryxTheme;
    showcase.style.removeProperty('color-scheme');
    return result;
  })()`), 'rgb(185, 215, 255)');

  const surfaces = await evaluate(`(() => {
    const section = document.querySelector('#banner-full-width .astryx-banner-root');
    const card = document.getElementById('banner-floating');
    const radius = element => parseFloat(getComputedStyle(element).borderTopLeftRadius);
    const shadow = element => getComputedStyle(element).boxShadow;
    const shadows = ['none', 'low', 'med', 'high'].map(tier => {
      card.dataset.elevation = tier;
      return shadow(card);
    });
    card.dataset.elevation = 'med';
    return {sectionRadius: radius(section.firstElementChild), sectionFills: Math.abs(section.offsetWidth - section.parentElement.clientWidth) <= 1, cardRadius: radius(card.firstElementChild), frameRadius: radius(card), shadows};
  })()`);
  assert.equal(surfaces.sectionRadius, 0);
  assert.ok(surfaces.sectionFills && surfaces.cardRadius > 0);
  assert.equal(surfaces.frameRadius, surfaces.cardRadius);
  assert.equal(surfaces.shadows[0], 'none');
  assert.equal(new Set(surfaces.shadows).size, 4);

  const openBanner = `document.getElementById('banner-starts-open')`;
  const openToggle = `${openBanner}.querySelector('[aria-expanded]')`;
  const configDetails = `${openBanner}.querySelector('.astryx-banner-content')`;
  assert.equal(await evaluate(`${openToggle}.getAttribute('aria-label')`), 'Collapse');
  assert.equal(await evaluate(`document.getElementById(${openToggle}.getAttribute('aria-controls')) === ${configDetails}`), true);
  assert.equal(await evaluate(`(() => {
    const banner = ${openBanner};
    const header = banner.firstElementChild;
    const message = banner.querySelector('.astryx-banner-message');
    const actions = banner.querySelector('.astryx-banner-actions');
    const detail = ${configDetails};
    const bounds = element => element.getBoundingClientRect();
    const isJoined = getComputedStyle(header).borderBottomLeftRadius === '0px'
      && parseFloat(getComputedStyle(detail).borderBottomLeftRadius) > 0
      && bounds(header).bottom === bounds(detail).top;
    banner.style.width = '640px';
    const isInline = bounds(actions).top < bounds(message).bottom;
    banner.style.width = '225px';
    const isWrapped = bounds(actions).top >= bounds(message).bottom && bounds(header).bottom <= bounds(detail).top;
    banner.style.removeProperty('width');
    return isJoined && isInline && isWrapped;
  })()`), true);
  await enter(openToggle);
  await waitFor(`${openToggle}.getAttribute('aria-expanded') === 'false' && !${configDetails}`);
  assert.equal(await evaluate(`${openToggle}.hasAttribute('aria-controls')`), false);
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${openBanner}.firstElementChild).borderBottomLeftRadius) > 0`));
  await enter(openToggle);
  await waitFor(`${configDetails}?.textContent.includes('Rate limits modified')`);
  const alwaysVisible = `document.getElementById('banner-always-visible')`;
  assert.equal(await evaluate(`${alwaysVisible}.querySelector('[aria-expanded], [aria-controls]') === null && ${alwaysVisible}.textContent.includes('Authentication method updated')`), true);

  const controlled = `document.getElementById('banner-controlled')`;
  const controlledToggle = `${controlled}.querySelector('[aria-expanded]')`;
  const requestCount = `document.getElementById('banner-request-count').textContent`;
  assert.equal(await evaluate(`${controlled}.querySelector('.astryx-banner-title strong').textContent`), 'Review sync settings');
  assert.equal(await evaluate(`${controlled}.querySelector('.astryx-banner-icon svg path').getAttribute('d')`), 'M5 13l4 4L19 7');
  await enter(controlledToggle);
  await waitFor(`${requestCount} === 'Disclosure requests: 1'`);
  assert.equal(await evaluate(`${controlledToggle}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`document.getElementById('banner-apply-toggle').click()`);
  await enter(controlledToggle);
  await waitFor(`${requestCount} === 'Disclosure requests: 2' && ${controlledToggle}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`document.getElementById(${controlledToggle}.getAttribute('aria-controls')).textContent`), 'Sync runs automatically every hour.');
  await enter(controlledToggle);
  await waitFor(`${requestCount} === 'Disclosure requests: 3' && ${controlledToggle}.getAttribute('aria-expanded') === 'false'`);

  const richDismiss = `${controlled}.querySelector('button[aria-label="Hide sync notice"]')`;
  await evaluate(`${richDismiss}.focus()`);
  const richTooltip = `document.getElementById(${richDismiss}.dataset.astryxButtonId + '-tooltip')`;
  await waitFor(`${richTooltip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${richTooltip}.textContent`), 'Hide sync notice');
  await enter(richDismiss);
  await waitFor(`${controlled} === null`);
  assert.equal(await evaluate(`document.getElementById('banner-dismiss-count').textContent`), 'Dismissals: 1');

  const save = `document.getElementById('banner-save-settings')`;
  const live = `document.querySelector('body > [data-astryx-live-region="polite"]')`;
  await waitFor(`${live} && ${live}.textContent === ''`);
  await evaluate(`(() => {
    window.bannerOutcomeWrites = [];
    window.bannerPoliteRegion = ${live};
    window.bannerOutcomeObserver = new MutationObserver(records => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (['Settings saved', 'Settings could not be saved'].includes(node.textContent)) window.bannerOutcomeWrites.push(node.textContent);
        }
      }
    });
    window.bannerOutcomeObserver.observe(window.bannerPoliteRegion, {childList:true});
  })()`);
  for (const [status, title, announcement] of [
    ['success', 'Settings saved', 'Settings saved'],
    ['error', 'Save failed', 'Settings could not be saved'],
  ]) {
    const button = `${save}.querySelector('button')`;
    await waitFor(`!${button}.hasAttribute('aria-busy')`);
    if (status === 'error') await evaluate(`${save}.querySelector('input').click()`);
    await evaluate(`${button}.click()`);
    const outcome = `${save}.querySelector('[data-status="${status}"]')`;
    await waitFor(`${outcome}?.querySelector('.astryx-banner-title').textContent === ${JSON.stringify(title)} && ${live}?.textContent === ${JSON.stringify(announcement)}`);
    assert.equal(await evaluate(`!${outcome}.closest('[aria-live], [role=alert], [role=status]') && !${outcome}.querySelector('[aria-live], [role=alert], [role=status]')`), true);
  }
  assert.equal(await evaluate(`${live} === window.bannerPoliteRegion`), true);
  assert.deepEqual(await evaluate('window.bannerOutcomeWrites'), ['Settings saved', 'Settings could not be saved']);
  await evaluate('window.bannerOutcomeObserver.disconnect()');
  assert.deepEqual(exceptions, []);
  console.log('Banner: surfaces, slots, disclosure, dismissal, urgent scope and caller announcements passed');
});
