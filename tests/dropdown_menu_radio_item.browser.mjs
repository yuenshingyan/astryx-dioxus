import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8204'});
  const trigger = `document.querySelector('#dropdown-menu-radio-group-examples [aria-haspopup=menu]')`;
  const menuIsOpen = `${trigger}.getAttribute('aria-expanded') === 'true'`;
  const rows = `Array.from(document.querySelectorAll('#sort-options [role="menuitemradio"]'))`;
  await waitFor(`document.getElementById('sort-options')?.dataset.mountedRoot === 'sort-options'`);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.click()`);
  await waitFor(menuIsOpen);
  const state = `${rows}.map(row => [row.getAttribute('aria-checked'), row.tabIndex, row.getAttribute('aria-disabled')])`;
  assert.deepEqual(await evaluate(state), [['false', -1, null], ['false', -1, null], ['false', -1, 'true']]);
  await evaluate(`document.getElementById('sort-oldest').click()`);
  await waitFor(`${rows}[1].getAttribute('aria-checked') === 'true' && !(${menuIsOpen})`);
  await evaluate(`${trigger}.click()`);
  await waitFor(menuIsOpen);
  await evaluate(`document.getElementById('sort-name').click()`);
  assert.deepEqual(await evaluate(state), [['false', -1, null], ['true', -1, null], ['false', -1, 'true']]);
  assert.ok(await evaluate(menuIsOpen));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menuitemradio' && node.name?.value.includes('Oldest first')));
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuRadioItem: controlled selection, disabled activation, and menuitemradio semantics passed');
});
