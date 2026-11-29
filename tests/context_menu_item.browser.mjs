import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8232'});
  await send('Page.bringToFront');
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const surface = id => `${byId(id)}.querySelector('.astryx-context-menu')`;
  const menu = id => `${surface(id)}.querySelector('[role="menu"]')`;
  const first = id => `${menu(id)}.querySelector('[role="menuitem"]')`;
  const trigger = id => `${byId(id)}.querySelector('[data-context-menu-disabled]')`;
  const isOpen = id => `${surface(id)}.matches(':popover-open')`;
  const press = async (key, code, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode, modifiers});
    }
  };
  const open = async id => {
    await evaluate(`${trigger(id)}.scrollIntoView({block: 'center'}); ${trigger(id)}.focus()`);
    await press('F10', 'F10', 121, 8);
    await waitFor(`${isOpen(id)} && document.activeElement === ${first(id)}`);
  };
  const point = row => evaluate(`(() => {
    const {left, top, width, height} = ${row}.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  const click = async (row, button = 'left', modifiers = 0) => {
    const coordinates = await point(row);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...coordinates, button, clickCount: 1, modifiers});
    }
  };

  const basic = 'context-menu-item-examples';
  const showcase = 'context-menu-item-showcase';
  await waitFor(`${byId(basic)} && document.hasFocus()`);
  for (const [id, expected, iconCount] of [
    [basic, ['Edit', 'Duplicate', 'Delete'], 0],
    [showcase, ['Edit', 'Duplicate', 'Share', 'Delete'], 4],
  ]) {
    await open(id);
    assert.deepEqual(await evaluate(`Array.from(${menu(id)}.querySelectorAll('[role=menuitem]'),
      row => row.querySelector('.astryx-item__label').textContent)`), expected);
    assert.ok(await evaluate(`${first(id)}.textContent.includes('Modify this item')`));
    assert.equal(await evaluate(`${menu(id)}.querySelectorAll('svg').length`), iconCount);
    await press('End', 'End', 35);
    await press('Enter', 'Enter', 13);
    await waitFor(`!${isOpen(id)} && document.activeElement === ${trigger(id)} &&
      ${byId(id)}.querySelector('output').textContent === 'Delete requested'`);
  }

  const states = 'context-menu-item-states';
  const copy = byId('context-item-copy');
  const disabled = byId('context-item-disabled');
  const link = byId('context-item-link');
  const newTab = byId('context-item-new-tab');
  const remove = byId('context-item-delete');
  const after = byId('context-item-after');
  const result = `${byId('context-item-action-result')}.textContent`;
  await open(states);
  // The showcase only reports success if both mounted events identify their owned menuitem roots.
  await waitFor(`${byId('context-item-mounted')}.textContent === 'true/true'`);
  assert.deepEqual(await evaluate(`Array.from(${menu(states)}.querySelectorAll('[role=menuitem]'), row => [
    row.tagName, row.tabIndex, row.getAttribute('aria-disabled'), row.getAttribute('href'), row.getAttribute('target'),
  ])`), [
    ['DIV', -1, null, null, null],
    ['A', -1, 'true', null, null],
    ['A', -1, null, '#context-item-destination', '_self'],
    ['A', -1, null, '#context-item-destination', '_blank'],
    ['DIV', -1, null, null, null],
  ]);
  assert.equal(await evaluate(`${link}.dataset.linkAdapter`), 'example');
  assert.equal(await evaluate(`${link}.dataset.rowPurpose`), 'details');
  assert.ok(await evaluate(`${newTab}.relList.contains('noopener') && ${newTab}.relList.contains('noreferrer')`));
  assert.ok(await evaluate(`${copy}.textContent.includes('Title only')`));
  assert.equal(await evaluate(`${menu(states)}.querySelectorAll('[role=menuitem] :is(button,a,input,[tabindex],[contenteditable])').length`), 0);

  // Distinct theme overrides catch use of the text token for destructive artwork.
  assert.deepEqual(await evaluate(`(() => {
    const example = ${byId(states)};
    example.style.setProperty('--color-text-error', 'rgb(150, 20, 30)');
    example.style.setProperty('--color-icon-error', 'rgb(170, 40, 50)');
    const colors = Array.from(${remove}.querySelectorAll('.astryx-item__label,.astryx-item__description,svg'),
      node => getComputedStyle(node).color);
    example.style.removeProperty('--color-text-error');
    example.style.removeProperty('--color-icon-error');
    return colors;
  })()`), ['rgb(170, 40, 50)', 'rgb(150, 20, 30)', 'rgb(150, 20, 30)']);

  await evaluate(`window.contextItemClicks = [];
    ${copy}.addEventListener('click', event => window.contextItemClicks.push([
      event.detail, event.altKey, event.ctrlKey, event.metaKey, event.shiftKey,
    ]));`);
  await press('Enter', 'Enter', 13, 15);
  await press(' ', 'Space', 32, 8);
  await waitFor(`${isOpen(states)} && document.activeElement === ${copy} &&
    ${copy}.textContent.includes('Copied') && ${byId('context-item-copies')}.textContent === '2'`);
  assert.deepEqual(await evaluate('window.contextItemClicks'), [
    [0, true, true, true, true], [0, false, false, false, true],
  ]);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(disabled)});
  assert.ok(await evaluate(`document.activeElement === ${copy}`));
  await click(disabled);
  assert.ok(await evaluate(`document.activeElement === ${copy} && ${isOpen(states)}`));
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`document.activeElement === ${disabled}`);
  await press('Enter', 'Enter', 13);
  await press(' ', 'Space', 32);
  assert.ok(await evaluate(`${isOpen(states)} && !location.hash && ${result} === 'No action yet'`));
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(link)});
  await waitFor(`document.activeElement === ${link}`);
  await press('Tab', 'Tab', 9);
  await waitFor(`!${isOpen(states)} && document.activeElement === ${after}`);

  await open(states);
  await press('ArrowDown', 'ArrowDown', 40);
  await press('ArrowDown', 'ArrowDown', 40);
  await press('Enter', 'Enter', 13);
  await waitFor(`!${isOpen(states)} && location.hash === '#context-item-destination' && ${result} === 'Details selected'`);
  await evaluate(`${after}.click(); history.replaceState(null, '', location.pathname + location.search)`);

  // Trusted pointer clicks exercise the browser's native new-tab activation.
  const modifier = await evaluate(`navigator.platform.startsWith('Mac') ? 4 : 2`);
  for (const [button, modifiers] of [['left', modifier], ['middle', 0]]) {
    await send('Page.bringToFront');
    await open(states);
    const {targetInfos} = await send('Target.getTargets');
    const seen = new Set(targetInfos.map(info => info.targetId));
    const destination = await evaluate(`${link}.href`);
    let popup;
    try {
      await click(link, button, modifiers);
      await waitFor(`!${isOpen(states)}`);
      for (let i = 0; i < 100 && !popup; i++) {
        const {targetInfos: targets} = await send('Target.getTargets');
        popup = targets.find(info => !seen.has(info.targetId) && info.url === destination);
        if (!popup) await new Promise(resolve => setTimeout(resolve, 50));
      }
      assert.ok(popup, `${button} click should open the native destination in another tab`);
      assert.ok(await evaluate(`!location.hash && ${result} === 'No action yet'`));
    } finally {
      if (popup) await send('Target.closeTarget', {targetId: popup.targetId});
    }
  }

  await send('Page.bringToFront');
  const heights = [];
  for (const size of ['sm', 'md', 'lg']) {
    const id = `context-item-${size}`;
    await open(id);
    assert.equal(await evaluate(`${surface(id)}.dataset.menuRowSize`), size);
    heights.push(await evaluate(`${first(id)}.getBoundingClientRect().height`));
    await press('Escape', 'Escape', 27);
    await waitFor(`!${isOpen(id)}`);
  }
  assert.ok(heights[0] > 0 && heights[0] < heights[1] && heights[1] < heights[2], `expected increasing row heights: ${heights}`);
  assert.deepEqual(exceptions, []);
  console.log('ContextMenuItem: examples, slots, destructive ink, disabled and retained rows, keyboard and hover focus, links and inherited sizing passed');
});
