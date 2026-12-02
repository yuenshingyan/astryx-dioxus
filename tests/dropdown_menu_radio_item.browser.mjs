import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8204'});
  const trigger = section => `document.querySelector('#${section} [aria-haspopup="menu"]')`;
  const sortTrigger = trigger('dropdown-menu-radio-group-examples');
  const settingsTrigger = trigger('dropdown-menu-group-with-selectable');
  const isOpen = control => `${control}.getAttribute('aria-expanded') === 'true'`;
  const byId = id => `document.getElementById('${id}')`;
  const [newest, oldest, unavailable] = ['sort-newest', 'sort-oldest', 'sort-name'].map(byId);
  const rows = group => `[...${byId(group)}.querySelectorAll('[role="menuitemradio"]')]`;
  const sortRows = rows('sort-options');
  const checked = items => `${items}.filter(row => row.getAttribute('aria-checked') === 'true').map(row => row.id || row.textContent.trim())`;
  const focused = node => `document.activeElement === ${node}`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  const down = () => press('ArrowDown', 'ArrowDown', 40);
  const enter = () => press('Enter', 'Enter', 13);
  const space = () => press(' ', 'Space', 32);
  const open = async control => {
    await waitFor(`${control}?.style.anchorName`);
    await evaluate(`${control}.scrollIntoView({block:'center'}); ${control}.focus()`);
    await down();
    await waitFor(isOpen(control));
  };
  const center = node => evaluate(`(() => {
    const {left, top, width, height} = ${node}.getBoundingClientRect();
    const x = left + width / 2, y = top + height / 2;
    if (!${node}.contains(document.elementFromPoint(x, y))) throw new Error('Menu row is not hit-testable');
    return {x, y};
  })()`);
  const hover = async node => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await center(node)});
  const click = async node => {
    const point = await center(node);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', buttons: 1, clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  };

  await waitFor(`${oldest}?.dataset.mountedRoot === 'sort-oldest'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await open(sortTrigger);
  await waitFor(focused(newest));
  assert.deepEqual(await evaluate(`${sortRows}.map(row => [row.getAttribute('aria-checked'), row.tabIndex, row.getAttribute('aria-disabled')])`),
    [['false', -1, null], ['false', -1, null], ['false', -1, 'true']]);
  assert.deepEqual(await evaluate(`(() => {
    const row = ${oldest};
    const slots = [...row.children].filter(child => child.matches('.astryx-item__start, .astryx-item__content, .astryx-item__end'));
    return [row.getAttribute('role'), row.dataset.mountedRoot === row.id,
      slots.map(slot => slot.className),
      row.querySelector('.astryx-item__label').textContent, row.querySelector('.astryx-item__description').textContent,
      !!row.querySelector('.astryx-item__start svg'), row.querySelector('.astryx-item__end .astryx-badge').textContent,
      row.querySelector(':scope > .astryx-radio-indicator').getAttribute('aria-hidden'),
      !!row.querySelector('input,button,[role="radio"]')];
  })()`), ['menuitemradio', true, ['astryx-item__start', 'astryx-item__content', 'astryx-item__end'],
    'Oldest first', 'Earlier reports first', true, 'History', 'true', false]);
  assert.equal(await evaluate(`${newest}.querySelector('.astryx-item__label').textContent`), 'Newest first');
  assert.equal(await evaluate(`!!${newest}.querySelector('.astryx-item__start, .astryx-item__description, .astryx-item__end')`), false);

  await down();
  await waitFor(focused(oldest));
  await down();
  await waitFor(focused(unavailable));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menuitemradio' && node.name?.value === 'Name' &&
    node.properties?.some(property => property.name === 'disabled' && property.value?.value === true)));
  await enter();
  await space();
  assert.ok(await evaluate(`(${isOpen(sortTrigger)}) && ${focused(unavailable)}`));
  assert.deepEqual(await evaluate(checked(sortRows)), []);
  await press('ArrowUp', 'ArrowUp', 38);
  await waitFor(focused(oldest));
  await press('n', 'KeyN', 78);
  await waitFor(focused(unavailable));

  await hover(oldest);
  await waitFor(focused(oldest));
  await hover(unavailable);
  assert.ok(await evaluate(focused(oldest)));
  await click(unavailable);
  assert.ok(await evaluate(`(${isOpen(sortTrigger)}) && ${focused(oldest)}`));
  assert.deepEqual(await evaluate(checked(sortRows)), []);
  await click(oldest);
  await waitFor(`!(${isOpen(sortTrigger)}) && ${focused(sortTrigger)} && ${checked(sortRows)}.join() === 'sort-oldest'`);
  await open(sortTrigger);
  assert.deepEqual(await evaluate(checked(sortRows)), ['sort-oldest']);
  await space();
  await waitFor(`!(${isOpen(sortTrigger)}) && ${focused(sortTrigger)} && ${checked(sortRows)}.join() === 'sort-newest'`);

  // The titled compound example opts out of closing; only its selected row changes.
  const modelRows = rows('run-settings-model');
  await open(settingsTrigger);
  assert.deepEqual(await evaluate(checked(modelRows)), ['Balanced']);
  await enter();
  await waitFor(`(${isOpen(settingsTrigger)}) && ${checked(modelRows)}.join() === 'Fast'`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuRadioItem: root and slots, disabled navigation and pointer skipping, exclusive selection, and inherited close policies passed');
});
