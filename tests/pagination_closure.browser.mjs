import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only: this suite does not assert pinned visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8225'});
  const root = `document.querySelector('#pagination-closure-contracts')`;
  // Navigation may finish before Dioxus mounts the fixture; keep polling until both exist.
  const nav = `${root}?.querySelector('nav[aria-label="Controlled contract"]')`;
  const events = `document.querySelector('#pagination-closure-events').textContent`;
  const next = `${nav}.querySelector('button[aria-label="Next page"]')`;
  const select = `${nav}.querySelector('select')`;
  await waitFor(`${nav}?.textContent.includes('31–40 of 95')`);
  assert.equal(await evaluate(`${nav}.dataset.size`), 'md');
  // Size 10 is not a configured choice, so Selector displays it as a disabled placeholder.
  assert.deepEqual(await evaluate(`Array.from(${select}.options, option => ({
    value: option.value, text: option.textContent, disabled: option.disabled, selected: option.selected,
  }))`), [
    {value: '', text: '10', disabled: true, selected: true},
    {value: '3', text: '3', disabled: false, selected: false},
    {value: '17', text: '17', disabled: false, selected: false},
    {value: '41', text: '41', disabled: false, selected: false},
  ]);
  assert.equal(await evaluate(events), '');

  // The same request is emitted again when the caller declines to publish it.
  await evaluate(`${next}.click()`);
  await waitFor(`${events} === 'page:5'`);
  assert.match(await evaluate(`${nav}.textContent`), /31–40 of 95/);
  await evaluate(`${next}.click()`);
  await waitFor(`${events} === 'page:5,page:5'`);
  assert.match(await evaluate(`${nav}.textContent`), /31–40 of 95/);

  await evaluate(`${root}.querySelector('button[data-accepting]').click()`);
  await waitFor(`${root}.querySelector('button[data-accepting]').dataset.accepting === 'true'`);
  await evaluate(`Array.from(${root}.children).find(node => node.textContent === 'Set caller page to 2').click()`);
  await waitFor(`${nav}.textContent.includes('11–20 of 95')`);
  assert.equal(await evaluate(events), 'page:5,page:5');
  await evaluate(`${next}.click()`);
  await waitFor(`${nav}.textContent.includes('21–30 of 95')`);
  assert.equal(await evaluate(events), 'page:5,page:5,page:3');

  const changeSize = async value => {
    await evaluate(`(() => {
      const select = ${select};
      select.value = '${value}';
      select.dispatchEvent(new Event('change', {bubbles: true}));
    })()`);
  };
  await changeSize(17);
  await waitFor(`${nav}.textContent.includes('1–17 of 95')`);
  assert.equal(await evaluate(events), 'page:5,page:5,page:3,size:17,page:1');
  assert.equal(await evaluate(`${select}.value`), '17');
  // A new size must still emit onChange(1) when already on page one.
  await changeSize(41);
  await waitFor(`${nav}.textContent.includes('1–41 of 95')`);
  assert.equal(await evaluate(events), 'page:5,page:5,page:3,size:17,page:1,size:41,page:1');

  const beforeDisabled = await evaluate(events);
  for (const variant of ['pages', 'count', 'compact', 'dots', 'input', 'none']) {
    const disabled = `${root}.querySelector('nav[aria-label="Disabled ${variant}"]')`;
    assert.equal(await evaluate(`${disabled}.dataset.size`), 'sm');
    assert.ok(await evaluate(`Array.from(${disabled}.querySelectorAll('button')).every(button => button.getAttribute('aria-disabled') === 'true')`));
    assert.ok(await evaluate(`${disabled}.querySelector('select').disabled`));
    if (variant === 'input') assert.ok(await evaluate(`${disabled}.querySelector('input').disabled`));
    await evaluate(`(() => {
      const nav = ${disabled};
      nav.querySelectorAll('button').forEach(button => button.click());
      const select = nav.querySelector('select');
      select.value = '17';
      select.dispatchEvent(new Event('change', {bubbles: true}));
    })()`);
  }
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`);
  assert.equal(await evaluate(events), beforeDisabled, 'disabled controls must emit neither page nor size callbacks');
  // Pagination:09: urgent change precedes async action; every outstanding action owns loading.
  const transition = `document.querySelector('#pagination-transition-contract')`;
  const transitionNav = `${transition}.querySelector('nav')`;
  const trace = `document.querySelector('#pagination-transition-events').textContent`;
  const live = `document.querySelector('[data-astryx-live-region="polite"]')`;
  const advance = `${transitionNav}.querySelector('button[aria-label="Next page"]')`;
  const finish = `document.querySelector('#pagination-finish-action')`;
  assert.equal(await evaluate(`${transitionNav}.getAttribute('aria-label')`), 'Pagination');
  assert.ok(await evaluate(`Boolean(${transition}.querySelector('#pagination-transition-content').compareDocumentPosition(${transitionNav}) & Node.DOCUMENT_POSITION_FOLLOWING)`));
  assert.equal(await evaluate(`${transitionNav}.getAttribute('aria-busy')`), null);
  assert.equal(await evaluate(`${transitionNav}.querySelectorAll('.astryx-spinner').length`), 0);
  await evaluate(`${advance}.click()`);
  await waitFor(`${trace} === 'change:2;action:2;' && !${finish}.disabled`);
  await waitFor(`${live}?.textContent.includes('Page 2 of 4')`);
  assert.equal(await evaluate(`${live}.getAttribute('aria-live')`), 'polite');
  assert.equal(await evaluate(`${transitionNav}.getAttribute('aria-busy')`), 'true');
  assert.equal(await evaluate(`${transitionNav}.querySelectorAll('.astryx-spinner').length`), 1);
  assert.match(await evaluate(`${transition}.querySelector('p').textContent`), /content page 2/);
  assert.notEqual(await evaluate(`${advance}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${advance}.click()`);
  await waitFor(`${trace} === 'change:2;action:2;change:3;action:3;'`);
  await waitFor(`${live}?.textContent.includes('Page 3 of 4')`);
  await evaluate(`${finish}.click()`);
  await waitFor(`${trace}.endsWith('settled:2;')`);
  assert.equal(await evaluate(`${transitionNav}.getAttribute('aria-busy')`), 'true', 'one outstanding action must keep loading');
  assert.equal(await evaluate(`${transitionNav}.querySelectorAll('.astryx-spinner').length`), 1);
  await evaluate(`${finish}.click()`);
  await waitFor(`${trace}.endsWith('settled:2;settled:3;') && ${transitionNav}.getAttribute('aria-busy') === null`);
  assert.equal(await evaluate(`${transitionNav}.querySelectorAll('.astryx-spinner').length`), 0);
  assert.match(await evaluate(`${transition}.querySelector('p').textContent`), /content page 3/);
  assert.deepEqual(exceptions, []);
  console.log('Pagination closure: controlled requests, caller updates, arbitrary sizes, callback order, reset on page one, disabled display matrix passed');
});
