import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Anatomy, accessible naming and layout contracts, NOT a visual parity test.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8291'});
  await waitFor("document.querySelector('#tree-list-catalog-examples [role=tree]')");

  const headerTree = `Array.from(document.querySelectorAll('#tree-list-catalog-examples [role=tree]')).find(tree => tree.hasAttribute('aria-labelledby'))`;
  const naming = await evaluate(`(() => {
    const tree = ${headerTree};
    return {
      header: document.getElementById(tree.getAttribute('aria-labelledby')).textContent,
      fallback: tree.getAttribute('aria-label'),
      descriptions: Array.from(tree.querySelectorAll('[role=treeitem]')).map(row => ({
        label: row.getAttribute('aria-label'),
        description: document.getElementById(row.getAttribute('aria-describedby')).textContent,
      })),
    };
  })()`);
  assert.equal(naming.header, 'Resource library');
  assert.equal(naming.fallback, null);
  assert.deepEqual(naming.descriptions, [
    {label: 'Documents', description: 'Shared with the team'},
    {label: 'Budget', description: 'Updated yesterday'},
    {label: 'Report', description: 'Opens the report'},
    {label: 'Export', description: 'Selects the export row'},
  ]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'tree' && node.name?.value === 'Resource library'));
  for (const {label, description} of naming.descriptions) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'treeitem' &&
      node.name?.value === label && node.description?.value === description), label);
  }

  const guideMetrics = await evaluate(`['lineGuides (default)', 'noGuides'].map(label => {
    const tree = document.querySelector('[role=tree][aria-label="' + label + '"]');
    return Array.from(tree.querySelectorAll('[role=group]')).map(group => ({
      indent: getComputedStyle(group).marginInlineStart,
      guide: getComputedStyle(group).backgroundImage,
    }));
  })`);
  assert.equal(guideMetrics[0].length, 2);
  assert.equal(guideMetrics[1].length, 2);
  assert.deepEqual(guideMetrics[0].map(group => group.indent), guideMetrics[1].map(group => group.indent));
  assert.ok(guideMetrics[0].every(group => group.guide.includes('linear-gradient')));
  assert.ok(guideMetrics[1].every(group => group.guide === 'none'));

  const project = `document.querySelector('[role=tree][aria-label="Project files"]')`;
  const branch = `${project}.querySelector('[role=treeitem][aria-label="src"]')`;
  const leaf = `${project}.querySelector('[role=treeitem][aria-label="README.md"]')`;
  await waitFor(`${branch}?.getAttribute('aria-expanded') === 'true'`);
  const markerWidths = () => evaluate(`[${branch}, ${leaf}].map(row =>
    row.querySelector(':scope > .astryx-tree-list__row > .astryx-tree-list__marker').getBoundingClientRect().width)`);
  const expandedWidths = await markerWidths();
  assert.ok(expandedWidths[0] > 0);
  assert.equal(expandedWidths[0], expandedWidths[1]);
  assert.equal(await evaluate(`${leaf}.querySelector('.astryx-tree-list__marker').children.length`), 0);
  assert.equal(await evaluate(`${branch}.querySelector('.astryx-tree-list__marker svg path').getAttribute('d')`), 'm6 4 4 4-4 4');
  await evaluate(`${branch}.querySelector(':scope > .astryx-tree-list__row').click()`);
  await waitFor(`${branch}.getAttribute('aria-expanded') === 'false'`);
  await waitFor(`${branch}.querySelector(':scope > [role=group]').getClientRects().length === 0`);
  assert.deepEqual(await markerWidths(), expandedWidths);

  const slots = await evaluate(`(() => {
    const tree = document.querySelector('[role=tree][aria-label="Interactive settings"]');
    return {
      start: tree.querySelector('[aria-label="Settings"] .astryx-tree-list__start svg') !== null,
      end: tree.querySelector('[aria-label="Documentation"] .astryx-tree-list__end svg') !== null,
      href: tree.querySelector('[aria-label="Documentation"] a').getAttribute('href'),
    };
  })()`);
  assert.deepEqual(slots, {start: true, end: true, href: '#tree-list-documentation'});

  const recipeTree = name => `document.querySelector('[role=tree][aria-label="${name}"]')`;
  const recipeRow = (name, label) => `${recipeTree(name)}.querySelector('[role=treeitem][aria-label="${label}"]')`;
  const clickRow = async (name, label) => {
    const {x, y} = await evaluate(`(() => {
      const row = ${recipeRow(name, label)}.querySelector(':scope > .astryx-tree-list__row');
      row.scrollIntoView({block: 'center'});
      const rect = row.getBoundingClientRect();
      // Hit the painted row padding, not the label's text node.
      return {x: rect.right - 4, y: rect.top + rect.height / 2};
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  for (const [name, labels] of [
    ['File tree with icons', ['src', 'App.tsx', 'index.tsx', 'package.json']],
    ['Interactive settings', ['Settings', 'General', 'Advanced', 'Documentation']],
  ]) {
    assert.deepEqual(await evaluate(`Array.from(${recipeTree(name)}.querySelectorAll('[role=treeitem]'))
      .map(row => row.getAttribute('aria-label'))`), labels);
    for (const label of labels.filter(label => label !== 'Documentation')) {
      const expected = name === 'File tree with icons' || label === 'Settings';
      assert.equal(await evaluate(`${recipeRow(name, label)}.querySelector(':scope > .astryx-tree-list__row > .astryx-tree-list__start svg') !== null`), expected);
    }
    const branchLabel = labels[0];
    await clickRow(name, branchLabel);
    await waitFor(`${recipeRow(name, branchLabel)}.getAttribute('aria-expanded') === 'false'`);
    assert.equal(await evaluate(`${recipeRow(name, labels[1])}.getClientRects().length`), 0);
    await clickRow(name, branchLabel);
    await waitFor(`${recipeRow(name, labels[1])}.getClientRects().length > 0`);
    for (const label of labels.slice(1).filter(label => label !== 'Documentation')) {
      await clickRow(name, label);
      await waitFor(`${recipeRow(name, label)}.getAttribute('aria-selected') === 'true'`);
      assert.deepEqual(await evaluate(`Array.from(${recipeTree(name)}.querySelectorAll('[aria-selected="true"]'))
        .map(row => row.getAttribute('aria-label'))`), [label], 'caller selection replaces the previous action row');
    }
  }
  await clickRow('Interactive settings', 'Documentation');
  await waitFor("location.hash === '#tree-list-documentation'");
  assert.equal(await evaluate(`${recipeRow('Interactive settings', 'Advanced')}.getAttribute('aria-selected')`), 'true',
    'following the documentation link does not select a different settings action');
  assert.deepEqual(exceptions, []);
  console.log('TreeList closure: AX names, guide/marker geometry, recipe anatomy, pointer row actions and documentation navigation passed');
});
