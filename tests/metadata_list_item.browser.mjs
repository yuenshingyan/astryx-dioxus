import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8134'});
  await waitFor(`!!document.querySelector('#metadata-project > dl > dd a')`);
  assert.deepEqual(await evaluate(`['metadata-deployment','metadata-project'].map(id => {
    const example = document.getElementById(id);
    const heading = example.previousElementSibling;
    const [title, list] = example.children;
    return [heading?.tagName, heading?.textContent, title.textContent, title.childElementCount,
      list.tagName, [...list.children].map(node => [
        node.tagName, node.textContent.trim(),
        node.querySelector('a')?.getAttribute('href') ?? null,
        node.querySelector('.astryx-badge')?.dataset.variant ?? null,
      ])];
  })`), [
    ['H3', 'MetadataListItem — Basic', 'Deployment', 0, 'DL', [
      ['DT', 'Environment', null, null], ['DD', 'Production', null, null],
      ['DT', 'Status', null, null], ['DD', 'Healthy', null, 'green'],
      ['DT', 'Version', null, null], ['DD', 'v2.14.0', null, null],
      ['DT', 'Last deployed', null, null], ['DD', 'June 12, 2026', null, null],
    ]],
    ['H3', 'MetadataListItem', 'Project Details', 0, 'DL', [
      ['DT', 'Name', null, null], ['DD', 'Design System v2', null, null],
      ['DT', 'Status', null, null], ['DD', 'Active', null, 'green'],
      ['DT', 'Owner', null, null], ['DD', 'Alice Johnson', '#', null],
      ['DT', 'Created', null, null], ['DD', 'January 15, 2025', null, null],
      ['DT', 'Priority', null, null], ['DD', 'High', null, 'red'],
      ['DT', 'Repository', null, null], ['DD', 'github.com/org/design-system', '#', null],
    ]],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const term = document.querySelector('[data-testid="metadata-environment-label"]');
    const value = document.querySelector('[data-testid="metadata-environment-value"]');
    const textTop = node => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return range.getBoundingClientRect().top;
    };
    return [term.textContent, value.textContent, term.nextElementSibling === value,
      Math.abs(textTop(term) - textTop(value)) <= 1 / 64,
      getComputedStyle(term).minHeight, getComputedStyle(value).marginInlineStart,
      getComputedStyle(term).wordBreak, getComputedStyle(value).wordBreak];
  })()`), ['Environment', 'Production', true, true, '24px', '0px', 'break-word', 'break-word']);
  assert.deepEqual(await evaluate(`(() => {
    const example = document.querySelector('#metadata-list-multi');
    const item = example.querySelector('dl > div').cloneNode(true);
    const fixture = document.createElement('dl');
    fixture.style.cssText = 'position:absolute;width:80px;word-break:normal;overflow-wrap:normal';
    fixture.append(item);
    const [term, value] = item.children;
    term.textContent = value.textContent = 'MetadataIdentifier'.repeat(4);
    example.append(fixture);
    try {
      return [getComputedStyle(term).wordBreak, getComputedStyle(value).wordBreak,
        term.scrollWidth > term.clientWidth, value.scrollWidth === value.clientWidth,
        value.clientHeight > term.clientHeight];
    } finally {
      fixture.remove();
    }
  })()`), ['normal', 'break-word', true, true, true]);
  const item = `document.getElementById('metadata-item-root')`;
  const measureTarget = `(() => {
    const target = ${item};
    const dl = target.closest('dl');
    const term = dl.querySelector('dt');
    const value = term.nextElementSibling;
    const icon = term.firstElementChild;
    const style = getComputedStyle(target);
    return [target.tagName, target.parentElement === dl, target.matches('.astryx-metadata-list-item.metadata-item-raw.metadata-item-probe'),
      style.outlineOffset, target.style.marginBlockStart, target.dataset.testid, term.dataset.testid ?? null,
      value.dataset.testid ?? null, value.matches('.astryx-metadata-list-item'), icon?.matches('.astryx-metadata-list-item__icon'),
      getComputedStyle(term).columnGap, getComputedStyle(term).fontWeight, getComputedStyle(term).color === getComputedStyle(icon).color];
  })()`;
  const readPairRoles = async () => {
    const {root} = await send('DOM.getDocument');
    for (const [tag, roles] of [['dt', ['term', 'DescriptionListTerm']], ['dd', ['definition', 'DescriptionListDetail']]]) {
      const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#metadata-item-layout dl ' + tag});
      assert.ok(nodeId, tag);
      const {node} = await send('DOM.describeNode', {nodeId});
      const {nodes} = await send('Accessibility.getPartialAXTree', {backendNodeId: node.backendNodeId, fetchRelatives: false});
      assert.ok(nodes.some(ax => ax.backendDOMNodeId === node.backendNodeId && !ax.ignored && roles.includes(ax.role?.value)), `${tag}: ${JSON.stringify(nodes)}`);
    }
  };
  await waitFor(`${item}?.dataset.metadataMounted === 'true'`);
  assert.deepEqual(await evaluate(measureTarget), ['DT', true, true, '3px', '0px', 'metadata-item-region-label', 'metadata-item-region-label',
    'metadata-item-region-value', false, true, '8px', '500', true]);
  await readPairRoles();
  assert.equal(await evaluate(`(() => {
    const term = ${item};
    const root = term.closest('#metadata-item-layout');
    const value = term.nextElementSibling;
    const ltr = term.getBoundingClientRect().right <= value.getBoundingClientRect().left;
    root.dir = 'rtl';
    const rtl = term.getBoundingClientRect().left >= value.getBoundingClientRect().right;
    root.removeAttribute('dir');
    return ltr && rtl;
  })()`), true);
  await evaluate(`${item}.click()`);
  await waitFor(`document.querySelector('#metadata-item-clicks').textContent === '1'`);
  await evaluate(`document.querySelector('#metadata-item-layout-toggle').click()`);
  await waitFor(`${item}?.tagName === 'DIV' && ${item}.dataset.metadataMounted === 'true'`);
  assert.deepEqual(await evaluate(measureTarget), ['DIV', true, true, '3px', '0px', 'metadata-item-region', null,
    null, false, true, '8px', '500', true]);
  assert.equal(await evaluate(`getComputedStyle(${item}).rowGap`), '2px');
  await readPairRoles();
  await evaluate(`${item}.click()`);
  await waitFor(`document.querySelector('#metadata-item-clicks').textContent === '2'`);
  await evaluate(`window.metadataOwner = document.querySelector('#metadata-project > dl > dd a'); metadataOwner.focus()`);
  assert.equal(await evaluate(`document.activeElement === metadataOwner && metadataOwner.textContent === 'Alice Johnson'`), true);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && ['term','DescriptionListTerm'].includes(node.role?.value) && node.name?.value === 'Environment'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'link' && node.name?.value === 'Alice Johnson'));
  assert.deepEqual(exceptions, []);
  console.log('MetadataListItem: named patterns, layout and wrapping, caller target routing, AX roles and focusable value link passed');
});
