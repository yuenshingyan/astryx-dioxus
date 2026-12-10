import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.paletteInlineScrollCalls = [];
    const original = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function(...args) {
      if (this.matches('.astryx-command-palette-item') &&
          this.closest('#command-palette-examples') && !this.closest('dialog')) {
        window.paletteInlineScrollCalls.push(this.dataset.value);
      }
      return original.apply(this, args);
    };
  `});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8270'});
  const trigger = "document.getElementById('command-palette-trigger')";
  const modal = "document.querySelector('#command-palette-examples dialog:modal')";
  const input = `${modal}?.querySelector('[role=combobox]')`;
  const results = `${modal}?.querySelector('.astryx-command-palette-list')`;
  await waitFor(`${trigger} && document.readyState === 'complete'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await waitFor(`document.querySelector('#command-palette-examples [data-highlighted]')`);
  // Mount effects have flushed before checking the preview's initial highlight path.
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.deepEqual(await evaluate('window.paletteInlineScrollCalls'), []);
  assert.equal(await evaluate(`document.activeElement?.closest('#command-palette-examples') !== null`), false);
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${input} && document.activeElement === ${input}`);
  assert.equal(await evaluate(`${modal}.getAttribute('aria-label')`), 'Command palette');
  assert.equal(await evaluate(`${modal}.style.getPropertyValue('--_dialog-width')`), '640px');
  assert.equal(await evaluate(`${modal}.style.getPropertyValue('--_dialog-max-height')`), '480px');
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code:key, windowsVirtualKeyCode});
  };
  const current = `document.getElementById((${input})?.getAttribute('aria-activedescendant'))?.textContent`;
  assert.equal(await evaluate(current), 'Home');
  assert.deepEqual(await evaluate(`[
    ${results}.id === ${input}.getAttribute('aria-controls'),
    ${results}.getAttribute('role'), ${results}.getAttribute('aria-label'),
    ${results}.contains(document.getElementById(${input}.getAttribute('aria-activedescendant'))),
  ]`), [true, 'listbox', 'Commands', true]);
  const assertActiveOption = async value => {
    assert.deepEqual(await evaluate(`(() => {
      const query = ${input};
      const list = document.getElementById(query.getAttribute('aria-controls'));
      const active = document.getElementById(query.getAttribute('aria-activedescendant'));
      const options = [...list.querySelectorAll('[role=option]')];
      return {
        queryFocused: document.activeElement === query,
        activeValue: options.includes(active) ? active.dataset.value : null,
        highlighted: options.filter(row => row.hasAttribute('data-highlighted')).map(row => row.dataset.value),
        selected: options.filter(row => row.getAttribute('aria-selected') !== 'false' || row.hasAttribute('data-selected')).map(row => row.dataset.value),
        uniqueIds: options.every(row => row.id && document.getElementById(row.id) === row)
          && new Set(options.map(row => row.id)).size === options.length,
        uniqueValues: options.every(row => row.dataset.value)
          && new Set(options.map(row => row.dataset.value)).size === options.length,
        hasNestedControls: options.some(row => row.querySelector('a[href], button, input, select, textarea, [tabindex], [role=button], [role=link]')),
      };
    })()`), {
      queryFocused: true, activeValue: value, highlighted: [value], selected: [],
      uniqueIds: true, uniqueValues: true, hasNestedControls: false,
    });
  };
  await assertActiveOption('home');
  await evaluate(`window.paletteResultsSurface = ${results}`);
  await press('ArrowDown', 40);
  await waitFor(`${current} === 'Settings'`);
  await assertActiveOption('settings');
  await press('ArrowUp', 38);
  await waitFor(`${current} === 'Home'`);
  await assertActiveOption('home');
  await press('ArrowDown', 40);
  await waitFor(`${current} === 'Settings'`);
  for (const key of ['ArrowDown', 'ArrowUp', 'Enter']) {
    assert.equal(await evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {
      key: ${JSON.stringify(key)}, bubbles: true, cancelable: true, isComposing: true,
    }))`), true);
    assert.equal(await evaluate(current), 'Settings');
    assert.equal(await evaluate(`document.activeElement === ${input} && ${modal} !== null`), true);
    assert.equal(await evaluate(`document.querySelector('#command-palette-examples output').textContent`), '');
  }
  await send('Input.insertText', {text:'HEL'});
  await waitFor(`${current} === 'Help'`);
  await press('Home', 36);
  assert.equal(await evaluate(`${input}.selectionStart`), 0);
  await press('End', 35);
  assert.equal(await evaluate(`${input}.selectionStart`), 3);
  assert.equal(await evaluate(current), 'Help');
  await send('Input.insertText', {text:'X'});
  await waitFor(`${results}?.querySelector('.astryx-command-palette-empty')?.textContent === 'No results'`);
  await waitFor(`${modal}?.querySelector('[data-astryx-modal-live-region=polite]')?.textContent === 'No results'`);
  assert.equal(await evaluate(`document.activeElement === ${input}`), true);
  assert.equal(await evaluate(`${input}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`${input}.hasAttribute('aria-controls') || ${input}.hasAttribute('aria-activedescendant')`), false);
  assert.equal(await evaluate(`${modal}.querySelector('[role=listbox]') === null`), true);
  assert.deepEqual(await evaluate(`[
    ${results} === window.paletteResultsSurface,
    ${results}.getAttribute('role'), ${results}.getAttribute('aria-label'),
    ${results}.querySelector('[role=status], [aria-live]') === null,
  ]`), [true, null, null, true]);
  await press('Backspace', 8);
  await waitFor(`${current} === 'Help'`);
  assert.deepEqual(await evaluate(`[
    ${results} === window.paletteResultsSurface,
    ${results}.id === ${input}.getAttribute('aria-controls'),
    ${results}.getAttribute('role'), ${results}.getAttribute('aria-label'),
  ]`), [true, true, 'listbox', 'Commands']);
  await assertActiveOption('help');
  const selectedOutput = "document.querySelector('#command-palette-examples output')";
  assert.equal(await evaluate(`${selectedOutput}.textContent`), '');
  await press('Enter', 13);
  await waitFor(`!${modal} && document.activeElement === ${trigger} && ${selectedOutput}.textContent === 'help'`);
  // The caller receives the close request and controls reopening. A new session
  // must not retain the previous query or dispatch another command on Escape.
  await evaluate(`${trigger}.click()`);
  await waitFor(`${input} && document.activeElement === ${input}`);
  assert.equal(await evaluate(`${input}.value`), '');
  assert.equal(await evaluate(`${results}.querySelectorAll('[role=option]').length`), 5);
  assert.equal(await evaluate(current), 'Home');
  await press('Escape', 27);
  await waitFor(`!${modal} && document.activeElement === ${trigger}`);
  assert.equal(await evaluate(`${selectedOutput}.textContent`), 'help');
  const inline = "document.querySelector('#command-palette-examples [role=combobox]')";
  assert.equal(await evaluate(`document.getElementById(${inline}.getAttribute('aria-controls')).querySelectorAll('[role=option]').length`), 5);
  assert.equal(await evaluate(`${inline}.hasAttribute('data-autofocus') || ${inline}.closest('dialog') !== null`), false);
  // Exercise the pinned static inline recipe itself, independently of the extra modal.
  const inlineList = `document.getElementById(${inline}.getAttribute('aria-controls'))`;
  const inlineActive = `document.getElementById(${inline}.getAttribute('aria-activedescendant'))`;
  const pinnedCommands = [
    ['home', 'Home'], ['settings', 'Settings'], ['profile', 'Profile'],
    ['dashboard', 'Dashboard'], ['help', 'Help'],
  ];
  assert.deepEqual(await evaluate(`[...${inlineList}.querySelectorAll('[role=option]')]
    .map(row => [row.dataset.value, row.textContent])`), pinnedCommands);
  await evaluate(`${inline}.focus()`);
  const assertInlineActive = async value => {
    await waitFor(`${inlineActive}?.dataset.value === ${JSON.stringify(value)}`);
    assert.deepEqual(await evaluate(`(() => {
      const query = ${inline};
      const list = ${inlineList};
      return [document.activeElement === query, list.contains(${inlineActive}),
        [...list.querySelectorAll('[data-highlighted]')].map(row => row.dataset.value),
        list.querySelectorAll('[aria-selected=true], [data-selected]').length,
        query.closest('dialog') === null];
    })()`), [true, true, [value], 0, true]);
  };
  for (const [value] of pinnedCommands) {
    await assertInlineActive(value);
    await press('Enter', 13);
    await waitFor(`${selectedOutput}.textContent === ${JSON.stringify(value)}`);
    // Inline selection reports the identifier without removing the preview.
    assert.equal(await evaluate(`${inlineList}.querySelectorAll('[role=option]').length`), 5);
    await press('ArrowDown', 40);
  }
  await assertInlineActive('home');
  await press('ArrowUp', 38);
  await assertInlineActive('help');
  await press('ArrowUp', 38);
  await assertInlineActive('dashboard');
  await send('Input.insertText', {text: 'DaSh'});
  await waitFor(`${inlineList}.querySelectorAll('[role=option]').length === 1`);
  await assertInlineActive('dashboard');
  assert.equal(await evaluate(`${inlineActive}.textContent`), 'Dashboard');
  await press('Enter', 13);
  await waitFor(`${selectedOutput}.textContent === 'dashboard'`);
  await evaluate(`${inline}.select()`);
  await press('Backspace', 8);
  await waitFor(`${inlineList}.querySelectorAll('[role=option]').length === 5`);
  assert.deepEqual(await evaluate(`[...${inlineList}.querySelectorAll('[role=option]')]
    .map(row => [row.dataset.value, row.textContent])`), pinnedCommands);
  await assertInlineActive('home');
  const footer = "document.querySelector('#command-palette-custom-footer .astryx-command-palette-footer')";
  assert.match(await evaluate(`${footer}.textContent`), /Pro tip: use.* to open anywhere/);
  assert.equal(await evaluate(`${footer}.textContent.includes('Navigate')`), false);
  const isApple = await evaluate(`(() => {
    const platform = navigator.userAgentData?.platform?.trim();
    return platform && platform.toLowerCase() !== 'unknown'
      ? /mac/i.test(platform) : /Mac|iPhone|iPad|iPod/.test(navigator.platform ?? '');
  })()`);
  await waitFor(`${footer}.querySelector('[role=img]')?.getAttribute('aria-label') === ${JSON.stringify(isApple ? 'Command + K' : 'Control + K')}`);
  assert.deepEqual(await evaluate(`(() => {
    const recipe = document.getElementById('command-palette-custom-footer');
    const footer = ${footer};
    const tip = footer.querySelector('[data-type=supporting]');
    const hint = footer.querySelector('[role=img]');
    return {
      values: [...recipe.querySelectorAll('[role=option]')].map(row => row.dataset.value),
      footerCount: recipe.querySelectorAll('.astryx-command-palette-footer').length,
      supportingTip: tip?.textContent.startsWith('Pro tip: use ') && tip.textContent.endsWith(' to open anywhere'),
      hintName: hint?.getAttribute('aria-label'),
      keyCount: hint?.querySelectorAll('kbd').length,
      interactive: footer.querySelector('button, a[href], input, [tabindex]') !== null,
      afterResults: Boolean(recipe.querySelector('.astryx-command-palette-list').compareDocumentPosition(footer) & Node.DOCUMENT_POSITION_FOLLOWING),
    };
  })()`), {
    values: ['home', 'settings'], footerCount: 1, supportingTip: true,
    hintName: isApple ? 'Command + K' : 'Control + K',
    keyCount: 2, interactive: false, afterResults: true,
  });
  const customModal = "document.querySelector('#command-palette-custom-dimensions dialog:modal')";
  await evaluate("document.getElementById('command-palette-custom-dimensions-trigger').click()");
  await waitFor(`${customModal}?.querySelector('[role=combobox]') === document.activeElement`);
  assert.deepEqual(await evaluate(`[
    ${customModal}.getAttribute('aria-label'),
    ${customModal}.style.getPropertyValue('--_dialog-width'),
    ${customModal}.style.getPropertyValue('--_dialog-max-height'),
  ]`), ['Find project files', 'min(92vw, 52rem)', 'calc(100dvh - 5rem)']);
  await press('Escape', 27);
  await waitFor(`!${customModal}`);
  assert.deepEqual(exceptions, []);
  console.log('CommandPalette: launcher, focus, keyboard and IME behavior, empty results, and custom footer passed');
});
