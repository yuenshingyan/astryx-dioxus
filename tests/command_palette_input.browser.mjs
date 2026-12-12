import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const element = id => `document.getElementById(${JSON.stringify(id)})`;
  const list = input => `document.getElementById(${input}.getAttribute('aria-controls'))`;
  const options = input => `[...${list(input)}.querySelectorAll('[role=option]')].map(option => option.textContent)`;
  const end = input => `${input}.parentElement.querySelector('.astryx-command-palette-input__end')`;
  const commands = ['Home', 'Settings', 'Profile', 'Help'];

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8221'});
  const input = element('command-query');
  await waitFor(`${input}?.getAttribute('aria-label') === 'Search commands' && document.readyState === 'complete'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`document.activeElement !== ${input} && !${input}.hasAttribute('autofocus')`), true);
  assert.equal(await evaluate(`${input}.placeholder`), 'Search…');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'searchbox' && node.name?.value === 'Search commands'));
  await evaluate(`${input}.focus()`);
  await send('Input.insertText', {text: 'Open project'});
  await waitFor(`${element('command-query-value')}.textContent === 'Open project'`);
  assert.equal(await evaluate(`document.activeElement === ${input} && !${input}.hasAttribute('aria-expanded') && !${input}.hasAttribute('aria-controls')`), true);

  await evaluate(`${element('command-query-mount')}.click()`);
  const autoFocus = element('command-query-autofocus');
  await waitFor(`${autoFocus} && document.activeElement === ${autoFocus}`);
  assert.equal(await evaluate(`${autoFocus}.getAttribute('aria-label')`), 'Search files');

  assert.equal(await evaluate(`${element('command-palette-input-examples')}.querySelector('h2').textContent`), 'CommandPaletteInput');
  assert.equal(await evaluate(`${element('command-palette-input-end-content')}.querySelector('h3').textContent`), 'CommandPaletteInput — With End Content');
  const example = element('command-palette-end-content-query');
  for (const query of [element('command-palette-showcase-query'), example]) {
    assert.deepEqual(await evaluate(options(query)), commands);
    assert.deepEqual(await evaluate(`[
      ${query}.getAttribute('role'), ${query}.getAttribute('aria-expanded'),
      ${query}.getAttribute('aria-label'), ${query}.placeholder,
      ${query}.hasAttribute('autofocus'), ${query}.hasAttribute('data-autofocus'),
      ${end(query)}.querySelector('kbd:last-child').textContent,
    ]`), ['combobox', 'true', 'Search commands', 'Search commands, files, or actions...', false, false, 'K']);
    const badge = `${end(query)}.querySelector('.astryx-kbd')`;
    const isApple = await evaluate(`(() => {
      const platform = navigator.userAgentData?.platform?.trim();
      return platform && platform.toLowerCase() !== 'unknown'
        ? /mac/i.test(platform) : /Mac|iPhone|iPad|iPod/.test(navigator.platform ?? '');
    })()`);
    await waitFor(`${badge}.getAttribute('aria-label') === ${JSON.stringify(isApple ? 'Command + K' : 'Control + K')}`);
    assert.deepEqual(await evaluate(`[
      ${query}.type,
      ${badge}.getAttribute('role'), ${badge}.getAttribute('aria-label'),
      [...${badge}.querySelectorAll('kbd')].map(key => key.textContent),
      [...${badge}.querySelectorAll('kbd')].every(key => key.getAttribute('aria-hidden') === 'true'),
      ${badge}.matches('a,button,input,[tabindex]') || !!${badge}.querySelector('a,button,input,[tabindex]'),
      ${query}.hasAttribute('aria-keyshortcuts'),
    ]`), ['text', 'img', isApple ? 'Command + K' : 'Control + K',
      [isApple ? '⌘' : 'Ctrl', 'K'], true, false, false],
    'the trailing Mod+K badge names the whole shortcut and is a display-only hint');

    // Exercise each named recipe, not just the shared end-content component.
    await evaluate(`${query}.focus()`);
    await send('Input.insertText', {text: 'profile'});
    await waitFor(`${list(query)}?.querySelectorAll('[role=option]').length === 1`);
    assert.deepEqual(await evaluate(options(query)), ['Profile']);
    assert.equal(await evaluate(`${query}.value`), 'profile');
    assert.equal(await evaluate(`${badge}.querySelector('kbd:last-child').textContent`), 'K',
      'query updates preserve the supporting hint');
    await evaluate(`${query}.select()`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Backspace', code: 'Backspace', windowsVirtualKeyCode: 8});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Backspace', code: 'Backspace', windowsVirtualKeyCode: 8});
    await waitFor(`${query}.value === '' && ${list(query)}?.querySelectorAll('[role=option]').length === 4`);
    assert.deepEqual(await evaluate(options(query)), commands);
  }
  await evaluate(`${example}.focus()`);
  await send('Input.insertText', {text: 'help'});
  await waitFor(`${list(example)}?.querySelectorAll('[role=option]').length === 1`);
  assert.deepEqual(await evaluate(options(example)), ['Help']);
  assert.equal(await evaluate(`${example}.value`), 'help');
  await send('Input.insertText', {text: 'x'});
  await waitFor(`${example}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`document.activeElement === ${example} && !${example}.hasAttribute('aria-controls') && !${example}.hasAttribute('aria-activedescendant')`), true);

  const controlled = element('command-query-controlled');
  assert.equal(await evaluate(`${controlled}.value`), 'Profile');
  assert.deepEqual(await evaluate(options(controlled)), commands);
  await evaluate(`${controlled}.focus(); ${controlled}.select()`);
  await send('Input.insertText', {text: 'Settings'});
  await waitFor(`${element('command-query-controlled-value')}.textContent === 'Settings'`);
  assert.equal(await evaluate(`${controlled}.value`), 'Settings');
  assert.deepEqual(await evaluate(options(controlled)), commands, 'caller callback does not also edit palette query');

  // Each explicit prop overrides only its own half of the context binding.
  const valueOnly = element('command-query-value-only');
  assert.equal(await evaluate(`${valueOnly}.value`), '', 'explicit empty value is not an omitted value');
  await evaluate(`${valueOnly}.focus()`);
  await send('Input.insertText', {text: 'Help'});
  await waitFor(`${list(valueOnly)}?.querySelectorAll('[role=option]').length === 1`);
  assert.deepEqual(await evaluate(options(valueOnly)), ['Help'], 'omitted callback still writes the palette query');
  await waitFor(`${element('command-query-context-reader')}.value === 'Help'`);
  assert.equal(await evaluate(`${element('command-query-context-reader')}.value`), 'Help', 'omitted value follows context updates');

  const callbackOnly = element('command-query-callback-only');
  assert.equal(await evaluate(`${callbackOnly}.value`), '', 'omitted value reads the initial context query');
  await evaluate(`${callbackOnly}.focus()`);
  await send('Input.insertText', {text: 'Settings'});
  await waitFor(`${element('command-query-callback-only-value')}.textContent === 'Settings'`);
  assert.deepEqual(await evaluate(options(callbackOnly)), commands, 'explicit callback replaces the context writer even when value is omitted');

  const toggle = element('command-query-busy');
  const trailing = end(controlled);
  const spinner = `${trailing}.querySelector('.astryx-command-palette-input__spinner')`;
  await evaluate(`${toggle}.click()`);
  await waitFor(`${spinner} && getComputedStyle(${spinner}).opacity === '1'`);
  assert.deepEqual(await evaluate(`[
    ${list(controlled)}.getAttribute('aria-busy'),
    ${trailing}.firstElementChild === ${spinner}, ${spinner}.getAttribute('aria-hidden'),
    getComputedStyle(${spinner}).transitionDelay,
    ${trailing}.lastElementChild.getBoundingClientRect().left >= ${spinner}.getBoundingClientRect().right,
  ]`), ['true', true, 'true', '0.15s', true]);
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${spinner} && !${list(controlled)}.hasAttribute('aria-busy')`);
  assert.equal(await evaluate(`${trailing}.querySelector('kbd:last-child').textContent`), 'K');
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteInput: focus, accessible roles and names, context and controlled queries, named examples, and pending slot layout');
});
