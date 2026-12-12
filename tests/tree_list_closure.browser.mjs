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
  // Pinned mailbox counts belong to each row, not to the descendant group.
  const mailboxCounts = () => evaluate(`Array.from(${recipeTree('Mailbox tree')}.querySelectorAll('[role=treeitem]')).map(row => ({
    label: row.getAttribute('aria-label'),
    badges: Array.from(row.querySelectorAll(':scope > .astryx-tree-list__row > .astryx-tree-list__end .astryx-badge__label')).map(badge => badge.textContent),
  }))`);
  const expectedCounts = [
    {label: 'Inbox', badges: ['3']}, {label: 'Unread', badges: ['3']},
    {label: 'Starred', badges: []}, {label: 'Sent', badges: []}, {label: 'Drafts', badges: ['1']},
  ];
  assert.deepEqual(await mailboxCounts(), expectedCounts);
  await clickRow('Mailbox tree', 'Inbox');
  await waitFor(`${recipeRow('Mailbox tree', 'Inbox')}.getAttribute('aria-expanded') === 'false'`);
  await waitFor(`${recipeRow('Mailbox tree', 'Unread')}.getClientRects().length === 0`);
  assert.deepEqual(await mailboxCounts(), expectedCounts, 'collapse retains row-local badge counts');
  await clickRow('Mailbox tree', 'Inbox');
  await waitFor(`${recipeRow('Mailbox tree', 'Unread')}.getClientRects().length > 0`);
  await clickRow('Mailbox tree', 'Unread');
  await waitFor(`${recipeRow('Mailbox tree', 'Unread')}.getAttribute('aria-selected') === 'true'`);
  assert.deepEqual(await mailboxCounts(), expectedCounts, 'selecting an unread row does not mutate caller badge data');

  const selectedNavigation = () => evaluate(`Array.from(${recipeTree('Navigation tree')}.querySelectorAll('[aria-selected="true"]')).map(row => row.getAttribute('aria-label'))`);
  assert.deepEqual(await selectedNavigation(), ['About'], 'the pinned current page starts selected exclusively');
  assert.equal(await evaluate(`${recipeRow('Navigation tree', 'About')}.tabIndex`), 0, 'selected current page is the initial tab stop');
  await evaluate(`${recipeRow('Navigation tree', 'About')}.focus()`);
  const press = async key => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key});
  };
  await press('ArrowDown');
  await waitFor(`document.activeElement === ${recipeRow('Navigation tree', 'Contact')}`);
  assert.deepEqual(await selectedNavigation(), ['About'], 'focus navigation alone does not change the current page');
  await press('Enter');
  await waitFor(`${recipeRow('Navigation tree', 'Contact')}.getAttribute('aria-selected') === 'true'`);
  assert.deepEqual(await selectedNavigation(), ['Contact'], 'keyboard activation replaces current selection');
  await clickRow('Navigation tree', 'Home');
  await waitFor(`${recipeRow('Navigation tree', 'Home')}.getAttribute('aria-selected') === 'true'`);
  assert.deepEqual(await selectedNavigation(), ['Home'], 'pointer activation replaces current selection');

  const variantRows = await evaluate(`['lineGuides (default)', 'noGuides'].map(name => {
    const tree = document.querySelector('[role=tree][aria-label="' + name + '"]');
    const origin = tree.getBoundingClientRect().left;
    return Array.from(tree.querySelectorAll('[role=treeitem]')).map(row => ({
      label: row.getAttribute('aria-label'), level: row.getAttribute('aria-level'),
      expanded: row.getAttribute('aria-expanded'),
      inset: row.querySelector(':scope > .astryx-tree-list__row').getBoundingClientRect().left - origin,
    }));
  })`);
  assert.deepEqual(variantRows[0], variantRows[1], 'guides and indentation-only keep identical labels, levels, expansion and painted row insets');
  assert.deepEqual(variantRows[0].map(row => row.label), ['src', 'components', 'Button.tsx', 'Card.tsx', 'App.tsx', 'README.md']);
  assert.ok(variantRows[0][2].inset > variantRows[0][1].inset);
  assert.ok(variantRows[0][1].inset > variantRows[0][0].inset);

  await clickRow('Interactive settings', 'Documentation');
  await waitFor("location.hash === '#tree-list-documentation'");
  assert.equal(await evaluate(`${recipeRow('Interactive settings', 'Advanced')}.getAttribute('aria-selected')`), 'true',
    'following the documentation link does not select a different settings action');
  assert.deepEqual(exceptions, []);
  console.log('TreeList closure: AX names, guide/marker geometry, recipe anatomy, mailbox badges, current-page selection, variant indentation, pointer row actions and documentation navigation passed');
});
