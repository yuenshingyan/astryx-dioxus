import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8164'});
  await waitFor(`document.querySelectorAll('#command-footer-default kbd').length === 4`);

  const keyNames = ['Up arrow', 'Down arrow', 'Enter', 'Escape'];
  for (const [selector, options, names] of [
    ['#command-palette-examples > .astryx-dialog .astryx-command-palette-footer',
      ['Home', 'Settings', 'Profile', 'Dashboard', 'Help'], keyNames],
    ['#command-footer-default', ['New File', 'Open Recent', 'Save All'], keyNames],
    ['#command-footer-custom', ['New File', 'Open Recent', 'Save All'], []],
  ]) {
    const footer = `document.querySelector(${JSON.stringify(selector)})`;
    await waitFor(footer);
    assert.deepEqual(await evaluate(`(() => {
      const footer = ${footer};
      const palette = footer.closest('.astryx-dialog');
      const list = palette.querySelector('[role=listbox]');
      return {
        isInline: palette.tagName !== 'DIALOG',
        options: [...list.querySelectorAll('[role=option]')].map(option => option.textContent.trim()),
        footerCount: palette.querySelectorAll('.astryx-command-palette-footer').length,
        followsResults: Boolean(list.compareDocumentPosition(footer) & Node.DOCUMENT_POSITION_FOLLOWING),
        hasDivider: footer.closest('.astryx-layout-footer')?.dataset.divider === 'true',
        keyCount: footer.querySelectorAll('kbd').length,
        keyNames: [...footer.querySelectorAll('[role=img]')].map(key => key.getAttribute('aria-label')),
      };
    })()`), {
      isInline: true, options, footerCount: 1, followsResults: true, hasDivider: true,
      keyCount: names.length, keyNames: names,
    }, selector);
  }
  assert.equal(await evaluate(`document.querySelector('#command-footer-custom').textContent.trim()`),
    'Tip: Press ⌘K anywhere to open the command palette');

  for (const dir of ['ltr', 'rtl']) {
    assert.deepEqual(await evaluate(`(() => {
      const footer = document.querySelector('#command-footer-default');
      footer.dir = '${dir}';
      footer.style.width = '160px';
      const hints = [...footer.children];
      const boxes = hints.map(hint => hint.getBoundingClientRect());
      return [getComputedStyle(footer).flexWrap, new Set(boxes.map(box => box.top)).size > 1,
        footer.scrollWidth === footer.clientWidth, hints.map(hint => hint.querySelectorAll('kbd').length),
        footer.getAttribute('role'), footer.tabIndex];
    })()`), ['wrap', true, true, [2, 1, 1], null, -1]);
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteFooter: implicit default, Basic, custom tip, and narrow LTR/RTL wrapping passed');
});
