import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8135'});
  await send('Page.bringToFront');
  const root = "document.getElementById('metadata-list-collapsible')";
  const button = `${root}.querySelector('button')`;
  await waitFor(`${root}?.querySelector('button')`);
  assert.deepEqual(await evaluate(`(() => {
    const dl = ${root}.querySelector('dl');
    window.firstTerm = dl.querySelector('dt');
    const toggle = ${button};
    toggle.focus();
    return [dl.querySelectorAll('dt').length, toggle.getAttribute('aria-controls') === dl.id,
      toggle.getAttribute('aria-expanded'), toggle.textContent, document.activeElement === toggle];
  })()`), [3, true, 'false', 'Show more', true]);
  const pressEnter = async () => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  };
  await pressEnter();
  await waitFor(`${button}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(`[${root}.querySelectorAll('dt').length, ${button}.textContent, ${root}.querySelector('dt') === firstTerm, document.activeElement === ${button}]`), [6, 'Show less', true, true]);
  await pressEnter();
  await waitFor(`${button}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`${root}.querySelectorAll('dt').length`), 3);
  assert.deepEqual(await evaluate(`['horizontal','multi'].map(id => {
    const list = document.querySelector('#metadata-list-' + id + ' dl');
    return [getComputedStyle(list).display, [...list.children].every(item => item.matches('div') && item.firstElementChild.matches('dt') && item.lastElementChild.matches('dd')), list.children.length];
  })`), [['flex', true, 4], ['grid', true, 6]]);
  const simpleRows = [['Name', 'MetadataList'], ['Status', 'Active'], ['Owner', 'Joey']];
  assert.deepEqual(await evaluate(`(() => {
    return ['showcase', 'basic', 'horizontal', 'multi', 'collapsible'].map(id => {
      const example = document.getElementById('metadata-list-' + id);
      const rows = [...example.querySelectorAll('dt')].map(term =>
        [term.textContent, term.nextElementSibling.textContent]);
      return [example.previousElementSibling.textContent, rows];
    });
  })()`), [
    ['MetadataList', simpleRows],
    ['MetadataList — Basic', simpleRows],
    ['MetadataList — Horizontal', [['Status', 'Active'], ['Type', 'Premium'], ['Owner', 'Joey'], ['Created', 'Jan 15, 2026']]],
    ['MetadataList — Multi-Column', [...simpleRows, ['Created', 'Jan 15, 2026'], ['Tags', 'componentxds'], ['Priority', 'Tier 1']]],
    ['MetadataList — Collapsible', simpleRows],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const tags = [...document.querySelectorAll('#metadata-list-multi dt')].find(term => term.textContent === 'Tags');
    return [...tags.nextElementSibling.querySelectorAll('.astryx-token')].map(token => token.textContent);
  })()`), ['component', 'xds']);
  assert.equal(await evaluate(`(() => {
    const list = document.querySelector('#metadata-list-horizontal dl');
    const originalWidth = list.style.inlineSize;
    try {
      list.style.inlineSize = '1px';
      const [first, second] = list.children;
      return second.getBoundingClientRect().top > first.getBoundingClientRect().top;
    } finally {
      list.style.inlineSize = originalWidth;
    }
  })()`), true);

  const {root: documentNode} = await send('DOM.getDocument');
  for (const example of ['basic', 'horizontal', 'multi']) {
    // CDP exposes Chromium's native AX role spelling, not an ARIA role token.
    const roles = [['dl', 'DescriptionList'], ['dt', 'term'], ['dd', 'definition']];
    for (const [tag, role] of roles) {
      const {nodeId} = await send('DOM.querySelector', {
        nodeId: documentNode.nodeId, selector: `#metadata-list-${example} ${tag}`,
      });
      const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
      assert.equal(node.ignored, false, `${example} ${tag}`);
      assert.equal(node.role.value, role, `${example} ${tag}`);
      if (tag === 'dl') assert.equal(node.name?.value ?? '', '');
    }
  }
  // The rich Tags value must retain the same native pair, not just token paint.
  for (const [tag, role] of [['dt', 'term'], ['dd', 'definition']]) {
    const {nodeId} = await send('DOM.querySelector', {
      nodeId: documentNode.nodeId,
      selector: `#metadata-list-multi dl > div:nth-child(5) > ${tag}`,
    });
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(node.ignored, false, `rich Tags ${tag}`);
    assert.equal(node.role.value, role, `rich Tags ${tag}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('MetadataList: named examples, keyboard disclosure, wrapping, and native term/definition roles passed');
});
