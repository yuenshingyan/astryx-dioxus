import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174'});
  const table = `document.getElementById('file-tree-table')`;
  const head = `${table}.tHead.querySelector('button')`;
  const root = `${table}.tBodies[0].rows[0]`;
  const cell = `${root}.cells[0]`;
  const disclosure = `${root}.querySelector('button')`;
  const rootName = `${cell}.querySelector('.astryx-table-tree__cell > span:last-child')`;
  const rowCount = `${table}.tBodies[0].rows.length`;
  const isOpen = button => `${button}.getAttribute('aria-expanded') === 'true'`;
  const nameOf = button => `${button}.getAttribute('aria-label')`;
  const controlsOf = button => `(${button}.getAttribute('aria-controls') ?? '').split(' ').filter(Boolean).map(id => document.getElementById(id)?.cells[0].textContent)`;
  const pointerClick = target => `${target}.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail: 1}))`;

  await waitFor(`!!${table}?.tBodies[0]?.rows.length`);
  assert.equal(await evaluate(rowCount), 4);
  assert.equal(await evaluate(nameOf(disclosure)), 'Collapse src');
  assert.equal(await evaluate(nameOf(head)), 'Expand all rows', 'mixed state offers expansion');
  assert.deepEqual(await evaluate(controlsOf(disclosure)), ['components', 'lib.rs']);
  const visibleFiles = `Array.from(${table}.tBodies[0].rows, row => row.cells[0].textContent.trim())`;
  assert.deepEqual(await evaluate(visibleFiles), ['src', 'components', 'lib.rs', 'Cargo.toml'],
    'nested file data starts with src expanded and components collapsed');
  const components = `${table}.tBodies[0].rows[1].querySelector('button')`;
  assert.equal(await evaluate(nameOf(components)), 'Expand components', 'human name, not src/components id');
  const componentsId = await evaluate(`${table}.tBodies[0].rows[1].id`);
  assert.ok(componentsId.endsWith('-tree-src_2f_components'), 'idKey retains the full nested path');
  await evaluate(`${components}.click()`);
  await waitFor(`${rowCount} === 6`);
  assert.deepEqual(await evaluate(visibleFiles),
    ['src', 'components', 'button.rs', 'table.rs', 'lib.rs', 'Cargo.toml']);
  assert.equal(await evaluate(nameOf(components)), 'Collapse components');
  assert.deepEqual(await evaluate(controlsOf(components)), ['button.rs', 'table.rs']);
  await evaluate(`${components}.click()`);
  await waitFor(`${rowCount} === 4`);
  assert.equal(await evaluate(`${table}.tBodies[0].rows[1].id`), componentsId,
    'folder identity survives expansion changes');
  assert.equal(await evaluate(`${components}.hasAttribute('aria-controls')`), false);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Collapse src'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'table' && node.name?.value === 'Files'));
  assert.equal(await evaluate(`${table}.querySelectorAll('[aria-level], tr[aria-expanded], [role=treegrid]').length`), 0);

  assert.deepEqual(await evaluate(`(() => {
    const branch = ${table}.tBodies[0].rows[1].querySelector('.astryx-table-tree__cell');
    const leaf = ${table}.tBodies[0].rows[2].querySelector('.astryx-table-tree__cell');
    const spacing = node => parseFloat(getComputedStyle(node).paddingInlineStart);
    const rootSize = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const ltr = [spacing(branch), spacing(leaf), branch.firstElementChild.getBoundingClientRect().width,
      leaf.firstElementChild.getBoundingClientRect().width];
    ${table}.dir = 'rtl';
    const rtl = [parseFloat(getComputedStyle(branch).paddingRight), parseFloat(getComputedStyle(branch).paddingLeft)];
    ${table}.removeAttribute('dir');
    return [ltr[0] / rootSize, ltr[1] / rootSize, ...ltr.slice(2), rtl[0] / rootSize, rtl[1]];
  })()`), [1, 1, 24, 24, 1, 0]);

  await evaluate(pointerClick(cell));
  assert.equal(await evaluate(isOpen(disclosure)), true, 'row clicks are off by default');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${disclosure}.focus()`);
  assert.equal(await evaluate(`document.activeElement === ${disclosure}`), true);
  // Include the character so Chromium runs the native button activation, not just key listeners.
  const enter = {key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13};
  await send('Input.dispatchKeyEvent', {type: 'keyDown', ...enter, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', ...enter});
  await waitFor(`${rowCount} === 2 && ${disclosure}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`${disclosure}.hasAttribute('aria-controls')`), false);
  assert.equal(await evaluate(`document.activeElement === ${disclosure}`), true);
  assert.equal(await evaluate(nameOf(disclosure)), 'Expand src');

  await evaluate(`${head}.click()`);
  await waitFor(`${rowCount} === 6 && ${isOpen(head)}`);
  assert.equal(await evaluate(nameOf(head)), 'Collapse all rows');
  assert.deepEqual(await evaluate(controlsOf(disclosure)), ['components', 'lib.rs']);
  assert.deepEqual(await evaluate(controlsOf(`${table}.tBodies[0].rows[1].querySelector('button')`)), ['button.rs', 'table.rs']);
  await evaluate(`${head}.click()`);
  await waitFor(`${rowCount} === 2 && !(${isOpen(head)})`);
  assert.equal(await evaluate(nameOf(head)), 'Expand all rows');

  const preference = `document.getElementById('file-tree-row-click')`;
  await evaluate(`${preference}.click()`);
  await waitFor(`${root}.matches('.astryx-table-tree__clickable-row')`);
  await evaluate(`${rootName}.click()`);
  assert.equal(await evaluate(isOpen(disclosure)), false, 'detail-zero activation is not a pointer click');
  await evaluate(pointerClick(rootName));
  await waitFor(`${rowCount} === 4 && ${isOpen(disclosure)}`);
  assert.deepEqual(await evaluate(controlsOf(disclosure)), ['components', 'lib.rs'], 'clickable child rows retain their controlled IDs');
  await evaluate(pointerClick(`${table}.tBodies[0].rows[2].cells[0]`));
  assert.equal(await evaluate(rowCount), 4, 'leaf rows are inert');

  for (const tag of ['button', 'a', 'input', 'div']) {
    await evaluate(`(() => {
      const target = document.createElement('${tag}');
      if (target.localName === 'div') target.contentEditable = 'true';
      const child = target.localName === 'input' ? target : target.appendChild(document.createElement('span'));
      ${root}.cells[1].append(target);
      ${pointerClick('child')};
      target.remove();
    })()`);
    assert.equal(await evaluate(isOpen(disclosure)), true, `${tag} does not toggle its owning row`);
  }
  await evaluate(`(() => {
    const selection = getSelection();
    selection.selectAllChildren(${rootName});
    ${pointerClick(rootName)};
    selection.removeAllRanges();
  })()`);
  assert.equal(await evaluate(isOpen(disclosure)), true, 'selected text does not toggle its owning row');
  await evaluate(pointerClick(disclosure));
  await waitFor(`${rowCount} === 2 && !(${isOpen(disclosure)})`);

  await evaluate(`${preference}.click()`);
  await waitFor(`!${root}.matches('.astryx-table-tree__clickable-row')`);
  await evaluate(pointerClick(rootName));
  assert.equal(await evaluate(isOpen(disclosure)), false, 'disabling row clicks removes pointer activation');

  await evaluate(`${disclosure}.focus()`);
  const space = {key: ' ', code: 'Space', windowsVirtualKeyCode: 32};
  await send('Input.dispatchKeyEvent', {type: 'keyDown', ...space, text: ' '});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', ...space});
  await waitFor(`${rowCount} === 4 && ${isOpen(disclosure)}`);
  assert.equal(await evaluate(`document.activeElement === ${disclosure}`), true);
  assert.deepEqual(await evaluate(controlsOf(disclosure)), ['components', 'lib.rs']);
  // Exercise the actual selection plugin, not a caller-rendered utility cell.
  await evaluate(`document.getElementById('file-tree-selection').click()`);
  await waitFor(`${root}.cells.length === 4 && !!${root}.querySelector('input[type=checkbox]')`);
  assert.deepEqual(await evaluate(`Array.from(${table}.tHead.rows[0].cells, c => c.textContent.trim())`),
    ['Select all rows', 'Name', 'Kind', 'Size']);
  assert.equal(await evaluate(`${root}.cells[0].querySelector('.astryx-table-tree__cell') === null`), true);
  assert.equal(await evaluate(`!!${root}.cells[1].querySelector('.astryx-table-tree__cell')`), true);
  assert.equal(await evaluate(`parseFloat(getComputedStyle(${table}.tBodies[0].rows[1].cells[1].firstElementChild).paddingInlineStart)`),
    await evaluate(`parseFloat(getComputedStyle(document.documentElement).fontSize)`));
  assert.deepEqual(await evaluate(`(${disclosure}.getAttribute('aria-controls') ?? '').split(' ').map(id => document.getElementById(id)?.cells[1].textContent)`),
    ['components', 'lib.rs']);
  await evaluate(`${preference}.click()`);
  await waitFor(`${root}.matches('.astryx-table-tree__clickable-row')`);
  await evaluate(pointerClick(`${root}.querySelector('input[type=checkbox]')`));
  await waitFor(`${root}.getAttribute('aria-selected') === 'true'`);
  assert.equal(await evaluate(rowCount), 4, 'selection checkbox does not collapse an expandable row');
  assert.equal(await evaluate(isOpen(disclosure)), true);
  await evaluate(pointerClick(`${table}.tBodies[0].rows[2].cells[1]`));
  assert.equal(await evaluate(rowCount), 4, 'selected-tree leaf rows remain inert');
  await evaluate(pointerClick(`${root}.cells[1].querySelector('.astryx-table-tree__cell > span:last-child')`));
  await waitFor(`${rowCount} === 2 && !(${isOpen(disclosure)})`);
  assert.equal(await evaluate(`${root}.getAttribute('aria-selected')`), 'true', 'row expansion preserves selection');
  assert.equal(await evaluate(`${disclosure}.hasAttribute('aria-controls')`), false);
  await evaluate(`${disclosure}.focus()`);
  for (const [key, code] of [['ArrowRight', 39], ['ArrowLeft', 37]]) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: code});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: code});
  }
  assert.equal(await evaluate(rowCount), 2, 'disclosures do not invent a treegrid arrow-key model');
  assert.equal(await evaluate(`document.activeElement === ${disclosure}`), true);
  assert.deepEqual(exceptions, []);
});
