import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8164'});
  await waitFor(`document.querySelectorAll('#command-footer-default kbd').length === 4`);

  assert.deepEqual(await evaluate(`Array.from(
    document.querySelectorAll('#command-palette-footer-examples > h3'),
    heading => heading.textContent.trim()
  )`), ['CommandPaletteFooter — Basic', 'CommandPaletteFooter']);

  const defaultHints = [
    {label: 'Navigate', keys: ['Up arrow', 'Down arrow']},
    {label: 'Select', keys: ['Enter']},
    {label: 'Close', keys: ['Escape']},
  ];
  const fileCommands = ['New File', 'Open Recent', 'Save All'];
  for (const [selector, options, hints] of [
    ['#command-palette-examples > .astryx-dialog .astryx-command-palette-footer',
      ['Home', 'Settings', 'Profile', 'Dashboard', 'Help'], defaultHints],
    ['#command-footer-default', fileCommands, defaultHints],
    ['#command-footer-custom', fileCommands, []],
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
        bandPadding: getComputedStyle(footer.closest('.astryx-layout-footer__inner')).padding,
        keyCount: footer.querySelectorAll('kbd').length,
        hints: Array.from(footer.querySelectorAll(':scope > .astryx-command-palette-footer__hint'), hint => ({
          label: Array.from(hint.childNodes).filter(node => node.nodeType === Node.TEXT_NODE)
            .map(node => node.textContent).join('').trim(),
          keys: Array.from(hint.querySelectorAll('[role=img]:has(kbd)'), key => key.getAttribute('aria-label')),
        })),
      };
    })()`), {
      isInline: true, options, footerCount: 1, followsResults: true, hasDivider: true,
      bandPadding: '0px', keyCount: hints.flatMap(hint => hint.keys).length, hints,
    }, selector);
  }
  assert.deepEqual(await evaluate(`Array.from(document.querySelector('#command-footer-custom').children,
    tip => ({text: tip.textContent.trim(), type: tip.dataset.type, color: tip.dataset.color})
  )`), [{text: 'Tip: Press ⌘K anywhere to open the command palette', type: 'supporting', color: 'secondary'}]);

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
