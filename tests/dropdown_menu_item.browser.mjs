import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8206'});
  await send('Page.bringToFront');
  await waitFor(`document.hasFocus() && !!document.getElementById('dropdown-menu-item-showcase')`);
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const menu = id => `${byId(id)}.querySelector('[data-menu-list]')`;
  const trigger = id => `${byId(id)}.querySelector('button')`;
  const rows = id => `${menu(id)}.querySelectorAll('[role=menuitem]')`;
  const isOpen = id => `${menu(id)}.matches(':popover-open')`;
  const press = async (key, code, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode, modifiers});
    }
  };
  const open = async id => {
    await evaluate(`${trigger(id)}.scrollIntoView({block:'center'}); ${trigger(id)}.focus(); ${trigger(id)}.click()`);
    await waitFor(`${isOpen(id)} && document.activeElement === ${rows(id)}[0]`);
  };

  const basic = 'dropdown-menu-item-examples';
  const showcase = 'dropdown-menu-item-showcase';
  for (const [id, title, expected] of [
    [basic, 'DropdownMenuItem — Basic', [
      ['Edit', 'Modify this item', false], ['Duplicate', 'Create a copy', false],
      ['Delete', 'This action cannot be undone', false],
    ]],
    [showcase, 'DropdownMenuItem', [
      ['Edit', 'Modify this item', true], ['Duplicate', 'Create a copy', true],
      ['Share', null, true], ['Delete', 'This action cannot be undone', true],
    ]],
  ]) {
    assert.equal(await evaluate(`${byId(id)}.querySelector('h2').textContent`), title);
    await open(id);
    assert.deepEqual(await evaluate(`Array.from(${rows(id)}, row => [
      row.querySelector('.astryx-item__label').textContent,
      row.querySelector('.astryx-item__description')?.textContent ?? null,
      !!row.querySelector('.astryx-item__start svg'),
    ])`), expected);
    assert.ok(await evaluate(`Array.from(${rows(id)}).every(row => row.tabIndex === -1 &&
      !row.querySelector('button,a,input,select,textarea,summary,[tabindex],[contenteditable]'))`));
    assert.deepEqual(await evaluate(`Array.from(${rows(id)}, row => row.dataset.variant)`),
      id === basic ? ['default', 'default', 'default'] : ['default', 'default', 'default', 'destructive']);
    if (id === showcase) {
      assert.deepEqual(await evaluate(`(() => {
        const row = ${rows(id)}[3];
        row.style.setProperty('--color-text-error', 'rgb(150, 20, 30)');
        row.style.setProperty('--color-icon-error', 'rgb(170, 40, 50)');
        return ['.astryx-item__label','.astryx-item__description','.astryx-item__start svg']
          .map(selector => getComputedStyle(row.querySelector(selector)).color);
      })()`), ['rgb(150, 20, 30)', 'rgb(150, 20, 30)', 'rgb(170, 40, 50)']);
      const {nodes} = await send('Accessibility.getFullAXTree');
      assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menuitem' && node.name?.value.startsWith('Delete')));
    }
    await press('ArrowDown', 'ArrowDown', 40);
    await waitFor(`document.activeElement === ${rows(id)}[1]`);
    await press('Home', 'Home', 36);
    await waitFor(`document.activeElement === ${rows(id)}[0]`);
    await press('End', 'End', 35);
    await waitFor(`document.activeElement === ${rows(id)}[${expected.length - 1}]`);
    await press('Enter', 'Enter', 13);
    await waitFor(`!${isOpen(id)} && document.activeElement === ${trigger(id)} &&
      ${byId(id)}.querySelector('output').textContent === 'Delete requested'`);
  }

  // Every compound row must remain an action, not merely display its slots.
  for (const [index, label] of ['Edit', 'Duplicate', 'Share', 'Delete'].entries()) {
    await open(showcase);
    await evaluate(`${rows(showcase)}[${index}].click()`);
    await waitFor(`!${isOpen(showcase)} && document.activeElement === ${trigger(showcase)} &&
      ${byId(showcase)}.querySelector('output').textContent === ${JSON.stringify(`${label} requested`)}`);
  }

  const main = 'dropdown-menu-examples';
  await open(main);
  const disabled = `${rows(main)}[1]`;
  await press('ArrowDown', 'ArrowDown', 40);
  await waitFor(`document.activeElement === ${disabled} && ${disabled}.getAttribute('aria-disabled') === 'true'`);
  await press('Enter', 'Enter', 13);
  assert.ok(await evaluate(`${isOpen(main)} && ${byId(main)}.querySelector('output').textContent === 'No action selected'`));
  await press('Escape', 'Escape', 27);
  await waitFor(`!${isOpen(main)}`);

  const retained = 'dropdown-menu-keep-open';
  await open(retained);
  const row = `${rows(retained)}[0]`;
  await evaluate(`window.dropdownItemClicks = [];
    ${row}.addEventListener('click', event => window.dropdownItemClicks.push([
      event.detail, event.altKey, event.ctrlKey, event.metaKey, event.shiftKey,
    ]));`);
  await press('Enter', 'Enter', 13, 15);
  await waitFor(`${isOpen(retained)} && document.activeElement === ${row} && ${row}.textContent.includes('Unpin preview')`);
  await press(' ', 'Space', 32, 8);
  await waitFor(`${isOpen(retained)} && document.activeElement === ${row} && ${row}.textContent.includes('Pin preview')`);
  assert.deepEqual(await evaluate('window.dropdownItemClicks'), [
    [0, true, true, true, true], [0, false, false, false, true],
  ]);
  await press('End', 'End', 35);
  await press('Enter', 'Enter', 13);
  await waitFor(`!${isOpen(retained)} && document.activeElement === ${trigger(retained)}`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuItem: named compound examples, destructive ink, disabled and retained actions, and modifier-preserving activation');
});
