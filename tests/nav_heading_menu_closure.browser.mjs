import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8178'});
  await waitFor(`document.getElementById('heading-menu-size-override')`);
  // Computed sizing verifies the CSS contract, not pinned visual parity.
  for (const [suffix, size, minimum, blockPadding, inlinePadding] of [
    ['sm', 'sm', '160px', '4px', '8px'],
    ['md', 'md', '200px', '8px', '8px'],
    ['lg', 'lg', '240px', '12px', '12px'],
    ['override', 'lg', '123px', '12px', '12px'],
  ]) {
    assert.deepEqual(await evaluate(`(() => {
      const menu = document.getElementById('heading-menu-size-${suffix}');
      const row = menu.firstElementChild;
      const style = getComputedStyle(row);
      return [menu.getAttribute('role'), menu.dataset.size, getComputedStyle(menu).minWidth,
        row.dataset.size, style.paddingBlockStart, style.paddingInlineStart];
    })()`), ['menu', size, minimum, size, blockPadding, inlinePadding], suffix);
  }
  const menu = `document.getElementById('heading-menu-size-override')`;
  const count = `document.getElementById('heading-menu-closure-count').textContent`;
  const focused = () => evaluate('document.activeElement.id');
  const key = async (key, code, windowsVirtualKeyCode) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  assert.deepEqual(await evaluate(`[${menu}.querySelectorAll('[role="menuitem"]').length,
    ${menu}.querySelectorAll('[role="separator"]').length,
    ${menu}.querySelector('span:not([class])').textContent]`), [2, 1, 'Custom content']);
  await evaluate(`${menu}.scrollIntoView({block: 'center'}); ${menu}.focus()`);
  await key('ArrowDown', 'ArrowDown', 40);
  assert.equal(await focused(), 'heading-menu-closure-action');
  await key('Enter', 'Enter', 13);
  await waitFor(`${count} === '1'`);
  await key(' ', 'Space', 32);
  await waitFor(`${count} === '2'`);
  await key('ArrowUp', 'ArrowUp', 38);
  assert.equal(await focused(), 'heading-menu-closure-disabled');
  await key('Enter', 'Enter', 13);
  await key(' ', 'Space', 32);
  await evaluate(`document.getElementById('heading-menu-closure-disabled').click()`);
  assert.equal(await evaluate(count), '2', 'disabled callbacks remain inert for both keys and click');
  await key('ArrowDown', 'ArrowDown', 40);
  assert.equal(await focused(), 'heading-menu-closure-action', 'ArrowDown wraps past disabled row');
  await key('u', 'KeyU', 85);
  assert.equal(await focused(), 'heading-menu-closure-disabled', 'typeahead includes disabled rows');
  await key('Home', 'Home', 36);
  assert.equal(await focused(), 'heading-menu-closure-action');
  await key('End', 'End', 35);
  assert.equal(await focused(), 'heading-menu-closure-disabled');
  assert.equal(await evaluate(count), '2');
  assert.deepEqual(exceptions, []);
  console.log('NavHeadingMenu closure: all size minima/padding, arbitrary override, custom content, keyboard and disabled callback assertions passed');
});
