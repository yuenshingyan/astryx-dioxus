import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8277'});

  const directory = "document.querySelector('#power-search-directory')";
  const input = `${directory}?.querySelector('[role="combobox"]')`;
  const result = `${directory}.querySelector('[role="status"][aria-live="polite"]')`;
  const names = `Array.from(${directory}.querySelectorAll('tbody tr > td:first-child'), cell => cell.textContent.trim())`;
  await waitFor(directory);
  await waitFor(`${input} && ${result}?.textContent === '5 results'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await evaluate(names), ['Alice Chen', 'Bob Dylan', 'Charlie Kim', 'Dana Scully', 'Evan Wright']);
  assert.deepEqual(await evaluate(`Array.from(${directory}.querySelectorAll('thead th'), cell => cell.textContent.trim())`), ['Name', 'Status', 'Start Date']);
  const searchStatus = () => evaluate(`(() => {
    const search = ${input};
    search.focus();
    search.value = 'Status';
    search.dispatchEvent(new Event('input', {bubbles:true}));
  })()`);
  await searchStatus();
  await waitFor(`${input}.value === 'Status'`);
  const status = `Array.from(${directory}.querySelectorAll('[role="option"]')).find(option => option.textContent.trim() === 'Status')`;
  await waitFor(`${status} && ${input}.getAttribute('aria-expanded') === 'true'`);
  const selectStatus = async () => {
    // Exercise active-option acceptance without a synthetic detail=0 click
    // reaching the document-level popover light-dismiss listener.
    for (const key of ['ArrowDown', 'Enter']) {
      await send('Input.dispatchKeyEvent', {type: 'keyDown', key});
      await send('Input.dispatchKeyEvent', {type: 'keyUp', key});
      if (key === 'ArrowDown') await waitFor(`${status}.getAttribute('aria-selected') === 'true'`);
    }
  };
  await selectStatus();

  const editor = `${directory}.querySelector('.astryx-popover[aria-label="Filter editor"]:popover-open')`;
  const operator = `${editor}?.querySelector('select[aria-label="Operator"]')`;
  const value = `${editor}?.querySelector('select[aria-label="Value"]')`;
  const apply = `Array.from(${editor}.querySelectorAll('button')).find(button => button.textContent.trim() === 'Apply')`;
  await waitFor(`${operator} && ${value}`);
  assert.equal(await evaluate(`${operator}.value`), 'is');
  assert.deepEqual(await evaluate(`Array.from(${operator}.options, option => option.value)`), ['is', 'is_not']);
  await evaluate(`{
    const select = ${value};
    select.value = Array.from(select.options).find(option => option.textContent === 'Active').value;
    select.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  await waitFor(`${apply}?.disabled === false`);
  await evaluate(`${apply}.click()`);
  await waitFor(`${result}.textContent === '3 results' && ${names}.length === 3`);
  assert.deepEqual(await evaluate(names), ['Alice Chen', 'Charlie Kim', 'Evan Wright']);

  const remove = `${directory}.querySelector('button[aria-label="Remove Status is Active"]')`;
  await waitFor(remove);
  await evaluate(`${remove}.click()`);
  await waitFor(`${result}.textContent === '5 results' && ${names}.length === 5`);
  assert.deepEqual(await evaluate(names), ['Alice Chen', 'Bob Dylan', 'Charlie Kim', 'Dana Scully', 'Evan Wright']);
  await searchStatus();
  await waitFor(`${input}.value === 'Status' && ${input}.getAttribute('aria-expanded') === 'true' && ${status}`);
  await selectStatus();
  await waitFor(`${operator} && ${value}`);
  await evaluate(`{
    const select = ${operator};
    select.value = 'is_not';
    select.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  await waitFor(`${operator}.value === 'is_not'`);
  await evaluate(`{
    const select = ${value};
    select.value = Array.from(select.options).find(option => option.textContent === 'Active').value;
    select.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  await waitFor(`${apply}?.disabled === false`);
  await evaluate(`${apply}.click()`);
  await waitFor(`${result}.textContent === '2 results' && ${names}.length === 2`);
  assert.deepEqual(await evaluate(names), ['Bob Dylan', 'Dana Scully']);
  // Keep the two keyboard cases above and independently exercise one trusted
  // pointer selection, rather than replacing pointer coverage with keyboard input.
  await evaluate(`${directory}.querySelector('.astryx-token__remove').click()`);
  await waitFor(`${result}.textContent === '5 results'`);
  await searchStatus();
  await waitFor(`${status} && ${input}.getAttribute('aria-expanded') === 'true'`);
  await evaluate(`(async () => {
    const option = ${status};
    option.scrollIntoView({block:'nearest', inline:'nearest'});
    const animations = option.closest('[popover]')?.getAnimations({subtree:true}) ?? [];
    await Promise.allSettled(animations.filter(animation => Number.isFinite(animation.effect?.getComputedTiming().endTime))
      .map(animation => animation.finished));
    await document.fonts.ready;
    window.configPointerWasTrusted = false;
    option.addEventListener('pointerdown', event => { window.configPointerWasTrusted = event.isTrusted; }, {once:true});
  })()`);
  const point = await evaluate(`(() => {
    const option = ${status}; const rect = option.getBoundingClientRect();
    const x = rect.left + rect.width / 2, y = rect.top + rect.height / 2;
    const hit = document.elementFromPoint(x, y);
    return {x, y, isTarget: hit === option || option.contains(hit)};
  })()`);
  assert.ok(point.isTarget, 'native pointer must hit the directory Status option');
  const position = {x:point.x, y:point.y};
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...position, buttons:0});
  await send('Input.dispatchMouseEvent', {type:'mousePressed', ...position, button:'left', buttons:1, clickCount:1});
  await send('Input.dispatchMouseEvent', {type:'mouseReleased', ...position, button:'left', buttons:0, clickCount:1});
  await waitFor(`${operator} && ${value}`);
  assert.equal(await evaluate('window.configPointerWasTrusted'), true);
  assert.ok(await evaluate(`${directory}.contains(document.getElementById(${editor}.dataset.popoverAnchor))`));
  await evaluate(`{
    const select = ${value};
    select.value = Array.from(select.options).find(option => option.textContent === 'Active').value;
    select.dispatchEvent(new Event('change', {bubbles:true}));
  }`);
  await waitFor(`${apply}?.disabled === false`);
  await evaluate(`${apply}.click()`);
  await waitFor(`${result}.textContent === '3 results'`);
  assert.deepEqual(await evaluate(names), ['Alice Chen', 'Charlie Kim', 'Evan Wright']);
  assert.deepEqual(exceptions, []);
  console.log('usePowerSearchConfig: generated enum editor, controlled row filtering, and removal passed');
});
