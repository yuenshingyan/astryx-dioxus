import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior/layout checks, not a pinned-upstream screenshot comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8317'});
  await send('Page.bringToFront');
  await waitFor('document.hasFocus() && document.getElementById("tokenizer-controlled")');
  const input = 'document.getElementById("tokenizer-controlled")';
  const form = 'document.getElementById("tokenizer-controlled-form")';
  const values = `new FormData(${form}).getAll('chosen')`;
  const text = id => `document.getElementById(${JSON.stringify(id)}).textContent`;
  const press = async (key, code, modifiers = 0) => {
    // CDP needs the character text to synthesize native Enter button activation.
    // Key-only events exercise our keydown handlers but do not click native buttons.
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, windowsVirtualKeyCode: code, modifiers,
      ...(key === 'Enter' ? {text: '\r'} : {})});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, windowsVirtualKeyCode: code, modifiers});
  };
  const pick = async query => {
    await evaluate(`${input}.focus()`);
    await send('Input.insertText', {text: query});
    await waitFor(`${input}.getAttribute('aria-expanded') === 'true' && document.getElementById(${input}.getAttribute('aria-controls'))?.querySelector('[role=option]')`);
    await press('ArrowDown', 40);
    await press('Enter', 13);
  };
  const expectChange = async (count, metadata, proposed, selected) => {
    await waitFor(`${text('tokenizer-calls')} === '${count}'`);
    assert.equal(await evaluate(text('tokenizer-edit')), metadata);
    assert.equal(await evaluate(text('tokenizer-proposed')), proposed);
    assert.deepEqual(await evaluate(values), selected);
    assert.equal(await evaluate(`${form}.querySelectorAll('input[type=hidden]').length`), selected.length);
  };

  assert.deepEqual(await evaluate(values), ['1', '2']);
  await pick('Gamma');
  await expectChange(1, 'add|3|Gamma', '1,2,3', ['1', '2']);
  // Rejecting the proposal must leave both selected tokens and submitted values caller-owned.
  assert.deepEqual(await evaluate(`[...${form}.querySelectorAll('.astryx-tokenizer__token')].map(node => node.textContent.trim())`), ['Alpha', 'Beta']);
  await evaluate('document.getElementById("tokenizer-accept").click()');
  await waitFor(`${text('tokenizer-accept')} === 'Accepting edits'`);
  await pick('Gamma');
  await expectChange(2, 'add|3|Gamma', '1,2,3', ['1', '2', '3']);
  await pick('Delta');
  await expectChange(3, 'create|Delta|Delta', '1,2,3,Delta', ['1', '2', '3', 'Delta']);
  await evaluate(`${form}.querySelector('[aria-label="Remove Delta"]').click()`);
  await expectChange(4, 'remove|Delta|Delta', '1,2,3', ['1', '2', '3']);
  await evaluate(`${form}.querySelector('[aria-label="Remove Gamma"]').focus()`);
  await press('ArrowLeft', 37, 1); // CDP Alt modifier.
  await expectChange(5, 'reorder|3|Gamma', '1,3,2', ['1', '3', '2']);

  for (const variant of ['attached', 'detached']) {
    assert.equal(await evaluate(`document.querySelector('#tokenizer-status-${variant} .astryx-field-status').dataset.variant`), variant);
  }
  const tip = `document.querySelector('#tokenizer-status-tooltip button.astryx-info-tip')`;
  assert.equal(await evaluate(`${tip}.getAttribute('aria-label')`), 'Validation message');
  await evaluate(`${tip}.focus()`);
  await waitFor(`(() => { const node = document.getElementById(${tip}.getAttribute('aria-describedby')); return node && node.getBoundingClientRect().height > 0 && getComputedStyle(node).visibility === 'visible' && getComputedStyle(node).display !== 'none'; })()`);
  assert.equal(await evaluate(`document.getElementById(${tip}.getAttribute('aria-describedby')).textContent`), 'Review these tokens');

  for (const mode of ['none', 'inline', 'layer']) {
    const scope = `document.getElementById('tokenizer-layout-${mode}')`;
    const entry = `${scope}.querySelector('.astryx-tokenizer__entry')`;
    const marker = `${scope}.querySelector('[data-layout-marker]')`;
    const indicator = `${scope}.querySelector('.astryx-tokenizer__overflow')`;
    const markerY = `${marker}.getBoundingClientRect().top + scrollY`;
    await evaluate(`${marker}.focus()`);
    if (mode !== 'none') {
      await waitFor(`${indicator} && !${indicator}.hidden && /^\\+ [1-5] more$/.test(${indicator}.textContent)`);
      await waitFor(`${scope}.querySelector('[data-overflow-hidden]') && getComputedStyle(${scope}.querySelector('[data-overflow-hidden]')).display === 'none'`);
    }
    const rest = await evaluate(`({height: ${entry}.getBoundingClientRect().height, y: ${markerY}})`);
    await evaluate(`${scope}.querySelector('[role=combobox]').focus()`);
    if (mode === 'none') {
      assert.equal(await evaluate(`${indicator}`), null);
      assert.equal(await evaluate(`getComputedStyle(${scope}.querySelector('.astryx-tokenizer__values')).flexWrap`), 'wrap');
      assert.equal(await evaluate(`[...${scope}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display !== 'none').length`), 5);
      assert.equal(await evaluate(`${entry}.getBoundingClientRect().height`), rest.height);
    } else {
      await waitFor(`${entry}.getBoundingClientRect().height > ${rest.height} + 10`);
      assert.equal(await evaluate(`getComputedStyle(${indicator}).display`), 'none');
      assert.equal(await evaluate(`[...${scope}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display !== 'none').length`), 5);
      if (mode === 'inline') {
        assert.ok(await evaluate(`${markerY} > ${rest.y} + 10`), 'inline focus expansion moves the following control');
      } else {
        assert.equal(await evaluate(`getComputedStyle(${entry}).position`), 'absolute');
        assert.ok(Math.abs(await evaluate(markerY) - rest.y) < 1, 'layer focus expansion preserves the following control position');
      }
    }
    await evaluate(`${marker}.focus()`);
    await waitFor(`Math.abs(${entry}.getBoundingClientRect().height - ${rest.height}) < 1`);
    assert.ok(Math.abs(await evaluate(markerY) - rest.y) < 1, 'blur restores the original layout');
  }

  // Adaptive policy requires BOTH a compact viewport and a coarse primary pointer.
  const adaptive = 'document.getElementById("tokenizer-tags")';
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.setDeviceMetricsOverride', {width: 390, height: 844, deviceScaleFactor: 1, mobile: false});
  await waitFor(`${adaptive}.tagName === 'INPUT'`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true});
  await waitFor(`${adaptive}.tagName === 'BUTTON'`);
  assert.equal(await evaluate(`${input}.tagName`), 'INPUT', 'fixed popover ignores compact touch');
  await send('Emulation.setDeviceMetricsOverride', {width: 1280, height: 900, deviceScaleFactor: 1, mobile: false});
  await waitFor(`${adaptive}.tagName === 'INPUT'`);
  assert.equal(await evaluate('document.getElementById("tokenizer-clear-sheet").tagName'), 'BUTTON', 'fixed sheet ignores wide viewport');
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.clearDeviceMetricsOverride');
  // Search contract: timers are observed, not inferred from an arbitrary sleep.
  await evaluate(`window.tokenizerTimers = []; window.tokenizerOriginalTimeout = window.setTimeout;
    window.setTimeout = function(callback, delay, ...args) {
      window.tokenizerTimers.push(delay);
      return window.tokenizerOriginalTimeout.call(this, callback, delay, ...args);
    }`);
  const sourceInput = name => `document.getElementById('tokenizer-source-${name}')`;
  const rows = control => `[...document.getElementById(${control}.getAttribute('aria-controls')).querySelectorAll('[role=option]')].map(node => node.textContent.trim())`;
  const type = async (control, query) => {
    await evaluate(`${control}.focus(); ${control}.select()`);
    await send('Input.insertText', {text: query});
  };
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const local = sourceInput('local');
  await evaluate(`${local}.focus()`);
  await waitFor(`document.getElementById('tokenizer-source-calls-local').textContent === 'bootstrap' && ${local}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(rows(local)), ['Alpha', 'Beta', 'Gamma']);
  await evaluate('window.tokenizerTimers = []');
  await type(local, 'a');
  await waitFor(`document.getElementById('tokenizer-source-calls-local').textContent === 'a'`);
  assert.deepEqual(await evaluate(rows(local)), ['Alpha', 'Beta', 'Gamma']);
  assert.ok(!(await evaluate('window.tokenizerTimers')).includes(150), 'local source bypasses debounce');

  for (const name of ['async', 'immediate']) {
    const control = sourceInput(name);
    await evaluate(`window.tokenizerTimers = []; ${control}.focus()`);
    await waitFor(`window['tokenizerRelease-${name}'] && document.getElementById('tokenizer-source-calls-${name}').textContent === 'bootstrap'`);
    assert.deepEqual(await evaluate(rows(control)), ['Alpha', 'Beta']);
    assert.ok(!(await evaluate('window.tokenizerTimers')).includes(150), 'async bootstrap bypasses debounce');
    await evaluate(`window['tokenizerRelease-${name}']()`);
    await waitFor(`${rows(control)}.join(',') === 'Alpha,Beta,Gamma,Delta'`);
    await evaluate(`window.tokenizerTimers = []; window.tokenizerQueryStarted = performance.now(); delete window['tokenizerRelease-${name}']`);
    await type(control, 'a');
    await waitFor(`window['tokenizerRelease-${name}'] && document.getElementById('tokenizer-source-calls-${name}').textContent === 'a'`);
    const timers = await evaluate('window.tokenizerTimers');
    assert.equal(timers.includes(150), name === 'async', 'default async requests 150ms; explicit zero does not');
    if (name === 'async') {
      assert.ok(await evaluate(`window.tokenizerProbeTimes.async - window.tokenizerQueryStarted >= 140`), 'default async source is not invoked before debounce');
    }
    assert.deepEqual(await evaluate(rows(control)), ['Alpha', 'Beta']);
    await evaluate(`window['tokenizerRelease-${name}']()`);
    await waitFor(`${rows(control)}.join(',') === 'Alpha,Beta,Gamma,Delta' && !document.getElementById(${control}.getAttribute('aria-controls')).hasAttribute('aria-busy')`);
    await evaluate(`document.querySelector('#tokenizer-probe-${name} [data-late-update]').click()`);
    await frames();
    assert.deepEqual(await evaluate(rows(control)), ['Alpha', 'Beta', 'Gamma', 'Delta'], 'post-final update is ignored');
  }
  await evaluate('window.setTimeout = window.tokenizerOriginalTimeout');

  for (const name of ['threshold', 'threshold-create']) {
    const control = sourceInput(name);
    await evaluate(`${control}.focus()`);
    await waitFor(`document.getElementById('tokenizer-source-calls-${name}').textContent === 'bootstrap'`);
    await type(control, 'a');
    await frames();
    assert.equal(await evaluate(`document.getElementById('tokenizer-source-calls-${name}').textContent`), 'bootstrap', 'below threshold never invokes source');
    assert.equal(await evaluate(`${control}.getAttribute('aria-expanded')`), name.endsWith('create') ? 'true' : 'false');
    if (name.endsWith('create')) assert.deepEqual(await evaluate(rows(control)), ['Create “a”']);
    await type(control, 'abc');
    await waitFor(`document.getElementById('tokenizer-source-calls-${name}').textContent === 'abc'`);
  }
  for (const create of [false, true]) {
    const control = `document.querySelector('#tokenizer-menu-cap-${create} [role=combobox]')`;
    await evaluate(`${control}.focus()`);
    await frames();
    assert.equal(await evaluate(`${control}.getAttribute('aria-expanded')`), 'false', 'entries-on-focus defaults false');
    await type(control, 'A');
    await waitFor(`${control}.getAttribute('aria-expanded') === 'true'`);
    const actual = await evaluate(rows(control));
    assert.deepEqual(actual.slice(0, 10), Array.from({length: 10}, (_, i) => `A${i + 1}`));
    assert.equal(actual.length, create ? 11 : 10, 'default maxMenuItems excludes optional Create');
    if (create) assert.equal(actual[10], 'Create “A”');
  }
  for (const width of [80, 600]) {
    const scope = `document.getElementById('tokenizer-width-${width}')`;
    await evaluate(`${scope}.querySelector('[role=combobox]').focus()`);
    await waitFor(`${scope}.querySelector('.astryx-tokenizer__menu')`);
    const geometry = await evaluate(`({anchor: ${scope}.querySelector('.astryx-tokenizer__entry').getBoundingClientRect().width, menu: ${scope}.querySelector('.astryx-tokenizer__menu').getBoundingClientRect().width})`);
    assert.ok(Math.abs(geometry.menu - Math.max(width, geometry.anchor)) <= 1, 'pixel menu width never shrinks below anchor');
  }
  for (const name of ['default', 'null', 'rich', 'empty']) {
    const scope = `document.getElementById('tokenizer-empty-${name}')`;
    const control = `${scope}.querySelector('[role=combobox]')`;
    await type(control, 'unmatched');
    await waitFor(`${scope}.querySelector('[data-tokenizer-empty]')`);
    const content = `${scope}.querySelector('[data-tokenizer-empty]')`;
    if (name === 'default' || name === 'null') {
      assert.equal(await evaluate(`${content}.textContent`), 'No results found');
      await waitFor(`document.querySelector('[data-astryx-live-region=polite]')?.textContent === 'No results found'`);
    } else if (name === 'rich') {
      assert.equal(await evaluate(`${content}.querySelector('a').textContent`), 'Browse tags');
      assert.equal(await evaluate(`${content}.querySelector('button').textContent`), 'Create a tag');
      await waitFor(`document.querySelector('[data-astryx-live-region=polite]')?.textContent === 'No matches. Browse tagsCreate a tag'`);
      assert.equal(await evaluate(`document.querySelector('[data-astryx-live-region=polite]').getAttribute('aria-live')`), 'polite');
    } else {
      assert.equal(await evaluate(`${content}.textContent`), '');
      await frames();
      assert.notEqual(await evaluate(`document.querySelector('[data-astryx-live-region=polite]')?.textContent`), 'No results found', 'empty string does not announce fallback');
    }
  }
  // Inline rendering, polite DOM announcements, handle commands and role switching.
  const interaction = 'document.getElementById("tokenizer-interaction")';
  const command = async name => evaluate(`document.getElementById('tokenizer-command-${name}').click()`);
  const live = `document.querySelector('[data-astryx-live-region=polite]')`;
  assert.equal(await evaluate(`${interaction}.placeholder`), 'Choose tags');
  assert.equal(await evaluate(`${interaction}.labels[0].textContent.includes('Interaction tags')`), true);
  assert.equal(await evaluate(`document.getElementById(${interaction}.getAttribute('aria-describedby')).textContent`), 'Choose a category');
  const labelHelp = `document.querySelector('[aria-label="About Interaction tags"]')`;
  await evaluate(`${labelHelp}.focus()`);
  await waitFor(`(() => { const tip = document.getElementById(${labelHelp}.getAttribute('aria-describedby')); return tip?.textContent === 'Category help' && getComputedStyle(tip).visibility === 'visible' && getComputedStyle(tip).display !== 'none'; })()`);
  await command('focus');
  await waitFor(`document.activeElement === ${interaction} && ${interaction}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(rows(interaction)), ['Alpha', 'Beta', 'Gamma']);
  assert.ok(await evaluate(`document.getElementById(${interaction}.getAttribute('aria-controls')).querySelector('.astryx-typeahead-item') !== null`), 'default result uses TypeaheadItem');
  await waitFor(`document.getElementById('tokenizer-wrapper-state').textContent === '|false|false'`);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${live}?.textContent === 'Added Alpha'`);
  assert.equal(await evaluate(`${live}.getAttribute('aria-live')`), 'polite');
  await waitFor(`${rows(interaction)}.join(',') === 'Beta,Gamma' && document.activeElement === ${interaction}`);
  assert.equal(await evaluate(`${interaction}.getAttribute('aria-expanded')`), 'true');
  assert.equal(await evaluate(`document.getElementById(${interaction}.getAttribute('aria-activedescendant')).textContent.trim()`), 'Beta');
  assert.equal(await evaluate(`${interaction}.hasAttribute('placeholder')`), false);
  assert.ok(await evaluate(`${interaction}.closest('.astryx-tokenizer').querySelector('.astryx-token') !== null`));
  await press('Enter', 13);
  await waitFor(`${live}?.textContent === 'Added Beta'`);
  await press('Backspace', 8);
  await waitFor(`${live}?.textContent === 'Removed Beta'`);
  await evaluate(`${interaction}.closest('.astryx-tokenizer').querySelector('[aria-label="Remove Alpha"]').click()`);
  await waitFor(`${live}?.textContent === 'Removed Alpha' && ${interaction}.placeholder === 'Choose tags'`);
  await evaluate('document.getElementById("tokenizer-wrapper-close").click()');
  await waitFor(`${interaction}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${interaction}`);
  await command('open');
  await waitFor(`${interaction}.getAttribute('aria-expanded') === 'true'`);
  await command('close');
  await waitFor(`${interaction}.getAttribute('aria-expanded') === 'false'`);
  await command('open');
  await waitFor(`${interaction}.getAttribute('aria-expanded') === 'true'`);
  await command('blur');
  await waitFor(`document.activeElement !== ${interaction} && ${interaction}.getAttribute('aria-expanded') === 'false'`);
  await waitFor(`document.getElementById('tokenizer-open-reports').textContent === '[true, false, true, false, true, false]'`);

  await type(interaction, 'unmatched');
  await waitFor(`document.getElementById('tokenizer-wrapper-state').textContent === 'unmatched|false|true'`);
  await evaluate('document.getElementById("tokenizer-wrapper-close").click()');
  await waitFor(`${interaction}.getAttribute('aria-expanded') === 'false'`);

  const custom = 'document.getElementById("tokenizer-custom-render")';
  const customRoot = `${custom}.closest('.astryx-tokenizer')`;
  assert.equal(await evaluate(`${customRoot}.querySelector('[data-leading-node]').textContent`), '@');
  assert.equal(await evaluate(`${customRoot}.querySelector('[data-custom-token]').textContent`), 'Custom Alpha');
  assert.equal(await evaluate(`${customRoot}.querySelector('.astryx-token')`), null, 'custom token replaces default Token');
  await evaluate(`${custom}.focus()`);
  await waitFor(`${custom}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(rows(custom)), ['Custom result Beta', 'Custom result Gamma']);
  await press('ArrowDown', 40);
  await waitFor(`document.getElementById(${custom}.getAttribute('aria-activedescendant'))?.textContent.trim() === 'Custom result Beta'`);
  await press('Enter', 13);
  await waitFor(`document.getElementById('tokenizer-end-count').textContent === '2 selected'`);
  await evaluate(`${customRoot}.querySelector('[data-custom-token="1"]').click()`);
  await waitFor(`document.getElementById('tokenizer-end-count').textContent === '1 selected' && document.activeElement === ${custom}`);
  await evaluate('document.getElementById("tokenizer-end-action").click()');
  await waitFor(`document.getElementById('tokenizer-end-actions').textContent === '1'`);

  for (const name of ['ordinary', 'layer', 'reason']) {
    const disabled = `document.getElementById('tokenizer-disabled-${name}')`;
    await evaluate(`document.getElementById('tokenizer-before-${name}').focus()`);
    await press('Tab', 9);
    await waitFor(`document.activeElement === ${name === 'layer' ? `document.getElementById('tokenizer-after-${name}')` : disabled}`);
    assert.equal(await evaluate(`${disabled}.disabled`), name === 'layer');
    assert.equal(await evaluate(`${disabled}.readOnly`), true);
    assert.equal(await evaluate(`${disabled}.getAttribute('aria-disabled')`), 'true');
    if (name !== 'layer') {
      await send('Input.insertText', {text: 'Alpha'});
      await press('ArrowDown', 40);
      await press('Enter', 13);
      assert.equal(await evaluate(`${disabled}.value`), '');
      assert.equal(await evaluate(`${disabled}.getAttribute('aria-expanded')`), 'false');
    }
    if (name === 'reason') {
      await waitFor(`(() => { const tip = document.getElementById(${disabled}.getAttribute('aria-describedby')); return tip?.textContent === 'Permission required' && getComputedStyle(tip).visibility === 'visible' && getComputedStyle(tip).display !== 'none'; })()`);
    }
  }
  assert.equal(await evaluate('document.getElementById("tokenizer-end-actions").textContent'), '1', 'disabled controls never pick');

  const switching = 'document.getElementById("tokenizer-role-switch")';
  const popup = 'document.querySelector("[data-tokenizer-dialog]")';
  await evaluate(`${switching}.focus()`);
  await waitFor(`${switching}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`document.getElementById(${switching}.getAttribute('aria-controls')).getAttribute('role')`), 'listbox');
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${popup} && document.activeElement === ${popup}`);
  assert.equal(await evaluate(`${popup}.getAttribute('aria-label')`), 'Switch tags');
  assert.equal(await evaluate(`${switching}.getAttribute('aria-haspopup')`), 'dialog');
  for (const dismissal of ['escape', 'close', 'outside']) {
    if (dismissal !== 'escape') {
      await evaluate(`document.getElementById('tokenizer-after-reason').focus()`);
      await evaluate(`${switching}.focus()`);
      await waitFor(`${popup} && document.activeElement === ${popup}`);
    }
    if (dismissal === 'escape') await press('Escape', 27);
    else if (dismissal === 'close') await evaluate('document.getElementById("tokenizer-dialog-close").click()');
    else await evaluate(`document.getElementById('tokenizer-after-reason').dispatchEvent(new PointerEvent('pointerdown', {bubbles: true, composed: true}))`);
    await waitFor(`!${popup} && document.activeElement === ${switching} && ${switching}.getAttribute('aria-expanded') === 'false'`);
  }

  // The actual four named recipes, not just generic slot/creation fixtures.
  const named = id => `document.getElementById(${JSON.stringify(id)})`;
  const root = control => `${control}.closest('.astryx-tokenizer')`;
  const tokens = control => `[...${root(control)}.querySelectorAll('.astryx-token__label')].map(node => node.textContent)`;
  const inlineClear = named('tokenizer-clear-inline');
  assert.deepEqual(await evaluate(tokens(inlineClear)), ['Alice Johnson', 'Bob Smith']);
  await evaluate(`${root(inlineClear)}.querySelector('[aria-label="Clear all"]').focus()`);
  assert.equal(await evaluate(`document.activeElement === ${root(inlineClear)}.querySelector('[aria-label="Clear all"]')`), true);
  await press('Enter', 13);
  await waitFor(`${tokens(inlineClear)}.length === 0 && document.activeElement === ${inlineClear}`);
  assert.equal(await evaluate(`${root(inlineClear)}.querySelector('[aria-label="Clear all"]')`), null);
  assert.equal(await evaluate(`${root(named('tokenizer-clear-sheet'))}.querySelector('[aria-label="Clear all"]')`), null,
    'closed sheet has no inline Clear all; tokenizer.browser checks confirmed draft clearing and Save');

  const freeText = named('tokenizer-free-text');
  await type(freeText, 'Release');
  await waitFor(`${freeText}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(rows(freeText)), ['Create “Release”']);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${tokens(freeText)}.join(',') === 'Release' && ${freeText}.value === ''`);
  await type(freeText, 'Release');
  await waitFor(`${root(freeText)}.querySelector('[data-tokenizer-empty]')`);
  assert.deepEqual(await evaluate(rows(freeText)), [], 'selected free text is not offered for duplicate creation');

  const createSearch = named('tokenizer-create-search');
  await evaluate(`${createSearch}.focus()`);
  await waitFor(`${createSearch}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(rows(createSearch)), ['Alice Johnson', 'Bob Smith', 'Charlie Brown', 'Diana Prince', 'Eve Williams']);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${tokens(createSearch)}.join(',') === 'Alice Johnson'`);
  await type(createSearch, 'New Member');
  await waitFor(`${rows(createSearch)}.join(',') === 'Create “New Member”'`);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${tokens(createSearch)}.join(',') === 'Alice Johnson,New Member' && ${createSearch}.value === ''`);
  await type(createSearch, 'Bob');
  await waitFor(`${rows(createSearch)}.length === 2`);
  assert.deepEqual(await evaluate(rows(createSearch)), ['Bob Smith', 'Create “Bob”']);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${tokens(createSearch)}.join(',') === 'Alice Johnson,New Member,Bob Smith'`);

  const actionInput = named('tokenizer-inline-action');
  const apply = `${root(actionInput)}.querySelector('.astryx-tokenizer__end button')`;
  assert.equal(await evaluate(`${apply}.textContent.trim()`), 'Apply');
  await evaluate(`${apply}.focus()`);
  await press('Enter', 13);
  await waitFor(`${text('tokenizer-applied')} === 'Applied 2 team members'`);
  assert.deepEqual(await evaluate(tokens(actionInput)), ['Alice Johnson', 'Charlie Brown'], 'Apply does not mutate selection');
  await evaluate(`${root(actionInput)}.querySelector('[aria-label="Remove Alice Johnson"]').click()`);
  await evaluate(`${apply}.focus()`);
  await press('Enter', 13);
  await waitFor(`${text('tokenizer-applied')} === 'Applied 1 team members'`);
  assert.deepEqual(await evaluate(tokens(actionInput)), ['Charlie Brown']);
  await type(actionInput, 'Frank');
  await waitFor(`${rows(actionInput)}.join(',') === 'Frank Miller'`);

  const iconInput = named('tokenizer-search-icon');
  const hint = `${root(iconInput)}.querySelector('.astryx-tokenizer__start svg')`;
  assert.equal(await evaluate(`${hint}.getAttribute('aria-hidden')`), 'true');
  assert.equal(await evaluate(`${iconInput}.labels[0].textContent.trim()`), 'Team Members');
  await evaluate(`window.tokenizerNamedHint = ${hint}`);
  await type(iconInput, 'Bob');
  await waitFor(`${rows(iconInput)}.join(',') === 'Bob Smith'`);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${tokens(iconInput)}.join(',') === 'Alice Johnson,Charlie Brown,Bob Smith'`);
  assert.equal(await evaluate(`${hint} === window.tokenizerNamedHint`), true, 'decorative search hint survives selection');

  // Named Max Entries recipe: reaching the cap removes the input, not the tokens;
  // removing a selection brings it back and allows another addition.
  const capped = named('tokenizer-top-skills');
  await evaluate(`window.tokenizerCapRoot = ${root(capped)}`);
  const capRoot = 'window.tokenizerCapRoot';
  const capTokens = `[...${capRoot}.querySelectorAll('.astryx-token__label')].map(node => node.textContent)`;
  assert.deepEqual(await evaluate(capTokens), ['React', 'TypeScript']);
  assert.equal(await evaluate(text('tokenizer-skills-remaining')), 'Limited to 3 selections — 1 remaining');
  await type(capped, 'Graph');
  await waitFor(`${rows(capped)}.join(',') === 'GraphQL'`);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`!${capped} && ${capTokens}.length === 3`);
  assert.deepEqual(await evaluate(capTokens), ['React', 'TypeScript', 'GraphQL']);
  assert.equal(await evaluate(`${capRoot}.querySelector('[role=combobox]')`), null);
  assert.equal(await evaluate(`${capRoot}.querySelector('[role=listbox]')`), null);
  assert.equal(await evaluate(text('tokenizer-skills-remaining')), 'Limited to 3 selections — 0 remaining');
  await evaluate(`${capRoot}.querySelector('[aria-label="Remove TypeScript"]').click()`);
  await waitFor(`${capped} && ${capTokens}.join(',') === 'React,GraphQL'`);
  assert.equal(await evaluate(text('tokenizer-skills-remaining')), 'Limited to 3 selections — 1 remaining');
  await type(capped, 'Rust');
  await waitFor(`${rows(capped)}.join(',') === 'Rust'`);
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`!${capped} && ${capTokens}.join(',') === 'React,GraphQL,Rust'`);

  const labeled = label => `([...document.querySelectorAll('#tokenizer-examples label')].find(node => node.textContent.trim().startsWith(${JSON.stringify(label)}))).control`;
  const people = ['Alice Johnson', 'Bob Smith', 'Charlie Brown', 'Diana Prince', 'Eve Williams', 'Frank Miller'];
  for (const [label, mode] of [['Inline Overflow', 'inline'], ['Layer Overflow', 'layer']]) {
    const control = labeled(label);
    const fieldRoot = root(control);
    const entry = `${fieldRoot}.querySelector('.astryx-tokenizer__entry')`;
    const indicator = `${fieldRoot}.querySelector('.astryx-tokenizer__overflow')`;
    const following = `${fieldRoot}.closest('.astryx-field').nextElementSibling`;
    const followingY = `${following}.getBoundingClientRect().top + scrollY`;
    await evaluate('document.getElementById("tokenizer-mount-autofocus").focus()');
    await waitFor(`${indicator} && !${indicator}.hidden && ${fieldRoot}.querySelector('[data-overflow-hidden]')`);
    assert.deepEqual(await evaluate(tokens(control)), people);
    assert.equal(await evaluate(`${fieldRoot}.dataset.overflow`), mode);
    const hiddenCount = await evaluate(`[...${fieldRoot}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display === 'none').length`);
    assert.ok(hiddenCount > 0);
    assert.equal(await evaluate(`${indicator}.textContent`), `+ ${hiddenCount} more`);
    const rest = await evaluate(`({height: ${entry}.getBoundingClientRect().height, y: ${followingY}})`);
    await evaluate(`${control}.focus()`);
    await waitFor(`${entry}.getBoundingClientRect().height > ${rest.height} + 10`);
    assert.equal(await evaluate(`[...${fieldRoot}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display !== 'none').length`), 6);
    assert.equal(await evaluate(`getComputedStyle(${indicator}).display`), 'none');
    if (mode === 'inline') assert.ok(await evaluate(`${followingY} > ${rest.y} + 10`));
    else assert.ok(Math.abs(await evaluate(followingY) - rest.y) < 1);
    await evaluate('document.getElementById("tokenizer-mount-autofocus").focus()');
    await waitFor(`Math.abs(${entry}.getBoundingClientRect().height - ${rest.height}) < 1`);
    assert.ok(Math.abs(await evaluate(followingY) - rest.y) < 1);
  }

  const disabledState = labeled('Disabled field');
  assert.deepEqual(await evaluate(tokens(disabledState)), ['Alice Johnson', 'Charlie Brown']);
  assert.equal(await evaluate(`${disabledState}.getAttribute('aria-disabled')`), 'true');
  assert.equal(await evaluate(`${disabledState}.readOnly`), true);
  assert.equal(await evaluate(`${root(disabledState)}.querySelector('[aria-label^="Remove "]')`), null);
  await type(disabledState, 'Bob');
  await press('ArrowDown', 40);
  await press('Enter', 13);
  assert.equal(await evaluate(`${disabledState}.value`), '');
  assert.equal(await evaluate(`${disabledState}.getAttribute('aria-expanded')`), 'false');
  assert.deepEqual(await evaluate(tokens(disabledState)), ['Alice Johnson', 'Charlie Brown']);
  for (const [label, severity, message, initial] of [
    ['Error message', 'error', 'At least one reviewer is required', []],
    ['Warning message', 'warning', 'Consider adding at least 2 approvers', ['Alice Johnson']],
    ['Success message', 'success', 'All required reviewers added', ['Bob Smith', 'Diana Prince']],
  ]) {
    const control = labeled(label);
    assert.deepEqual(await evaluate(tokens(control)), initial);
    assert.equal(await evaluate(`${root(control)}.dataset.status`), severity);
    assert.equal(await evaluate(`${control}.getAttribute('aria-invalid')`), severity === 'error' ? 'true' : null);
    assert.equal(await evaluate(`${control}.getAttribute('aria-required')`), severity === 'error' ? 'true' : null);
    assert.ok(await evaluate(`${control}.getAttribute('aria-describedby').split(' ').some(id => document.getElementById(id)?.textContent === ${JSON.stringify(message)})`));
    await type(control, 'Eve');
    await waitFor(`${rows(control)}.join(',') === 'Eve Williams'`);
    await press('ArrowDown', 40);
    await press('Enter', 13);
    await waitFor(`${tokens(control)}.includes('Eve Williams')`);
    assert.deepEqual(await evaluate(tokens(control)), [...initial, 'Eve Williams'], 'validation states remain editable');
    await evaluate(`${root(control)}.querySelector('[aria-label="Remove Eve Williams"]').click()`);
    await waitFor(`${tokens(control)}.length === ${initial.length}`);
    assert.deepEqual(await evaluate(tokens(control)), initial);
  }

  await evaluate('document.getElementById("tokenizer-mount-autofocus").click()');
  await waitFor('document.activeElement === document.getElementById("tokenizer-autofocus")');
  assert.deepEqual(exceptions, []);
  console.log('Tokenizer closure: controlled edits, layout, presentation, search contracts, named Clear/Creatable/End Content/Icon/Max Entries/Overflow/States recipes, and autofocus passed');
});
