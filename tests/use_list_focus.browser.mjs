import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const moduleSource = await readFile(new URL('../src/hooks/list_focus_dom.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${moduleSource.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {ListFocusController} = await import(${JSON.stringify(moduleUrl)});
    window.roots = new Map();
    window.el = id => document.getElementById(id);
    window.fixture = html => {
      for (const controller of roots.values()) controller.disconnect();
      roots.clear();
      document.body.innerHTML = html;
    };
    window.attach = (id, {
      orientation = 'vertical', wrap = true, homeEnd = true, paging = false,
      caret = false, items = '[role="menuitem"]', boundary, roving = false, escape,
    } = {}) => {
      const root = el(id);
      const controller = new ListFocusController(root);
      controller.setNavigation(orientation, wrap, homeEnd, paging, caret);
      controller.setItems(items, boundary, roving);
      roots.set(id, controller);
      root.onkeydown = event => {
        if (controller.handleKeyDown(event, !!escape) && event.key === 'Escape') escape();
      };
      root.addEventListener('focusin', () => controller.handleFocus());
      return controller;
    };
    window.active = () => document.activeElement.id;
    window.key = (value, target = document.activeElement, modifiers = {}) =>
      !target.dispatchEvent(new KeyboardEvent('keydown', {
        key: value, bubbles: true, cancelable: true, ...modifiers,
      }));
    window.tabs = (id, selector = 'button') =>
      [...el(id).querySelectorAll(selector)].map(item => item.getAttribute('tabindex'));
  })()`);
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };
  const checkKey = async (key, expected, consumed = true) => {
    assert.deepEqual(await evaluate(`[key(${JSON.stringify(key)}), active()]`), [consumed, expected], key);
  };

  // Default vertical navigation, skipping disabled targets; tab stops belong to the caller.
  await evaluate(`fixture('<div id="menu"><button id="a" role="menuitem" tabindex="-1">A</button>' +
    '<button id="b" role="menuitem" aria-disabled="true">B</button><button id="c" role="menuitem">C</button></div>');
    attach('menu'); el('a').focus()`);
  await checkKey('ArrowRight', 'a', false);
  await checkKey('PageDown', 'a', false);
  await checkKey('PageUp', 'a', false);
  await checkKey('ArrowDown', 'c');
  await checkKey('ArrowDown', 'a');
  await checkKey('ArrowUp', 'c');
  await checkKey('Home', 'a');
  await checkKey('End', 'c');
  assert.deepEqual(await evaluate(`tabs('menu')`), ['-1', null, null]);
  assert.deepEqual(await evaluate(`(() => {
    const menu = roots.get('menu');
    menu.focusItem(-12); const low = active();
    menu.focusItem(100); const high = active();
    menu.focusItem(1); const indexed = active();
    return [low, high, indexed, menu.focusFirst(), active(), menu.focusLast(), active()];
  })()`), ['a', 'c', 'b', true, 'a', true, 'c']);

  await evaluate(`el('menu').dir = 'rtl';
    roots.get('menu').setNavigation('horizontal', false, false, false, false)`);
  await checkKey('ArrowUp', 'c', false);
  await checkKey('Home', 'c', false);
  await checkKey('End', 'c', false);
  await checkKey('ArrowLeft', 'c');
  await checkKey('ArrowRight', 'a');
  await checkKey('ArrowRight', 'a');
  assert.equal(await evaluate(`key('ArrowLeft', el('a'), {ctrlKey: true})`), false);
  await evaluate(`roots.get('menu').setNavigation('both', true, true, false, false)`);
  await checkKey('ArrowLeft', 'c');
  await checkKey('ArrowRight', 'a');
  await checkKey('ArrowDown', 'c');
  await checkKey('ArrowUp', 'a');

  // Closure 01/02: every orientation in both directions, including both non-wrapping edges.
  for (const direction of ['ltr', 'rtl']) {
    for (const orientation of ['horizontal', 'vertical', 'both']) {
      await evaluate(`fixture('<div id="matrix" dir="${direction}">' +
        '<button role="menuitem" disabled>Disabled first</button><button role="menuitem" id="m1">First</button>' +
        '<button role="menuitem" aria-disabled="true">Disabled middle</button><button role="menuitem" id="m2">Last</button>' +
        '<button role="menuitem" disabled>Disabled last</button></div>');
        attach('matrix', {orientation: '${orientation}', wrap: false}); el('m1').focus()`);
      const forward = direction === 'rtl' ? 'ArrowLeft' : 'ArrowRight';
      const backward = direction === 'rtl' ? 'ArrowRight' : 'ArrowLeft';
      const pairs = orientation === 'horizontal' ? [[forward, backward]] :
        orientation === 'vertical' ? [['ArrowDown', 'ArrowUp']] :
          [[forward, backward], ['ArrowDown', 'ArrowUp']];
      for (const [next, previous] of pairs) {
        await checkKey(previous, 'm1');
        await checkKey(next, 'm2');
        await checkKey(next, 'm2');
        await checkKey(previous, 'm1');
      }
      const ignored = orientation === 'horizontal' ? ['ArrowDown', 'ArrowUp'] :
        orientation === 'vertical' ? ['ArrowLeft', 'ArrowRight'] : [];
      for (const key of ignored) await checkKey(key, 'm1', false);
      await checkKey('End', 'm2');
      await checkKey('Home', 'm1');
      await evaluate(`roots.get('matrix').setNavigation('${orientation}', true, false, false, false)`);
      await checkKey('End', 'm1', false);
      await evaluate(`el('m2').focus()`);
      await checkKey('Home', 'm2', false);
      for (const [next, previous] of pairs) {
        await checkKey(next, 'm1');
        await checkKey(previous, 'm2');
      }
    }
  }

  // Closure 04: roving=false must not write tabindex, even after dynamic changes or focus helpers.
  await evaluate(`fixture('<div id="unmanaged"><button id="u1" tabindex="7">One</button>' +
    '<button id="u2" tabindex="-1">Two</button><button id="u3">Three</button></div>');
    attach('unmanaged', {items: 'button'});
    window.tabWrites = [];
    window.tabObserver = new MutationObserver(records => tabWrites.push(...records.map(r => r.target.id)));
    tabObserver.observe(el('unmanaged'), {subtree: true, attributes: true, attributeFilter: ['tabindex']});
    el('u1').focus(); key('ArrowDown'); key('End'); key('Home');
    roots.get('unmanaged').focusItem(2); roots.get('unmanaged').focusFirst(); roots.get('unmanaged').focusLast();
    el('u1').disabled = true; el('u2').setAttribute('aria-disabled', 'true');
    el('unmanaged').insertAdjacentHTML('beforeend', '<button id="u4" tabindex="4">Four</button>');
    el('u3').remove()`);
  assert.deepEqual(await evaluate(`tabs('unmanaged')`), ['7', '-1', '4']);
  assert.deepEqual(await evaluate(`tabWrites`), [], 'roving=false never writes tabindex');
  await evaluate(`tabObserver.disconnect()`);

  // Only the nearest menu level owns its items and bubbled consumer keys.
  assert.deepEqual(await evaluate(`(() => {
    fixture('<div id="layer"><div id="outer" role="menu"><button role="menuitem" id="first">First</button>' +
      '<div id="inner" role="menu"><button role="menuitem" id="nested">Nested</button></div>' +
      '<div inert><button role="menuitem">Inert</button></div><button role="menuitem" hidden>Hidden</button>' +
      '<button role="menuitem" id="last"><span id="label">Last</span></button></div></div>');
    const outer = attach('outer', {boundary: '[role="menu"]'});
    let n = 0;
    const inner = attach('inner', {boundary: '[role="menu"]', escape: () => ++n});
    const hostSaw = [];
    el('layer').addEventListener('keydown', event => {
      if (event.key === 'Escape') hostSaw.push(event.defaultPrevented);
    });
    const consumer = [];
    for (const [id, controller] of [['outer', outer], ['inner', inner]]) {
      el(id).addEventListener('keydown', event => {
        if (['Enter', ' ', 'l'].includes(event.key) && controller.ownsEvent(event)) consumer.push(id + ':' + event.key);
      });
    }
    el('first').focus(); key('ArrowDown'); const fromFirst = active();
    el('nested').focus(); key('ArrowDown'); const fromNested = active();
    key('Enter'); key(' '); key('l'); key('l', el('label'));
    key('Escape'); key('Escape', el('first'));
    const outerIds = outer.getItems().map(item => item.id);
    outer.setItems('[role="menuitem"]', '[', false);
    return [fromFirst, fromNested, consumer, hostSaw, n, inner.getItems().map(item => item.id),
      outerIds, outer.getItems().length, key('ArrowDown', el('first'))];
  })()`), [
    'last', 'nested', ['inner:Enter', 'inner: ', 'inner:l', 'outer:l'], [true, false], 1,
    ['nested'], ['first', 'last'], 0, false,
  ]);

  // Closure 09: imperative results reflect actual focus, not just a matching selector.
  async function imperative_focus_and_live_own_level_order() {
    assert.deepEqual(await evaluate(`(() => {
      fixture('<button id="outside">Outside</button><div id="api" role="menu">' +
        '<span role="menuitem" id="unfocusable">No tabindex</span>' +
        '<button role="menuitem" id="disabled-first" disabled>Disabled</button>' +
        '<button role="menuitem" id="enabled-first">First</button>' +
        '<div role="menu" id="api-inner"><button role="menuitem" id="excluded">Nested</button></div>' +
        '<button role="menuitem" id="aria-disabled" aria-disabled="true">Unavailable</button>' +
        '<button role="menuitem" id="enabled-last">Last</button>' +
        '<button role="menuitem" id="disabled-last" disabled>Disabled</button></div>');
      const api = attach('api', {boundary: '[role="menu"]'});
      el('outside').focus();
      api.focusItem(-2147483648); const low = active();
      api.focusItem(2147483647); const high = active();
      api.focusItem(3); const indexed = active();
      const first = [api.focusFirst(), active()];
      const last = [api.focusLast(), active()];
      const before = api.getItems().map(item => item.id);
      el('api').prepend(el('enabled-last'));
      const after = api.getItems().map(item => item.id);
      api.focusItem(0); const reordered = active();
      el('enabled-first').disabled = true; el('enabled-last').disabled = true;
      el('outside').focus();
      const failed = [api.focusFirst(), api.focusLast(), active()];
      el('api').replaceChildren();
      api.focusItem(-1); api.focusItem(100);
      return {low, high, indexed, first, last, before, after, reordered, failed,
        empty: [api.getItems().length, api.focusFirst(), api.focusLast(), active()]};
    })()`), {
      low: 'outside', high: 'outside', indexed: 'aria-disabled',
      first: [true, 'enabled-first'], last: [true, 'enabled-last'],
      before: ['unfocusable', 'disabled-first', 'enabled-first', 'aria-disabled', 'enabled-last', 'disabled-last'],
      after: ['enabled-last', 'unfocusable', 'disabled-first', 'enabled-first', 'aria-disabled', 'disabled-last'],
      reordered: 'enabled-last', failed: [false, false, 'outside'], empty: [0, false, false, 'outside'],
    }, 'focusItem clamps without skipping; edge helpers report actual enabled focus; getItems follows live own-level DOM order');
  }
  await imperative_focus_and_live_own_level_order();

  // Closure 10: the hook moves focus; each pattern's consumer retains selection/activation.
  async function composite_patterns_preserve_consumer_state() {
    for (const pattern of [
      {role: 'menu', itemRole: 'menuitem', orientation: 'vertical', roving: false, next: 'ArrowDown', state: 'aria-disabled'},
      {role: 'toolbar', itemRole: 'button', orientation: 'horizontal', roving: true, next: 'ArrowRight', state: 'aria-pressed'},
      {role: 'tablist', itemRole: 'tab', orientation: 'horizontal', roving: true, next: 'ArrowRight', state: 'aria-selected'},
      {role: 'listbox', itemRole: 'option', orientation: 'vertical', roving: true, next: 'ArrowDown', state: 'aria-selected'},
      {role: 'group', itemRole: 'button', orientation: 'both', roving: true, next: 'ArrowDown', state: 'aria-pressed'},
    ]) {
      await evaluate(`fixture('<div id="pattern" role="${pattern.role}">' +
        '<button id="choice1" role="${pattern.itemRole}" ${pattern.state}="true">One</button>' +
        '<button id="choice2" role="${pattern.itemRole}" ${pattern.state}="false">Two</button></div>');
        attach('pattern', {items: 'button', orientation: '${pattern.orientation}', roving: ${pattern.roving}});
        window.activations = 0; el('pattern').onclick = () => ++activations;
        el('choice1').focus()`);
      // Menu's aria-disabled first item remains programmatically focusable; navigation skips it.
      await checkKey(pattern.next, 'choice2');
      assert.deepEqual(await evaluate(`[el('choice1').getAttribute('${pattern.state}'),
        el('choice2').getAttribute('${pattern.state}'), activations]`), ['true', 'false', 0], pattern.role);
      assert.deepEqual(await evaluate(`tabs('pattern')`), pattern.roving ? ['-1', '0'] : [null, null], pattern.role);
    }
    await evaluate(`fixture('<div id="editor-toolbar" role="toolbar">' +
      '<button id="editor-before">Before</button><input id="inline-editor" value="Draft">' +
      '<button id="editor-after">After</button></div>');
      attach('editor-toolbar', {items: 'button,input', orientation: 'horizontal', roving: true, caret: true});
      el('editor-before').focus()`);
    await checkKey('ArrowRight', 'inline-editor');
    await evaluate(`el('inline-editor').setSelectionRange(2, 2)`);
    await checkKey('ArrowRight', 'inline-editor', false);
    // Include the input: the editor, not either button, owns the sole tab stop.
    assert.deepEqual(await evaluate(`tabs('editor-toolbar', 'button,input')`), ['-1', '0', '-1']);
    await evaluate(`el('inline-editor').setSelectionRange(5, 5)`);
    await checkKey('ArrowRight', 'editor-after');
    assert.deepEqual(await evaluate(`tabs('editor-toolbar', 'button,input')`), ['-1', '-1', '0']);
  }
  await composite_patterns_preserve_consumer_state();

  // Real layout: a bordered 100px viewport contains three full 30px rows and one partial row.
  await evaluate(`fixture('<div id="page" role="listbox" style="height:100px;overflow:auto;border:3px solid;width:180px;scroll-behavior:smooth">' +
    Array.from({length: 10}, (_, i) => '<button role="option" id="p' + (i+1) + '" ' +
      (i === 2 || i === 9 ? 'disabled' : '') + ' style="display:block;height:30px;width:100%">' + i + '</button>').join('') + '</div>');
    attach('page', {items: '[role=option]', paging: true, homeEnd: false}); el('p1').focus()`);
  await checkKey('PageDown', 'p2');
  assert.equal(await evaluate(`el('page').scrollTop`), 0);
  await checkKey('PageDown', 'p6');
  assert.equal(await evaluate(`el('page').scrollTop`), 100);
  await checkKey('PageUp', 'p5');
  assert.equal(await evaluate(`el('page').scrollTop`), 100, 'PageUp first reaches the visible enabled edge');
  await checkKey('PageUp', 'p1');
  assert.equal(await evaluate(`el('page').scrollTop`), 0, 'PageUp then moves one viewport');
  await checkKey('PageUp', 'p1');
  await checkKey('PageDown', 'p2');
  await checkKey('PageDown', 'p6');
  await checkKey('PageDown', 'p9');
  await checkKey('PageDown', 'p9');
  await evaluate(`el('page').style.height = 'auto'`);
  await checkKey('PageUp', 'p1');
  await checkKey('PageDown', 'p9');

  // Single tab stop, programmatic focus, dynamic mutation repair and cleanup.
  await evaluate(`fixture('<button id="before">Before</button><div id="roving">' +
    '<button id="a">A</button><button id="b" tabindex="0">B</button><button id="c">C</button></div>' +
    '<button id="after">After</button>'); attach('roving', {items: 'button', roving: true}); el('before').focus()`);
  assert.deepEqual(await evaluate(`tabs('roving')`), ['-1', '0', '-1']);
  await press('Tab', 9);
  assert.equal(await evaluate(`active()`), 'b');
  await press('Tab', 9);
  assert.equal(await evaluate(`active()`), 'after');
  await evaluate(`el('c').focus()`);
  assert.deepEqual(await evaluate(`tabs('roving')`), ['-1', '-1', '0']);
  await evaluate(`el('c').setAttribute('aria-disabled', 'true'); el('a').disabled = true`);
  await waitFor(`tabs('roving').join() === '-1,0,-1'`);
  await evaluate(`window.removed = el('b'); removed.remove()`);
  await waitFor(`tabs('roving').join() === '-1,-1' && removed.getAttribute('tabindex') === '0'`);
  assert.deepEqual(await evaluate(`[roots.get('roving').focusFirst(), roots.get('roving').focusLast()]`), [false, false]);
  await evaluate(`el('roving').insertAdjacentHTML('beforeend', '<button id="fresh">Fresh</button>')`);
  await waitFor(`el('fresh').getAttribute('tabindex') === '0'`);
  // Re-enabling an earlier target keeps the existing stop; removing it promotes the repaired target.
  await evaluate(`el('a').disabled = false; el('c').removeAttribute('aria-disabled')`);
  await waitFor(`tabs('roving').join() === '-1,-1,0'`);
  await evaluate(`el('fresh').focus()`);
  await checkKey('ArrowUp', 'c');
  assert.deepEqual(await evaluate(`tabs('roving')`), ['-1', '0', '-1']);
  await evaluate(`el('c').remove()`);
  await waitFor(`tabs('roving').join() === '0,-1'`);
  await evaluate(`el('a').focus()`);
  await checkKey('ArrowDown', 'fresh');
  assert.deepEqual(await evaluate(`tabs('roving')`), ['-1', '0']);
  await evaluate(`roots.get('roving').disconnect(); el('a').disabled = false`);
  assert.deepEqual(await evaluate(`tabs('roving')`), [null, null]);

  // Real native caret behavior, including a selection, direction and an empty editor.
  await evaluate(`fixture('<div id="editors"><button id="previous">Previous</button>' +
    '<input id="input" value="abcd"><textarea id="textarea">abc&#10;d</textarea>' +
    '<div contenteditable="true" id="editable"></div><button id="next">Next</button></div>');
    attach('editors', {items: 'button, input, textarea, [contenteditable]', orientation: 'both', caret: true, roving: true});
    el('input').focus(); el('input').setSelectionRange(1, 1)`);
  await press('ArrowRight', 39);
  assert.deepEqual(await evaluate(`[active(), el('input').selectionStart]`), ['input', 2]);
  await evaluate(`el('input').setSelectionRange(0, 4)`);
  await checkKey('ArrowRight', 'input', false);
  assert.deepEqual(await evaluate(`[el('input').selectionStart, el('input').selectionEnd]`), [0, 4]);
  await evaluate(`el('input').setSelectionRange(4, 4)`);
  await checkKey('ArrowRight', 'textarea');
  await evaluate(`el('textarea').setSelectionRange(1, 1)`);
  await checkKey('ArrowDown', 'textarea', false);
  await evaluate(`el('textarea').setSelectionRange(5, 5)`);
  await checkKey('ArrowDown', 'editable');
  await checkKey('ArrowDown', 'editable', false);
  await evaluate(`el('editable').innerHTML = '<span id="editor-child">Draft</span>'`);
  assert.equal(await evaluate(`key('ArrowRight', el('editor-child'))`), false);
  await evaluate(`el('editors').dir = 'rtl'; el('input').focus(); el('input').setSelectionRange(4, 4)`);
  await checkKey('ArrowLeft', 'textarea');
  await evaluate(`roots.get('editors').setNavigation('both', true, true, false, false);
    el('input').focus(); el('input').setSelectionRange(1, 1)`);
  await checkKey('ArrowLeft', 'textarea');

  // Closure 05: both editor kinds retain every interior caret/selection, and only
  // release navigation at the boundary in the requested direction.
  for (const tag of ['input', 'textarea']) {
    for (const direction of ['ltr', 'rtl']) {
      await evaluate(`fixture('<div id="caret-matrix" dir="${direction}"><button id="caret-before">Before</button>' +
        '${tag === 'input' ? '<input id="caret-editor" value="abcd">' : '<textarea id="caret-editor">ab&#10;d</textarea>'}' +
        '<button id="caret-after">After</button></div>');
        attach('caret-matrix', {items: 'button,input,textarea', orientation: 'both', caret: true});
        el('caret-editor').focus()`);
      for (const [keyName, boundary, destination] of [
        ['ArrowLeft', direction === 'rtl' ? 4 : 0, direction === 'rtl' ? 'caret-after' : 'caret-before'],
        ['ArrowRight', direction === 'rtl' ? 0 : 4, direction === 'rtl' ? 'caret-before' : 'caret-after'],
        ['ArrowUp', 0, 'caret-before'],
        ['ArrowDown', 4, 'caret-after'],
      ]) {
        await evaluate(`el('caret-editor').focus(); el('caret-editor').setSelectionRange(2, 2)`);
        await checkKey(keyName, 'caret-editor', false);
        assert.deepEqual(await evaluate(`[el('caret-editor').selectionStart, el('caret-editor').selectionEnd]`),
          [2, 2], `${tag}/${direction}/${keyName}: interior synthetic event preserves caret`);
        await evaluate(`el('caret-editor').setSelectionRange(0, 4, 'backward')`);
        await checkKey(keyName, 'caret-editor', false);
        assert.deepEqual(await evaluate(`[el('caret-editor').selectionStart, el('caret-editor').selectionEnd,
          el('caret-editor').selectionDirection]`), [0, 4, 'backward'],
          `${tag}/${direction}/${keyName}: preserves noncollapsed selection`);
        await evaluate(`el('caret-editor').setSelectionRange(${boundary}, ${boundary})`);
        assert.equal(await evaluate(`key('${keyName}', el('caret-editor'), {shiftKey: true})`), false,
          `${tag}/${direction}/${keyName}: Shift selection is not consumed at boundary`);
        await checkKey(keyName, destination);
      }
    }
  }

  // No arrow is taken from rich text, including an empty editor or a child target.
  for (const content of ['', '<span id="rich-child">Draft</span>']) {
    await evaluate(`fixture('<div id="rich"><button id="rich-before">Before</button>' +
      '<div id="rich-editor" contenteditable="true">${content}</div><button>After</button></div>');
      attach('rich', {items: 'button,[contenteditable]', orientation: 'both', caret: true});
      el('rich-editor').focus()`);
    for (const arrow of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']) {
      await checkKey(arrow, 'rich-editor', false);
      if (content) assert.equal(await evaluate(`key('${arrow}', el('rich-child'))`), false);
    }
  }

  // Omitted caret guard is false: an interior caret does not stop list navigation.
  await evaluate(`fixture('<div id="unguarded"><input id="unguarded-input" value="abcd">' +
    '<textarea id="unguarded-textarea">abcd</textarea><button id="unguarded-after">After</button></div>');
    attach('unguarded', {items: 'input,textarea,button'});
    el('unguarded-input').focus(); el('unguarded-input').setSelectionRange(2, 2)`);
  await checkKey('ArrowDown', 'unguarded-textarea');
  await evaluate(`el('unguarded-textarea').setSelectionRange(1, 3)`);
  await checkKey('ArrowDown', 'unguarded-after');

  // Boundary is optional: without it, the default selector includes nested menuitems,
  // but excludes ordinary buttons. With it, the two attached levels navigate separately.
  await evaluate(`fixture('<div id="scope-outer" role="menu"><button id="scope-first" role="menuitem">First</button>' +
    '<button id="scope-ignored">Not a menuitem</button><div id="scope-inner" role="menu">' +
    '<button id="scope-one" role="menuitem">One</button><button id="scope-two" role="menuitem">Two</button></div>' +
    '<button id="scope-last" role="menuitem">Last</button></div>'); attach('scope-outer'); el('scope-first').focus()`);
  assert.deepEqual(await evaluate(`roots.get('scope-outer').getItems().map(item => item.id)`),
    ['scope-first', 'scope-one', 'scope-two', 'scope-last']);
  await checkKey('ArrowDown', 'scope-one');
  await evaluate(`attach('scope-outer', {boundary: '[role="menu"]'});
    attach('scope-inner', {boundary: '[role="menu"]'}); el('scope-first').focus()`);
  await checkKey('ArrowDown', 'scope-last');
  await evaluate(`el('scope-one').focus()`);
  await checkKey('ArrowDown', 'scope-two');
  await checkKey('ArrowDown', 'scope-one');

  // A real enclosing dismissal handler acts only when Escape was left unconsumed.
  assert.deepEqual(await evaluate(`(() => {
    fixture('<div id="escape-layer"><div id="escape-list"><button id="escape-item" role="menuitem">Item</button></div></div>');
    let callbacks = 0, dismissals = 0;
    el('escape-layer').addEventListener('keydown', event => {
      if (event.key === 'Escape' && !event.defaultPrevented) ++dismissals;
    });
    attach('escape-list', {escape: () => ++callbacks}); el('escape-item').focus();
    const consumed = key('Escape');
    const handled = [callbacks, dismissals, active()];
    attach('escape-list');
    const passed = key('Escape');
    return [consumed, handled, passed, callbacks, dismissals, active()];
  })()`), [true, [1, 0, 'escape-item'], false, 1, 1, 'escape-item']);

  // Attached focusin synchronizes roving immediately, without waiting for an observer.
  // The same handler on an unmanaged list must be a synchronous no-op.
  for (const roving of [false, true]) {
    assert.deepEqual(await evaluate(`(() => {
      fixture('<div id="focus-binding"><button id="focus-one" tabindex="0">One</button>' +
        '<button id="focus-two" tabindex="-1">Two</button></div>');
      attach('focus-binding', {items: 'button', roving: ${roving}});
      el('focus-two').focus();
      return [active(), tabs('focus-binding')];
    })()`), ['focus-two', roving ? ['-1', '0'] : ['0', '-1']]);
  }

  // When wired into the shared showcase, also exercise the Rust/Dioxus event bridge.
  if (process.env.USE_LIST_FOCUS_SHOWCASE_URL) {
    await send('Page.navigate', {url: process.env.USE_LIST_FOCUS_SHOWCASE_URL});
    await waitFor(`document.getElementById('list-focus-search')?.getAttribute('tabindex') === '-1'`);
    await evaluate(`document.getElementById('list-focus-menu-trigger').click()`);
    await waitFor(`document.activeElement.id === 'list-focus-rename'`);
    await press('ArrowDown', 40);
    await waitFor(`document.activeElement.id === 'list-focus-export'`);
    await press('Escape', 27);
    await waitFor(`document.activeElement.id === 'list-focus-menu-trigger' && document.getElementById('list-focus-menu').hidden`);
    await evaluate(`document.getElementById('list-focus-search').focus()`);
    await waitFor(`document.getElementById('list-focus-search').tabIndex === 0`);
  }
  assert.deepEqual(exceptions, []);
  console.log('useListFocus: key ownership, focus targeting, paging geometry, tab stops and caret behavior');
});
