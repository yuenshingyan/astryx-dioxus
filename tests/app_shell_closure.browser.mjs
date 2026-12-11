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
  assert.deepEqual(exceptions, []);
  console.log('AppShell closure: breakpoint equality, mobile ownership, landmarks, keyboard delegation and modal focus passed');
});
