import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8240'});
  const shell = `document.querySelector('#app-shell-examples .astryx-app-shell')`;
  const skip = `${shell}.querySelector('.astryx-app-shell-skip')`;
  const main = `${shell}.querySelector('[role=main]')`;
  const railLink = `${shell}.querySelector('.astryx-app-shell-side .astryx-side-nav-item-root:last-child a')`;
  const firstAction = `${main}.querySelector('a')`;
  const key = async (key, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode, modifiers,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
      });
    }
  };
  await waitFor(`${shell}?.querySelector('[role=main][tabindex="0"]')`);
  assert.equal(await evaluate(`${shell}.firstElementChild === ${skip}`), true);
  assert.equal(await evaluate(`${skip}.hash`), await evaluate(`'#' + ${main}.id`));
  await evaluate(`${railLink}.focus()`);
  await key('Tab', 9);
  assert.equal(await evaluate(`document.activeElement === ${firstAction}`), true);
  await key('Tab', 9, 8);
  assert.equal(await evaluate(`document.activeElement === ${railLink}`), true);
  await evaluate(`${skip}.focus()`);
  await key('Enter', 13);
  await waitFor(`document.activeElement === ${main}`);
  assert.ok(await evaluate(`${main}.scrollHeight > ${main}.clientHeight`));
  await evaluate(`${main}.scrollTop = 100`);
  assert.ok(await evaluate(`${main}.scrollTop > 0`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'main'));
  const insets = await evaluate(`(() => {
    const example = document.querySelector('#app-shell-inset-example');
    const shell = example.querySelector('.astryx-app-shell');
    const layout = getComputedStyle(shell.querySelector(':scope > .astryx-layout'));
    const nested = shell.querySelector('[role=main] .astryx-section');
    const control = example.querySelector('.astryx-section > .astryx-section-wrapper > .astryx-section');
    const padding = node => getComputedStyle(node).paddingInlineStart;
    const defaultInset = padding(nested);
    example.style.setProperty('--astryx-section-padding', '20px');
    return {
      layoutMargins: [layout.marginInlineStart, layout.marginInlineEnd, layout.marginBlockStart, layout.marginBlockEnd],
      defaultInset,
      themedInset: padding(nested),
      inheritedInset: padding(control),
    };
  })()`);
  assert.deepEqual(insets, {
    layoutMargins: ['0px', '0px', '0px', '0px'],
    defaultInset: '16px',
    themedInset: '20px',
    inheritedInset: '24px',
  });
  const resize = width => send('Emulation.setDeviceMetricsOverride', {
    width, height: 900, deviceScaleFactor: 1, mobile: false,
  });
  const drawer = `${shell}.querySelector('dialog')`;
  const toggle = `${shell}.querySelector('[data-testid="mobile-nav-toggle"]')`;
  await resize(767);
  await waitFor(`${drawer} && ${toggle}`);
  assert.equal(await evaluate(`${shell}.querySelector('.astryx-app-shell-side') === null`), true);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-controls') === ${drawer}.id`), true);
  assert.equal(await evaluate(`${shell}.querySelector('.astryx-app-shell-header [popover="manual"]') === null`), true);
  await evaluate(`${toggle}.click()`);
  await waitFor(`${drawer}.open`);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'true');
  const disclosure = `${drawer}.querySelector('.astryx-top-nav-mega-menu__trigger')`;
  await evaluate(`${disclosure}.focus()`);
  await key('Enter', 13);
  assert.equal(await evaluate(`${disclosure}.getAttribute('aria-expanded')`), 'true');
  await key('Tab', 9);
  assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Workspace guide');
  for (let i = 0; i < 6; i++) {
    await key('Tab', 9);
    // The native modal may allow browser chrome, but not underlying page controls.
    assert.equal(await evaluate(`${drawer}.contains(document.activeElement) || !document.hasFocus()`), true);
  }
  await evaluate(`${disclosure}.focus()`);
  await key('Escape', 27);
  await waitFor(`!${drawer}.open && document.activeElement === ${toggle}`);
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'false');

  const hookShell = `document.querySelector('.app-shell-custom-trigger-example')`;
  const hookTrigger = `${hookShell}.querySelector('button[aria-controls]')`;
  const hookDrawer = `${hookShell}.querySelector('dialog')`;
  await waitFor(`${hookTrigger}`);
  assert.equal(await evaluate(`${hookShell}.querySelector('[data-testid="mobile-nav-toggle"]') === null`), true);
  assert.equal(await evaluate(`${hookTrigger}.textContent.trim()`), 'Open navigation');
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-controls') === ${hookDrawer}.id`), true);
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-expanded')`), 'false');
  await evaluate(`${hookTrigger}.click()`);
  await waitFor(`${hookDrawer}.open`);
  assert.equal(await evaluate(`${hookTrigger}.textContent.trim()`), 'Close navigation');
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-expanded')`), 'true');
  assert.equal(await evaluate(`${hookShell}.querySelector('[role="main"] p').textContent`), 'Mobile nav is open.');
  assert.equal(await evaluate(`${hookShell}.querySelectorAll('.astryx-app-shell').length`), 0, 'context consumer does not create a nested shell');
  await evaluate(`${hookDrawer}.querySelector('button').click()`);
  await waitFor(`!${hookDrawer}.open && document.activeElement === ${hookTrigger}`);
  assert.equal(await evaluate(`${hookTrigger}.textContent.trim()`), 'Open navigation');
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${hookShell}.querySelector('[role="main"] p').textContent`), 'Mobile nav is closed.');

  await resize(768);
  await waitFor(`${shell}.querySelector('.astryx-app-shell-side') && !${drawer}`);
  assert.equal(await evaluate(`${toggle} === null`), true);
  // Button uses aria-disabled so unavailable controls remain focusable.
  const unavailableHookTrigger = `${hookShell}.querySelector('button[aria-disabled="true"]')`;
  await waitFor(`${unavailableHookTrigger} && !${hookDrawer}`);
  assert.equal(await evaluate(`${unavailableHookTrigger}.hasAttribute('aria-controls')`), false);
  assert.equal(await evaluate(`${unavailableHookTrigger}.hasAttribute('aria-expanded')`), false);
  await evaluate(`${unavailableHookTrigger}.click()`);
  assert.equal(await evaluate(`${hookDrawer} === null`), true);
  assert.equal(await evaluate(`${unavailableHookTrigger}.getAttribute('aria-disabled')`), 'true');

  const bannerShell = `Array.from(document.querySelectorAll('#app-shell-examples .astryx-app-shell')).find(shell => shell.previousElementSibling?.textContent === 'AppShell — With Banner')`;
  const dismiss = `(${bannerShell}).querySelector('button[aria-label="Dismiss System maintenance scheduled"]')`;
  await waitFor(`${dismiss}`);
  await evaluate(`${dismiss}.click()`);
  await waitFor(`!${dismiss}`);
  assert.equal(await evaluate(`(${bannerShell}).querySelectorAll('[role="banner"]').length`), 1);
  assert.deepEqual(exceptions, []);
  console.log('AppShell: skip focus, overflow delegation, Section insets, mobile drawer and md boundary passed');
});
