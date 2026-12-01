import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8157'});
  await waitFor(`document.querySelectorAll('#citation-examples .astryx-citation').length === 13`);
  const templates = await evaluate(`(() => {
    const examples = document.querySelector('#citation-examples');
    const headings = [...examples.querySelectorAll('h3')];
    const [inline, showcase, sources] = headings.map(heading => heading.nextElementSibling);
    const citations = root => [...root.querySelectorAll('.astryx-citation')];
    const describe = root => citations(root).map(citation => [
      citation.dataset.variant,
      citation.matches('a[href]'),
      citation.dataset.hasIcon === 'true',
    ]);
    return {
      names: headings.map(heading => heading.textContent),
      paragraphVariants: [...inline.querySelectorAll('p')].map(paragraph =>
        citations(paragraph).map(citation => citation.dataset.variant)),
      showcase: describe(showcase),
      labelWrap: getComputedStyle(citations(showcase)[0].parentElement).flexWrap,
      sourceFooter: sources.tagName,
      sourceWrap: getComputedStyle(citations(sources)[0].parentElement).flexWrap,
      sources: describe(sources),
    };
  })()`);
  assert.deepEqual(templates, {
    names: ['Citation — Inline Text', 'Citation — Showcase', 'Citation — Source List'],
    paragraphVariants: [['number', 'number'], ['label']],
    showcase: [
      ['label', true, false], ['label', true, true], ['label', false, false],
      ['number', true, false], ['number', true, false], ['number', false, false],
    ],
    labelWrap: 'wrap',
    sourceFooter: 'FOOTER',
    sourceWrap: 'wrap',
    sources: [
      ['label', true, true], ['label', true, true], ['label', true, true], ['label', true, false],
    ],
  });
  await waitFor(`(() => {
    const images = [...document.querySelectorAll('#citation-examples .astryx-citation img')];
    return images.length === 2 && images.every(img => img.complete && img.naturalWidth > 0 && img.alt === '');
  })()`);
  const props = await evaluate(`(() => {
    const examples = document.querySelector('#citation-examples');
    const linked = examples.querySelector('a.astryx-citation[data-variant="number"]');
    const inert = examples.querySelector('span.astryx-citation[data-variant="number"]');
    const icon = examples.querySelector('.astryx-citation__icon');
    linked.focus();
    return [linked.target, linked.rel, getComputedStyle(linked).verticalAlign,
      linked === document.activeElement, inert.tabIndex, inert.getAttribute('role'),
      icon.getAttribute('aria-hidden'), getComputedStyle(icon.parentElement).verticalAlign];
  })()`);
  assert.deepEqual(props, ['_blank', 'noopener noreferrer', 'super', true, -1, 'group', 'true', 'baseline']);
  await evaluate(`document.querySelector('#citation-examples a[aria-label="Citation 2: MDN Web Docs"]').focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  assert.equal(await evaluate('document.activeElement.closest("#citation-examples footer") !== null'), true);
  assert.equal(await evaluate('document.activeElement.getAttribute("aria-label")'), 'Citation 1: React Documentation');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Citation 1: React Documentation' && ['link', 'doc-noteref'].includes(node.role?.value)));
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Citation 3: W3C Specification' && node.role?.value === 'group'));
  assert.deepEqual(exceptions, []);
  console.log('Citation: three templates, offline images, safe new-tab attributes, tab order, and accessible names passed');
});
