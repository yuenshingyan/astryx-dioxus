import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Exercises the real mounted recipes, not a second test-only configuration.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1280, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8277'});
  const recipe = title => `(() => {
    const heading = Array.from(document.querySelectorAll('#power-search-examples h3')).find(h => h.textContent === ${JSON.stringify(title)});
    let node = heading?.nextElementSibling;
    while (node && !node.matches('.astryx-power-search-config')) node = node.nextElementSibling;
    return node;
  })()`;
  const full = recipe('PowerSearch — Full Featured');
  const preset = recipe('PowerSearch — Preset Filters');
  const basic = recipe('PowerSearch');
  const books = "document.querySelector('#power-search-with-table')";
  const editorFor = root => `${root}.querySelector('.astryx-popover[aria-label="Filter editor"]:popover-open')`;
  let editor = editorFor(full);
  const button = (root, label) => `Array.from(${root}.querySelectorAll('button')).find(b => b.textContent.trim() === ${JSON.stringify(label)})`;
  const option = (root, label) => `Array.from(${root}.querySelectorAll('[role="option"]')).find(o => o.textContent.trim() === ${JSON.stringify(label)})`;
  const control = (root, label) => `${root}.querySelector('[aria-label="${label}"]')`;
  const setValue = async (node, value, event = 'input') => {
    await waitFor(node);
    await evaluate(`${node}.value = ${JSON.stringify(value)}; ${node}.dispatchEvent(new Event(${JSON.stringify(event)}, {bubbles:true}))`);
  };
  const open = async (root, field) => {
    editor = editorFor(root);
    const input = `${root}.querySelector('[role="combobox"]')`;
    await evaluate(`${input}.focus()`);
    await waitFor(`document.activeElement === ${input} && ${input}.getAttribute('aria-expanded') === 'true' && ${option(root, field)}`);
    await evaluate(`${option(root, field)}.click()`);
    await waitFor(`${editor}?.querySelector('[aria-label="Operator"]')`);
    assert.ok(await evaluate(`${root}.contains(document.getElementById(${editor}.dataset.popoverAnchor))`));
  };
  const apply = async () => {
    await waitFor(`${button(editor, 'Apply')}?.disabled === false`);
    await evaluate(`${button(editor, 'Apply')}.click()`);
    await waitFor(`!${editor}`);
  };
  const selectLabel = async (label, text) => {
    const select = control(editor, label);
    await waitFor(select);
    const value = await evaluate(`Array.from(${select}.options).find(o => o.textContent === ${JSON.stringify(text)})?.value`);
    assert.notEqual(value, undefined, `missing ${label} choice ${text}`);
    await setValue(select, value, 'change');
  };
  const labels = root => `Array.from(${root}.querySelectorAll('.astryx-token__label')).map(n => n.textContent)`;
  await waitFor(`${full}?.querySelector('[role="combobox"]') && ${preset} && ${basic}`);
  // The shared CDP helper creates a tab without bringing it to the foreground.
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await evaluate(labels(full)), []);
  assert.deepEqual(await evaluate(labels(preset)), ['Status is Open', 'Priority is High']);
  assert.deepEqual(await evaluate(labels(basic)), ['Status is Open', 'Title contains dashboard']);

  // 21: multi-select enum, scalar enum, entity list, and free text all commit.
  await open(full, 'Status');
  assert.ok(await evaluate(`${button(editor, 'Apply')}.disabled`));
  for (const label of ['Open', 'Closed']) {
    await evaluate(`${control(editor, 'Values')}.focus()`);
    await waitFor(option(editor, label));
    await evaluate(`${option(editor, label)}.click()`);
  }
  await apply();
  await waitFor(`${labels(full)}.includes('Status is any of Open, Closed')`);
  await open(full, 'Priority');
  await selectLabel('Value', 'High');
  await apply();
  await waitFor(`${labels(full)}.includes('Priority is High')`);
  await open(full, 'Assignee');
  await setValue(control(editor, 'Search entities'), 'Alice');
  await waitFor(`${button(editor, 'Alice Chen')} && !${button(editor, 'Bob Martinez')}`);
  await evaluate(`${button(editor, 'Alice Chen')}.click()`);
  await waitFor(button(editor, 'Bob Martinez'));
  await evaluate(`${button(editor, 'Bob Martinez')}.click()`);
  await apply();
  await waitFor(`${labels(full)}.includes('Assignee is any of Alice Chen, Bob Martinez')`);
  await open(full, 'Title');
  await setValue(control(editor, 'Value'), 'release dashboard');
  await apply();
  await waitFor(`${labels(full)}.includes('Title contains release dashboard')`);
  assert.equal(await evaluate(`${labels(full)}.length`), 4);

  // 22 and 24: initial values are editable controlled filters, not static labels.
  await evaluate(`${preset}.querySelector('[aria-label="Remove Priority is High"]').click()`);
  await waitFor(`${labels(preset)}.length === 1`);
  assert.deepEqual(await evaluate(labels(preset)), ['Status is Open']);
  editor = editorFor(basic);
  const editableBasic = `Array.from(${basic}.querySelectorAll('.astryx-token__action'))
    .find(node => node.textContent.trim() === 'Title contains dashboard')`;
  await waitFor(editableBasic);
  await evaluate(`${editableBasic}.click()`);
  await waitFor(`${control(editor, 'Value')}?.value === 'dashboard'`);
  await setValue(control(editor, 'Value'), 'roadmap');
  await apply();
  await waitFor(`${labels(basic)}.includes('Title contains roadmap')`);
  assert.deepEqual(await evaluate(labels(preset)), ['Status is Open']);
  assert.equal(await evaluate(`${labels(full)}.length`), 4);

  // 23: generated numeric/enum/string operators intersect, and removal restores rows.
  const titles = `${books}.querySelector('tbody')`;
  const rows = `Array.from(${titles}.querySelectorAll('tr')).map(tr => tr.cells[0].textContent)`;
  const count = `${books}.querySelector('[role="status"]')`;
  assert.equal(await evaluate(`${count}.textContent`), '5 results');
  await open(books, 'Publication Year');
  await selectLabel('Operator', 'greater than or equal');
  await setValue(control(editor, 'Value'), '1950');
  await apply();
  await waitFor(`${count}.textContent === '2 results'`);
  assert.deepEqual(await evaluate(rows), ['Dune', 'Sapiens']);
  await open(books, 'Genre');
  await selectLabel('Value', 'Science Fiction');
  await apply();
  await waitFor(`${count}.textContent === '1 results'`);
  assert.deepEqual(await evaluate(rows), ['Dune']);
  await open(books, 'Title');
  await selectLabel('Operator', 'does not contain');
  await setValue(control(editor, 'Value'), 'DUNE');
  await apply();
  await waitFor(`${count}.textContent === '0 results'`);
  assert.deepEqual(await evaluate(rows), []);
  for (let remaining = 3; remaining > 0; remaining--) {
    await evaluate(`${books}.querySelector('.astryx-token__remove').click()`);
    await waitFor(`${labels(books)}.length === ${remaining - 1}`);
  }
  await waitFor(`${count}.textContent === '5 results'`);
  assert.deepEqual(await evaluate(rows), ['Dune', 'Pride and Prejudice', '1984', 'The Hobbit', 'Sapiens']);
  assert.deepEqual(exceptions, []);
  console.log('PowerSearch closure: four actual showcase recipes, editors, initial tokens, and generated AND filtering');
});
