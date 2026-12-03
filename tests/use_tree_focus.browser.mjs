import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = path => readFile(new URL(`../src/${path}`, import.meta.url), 'utf8');
const typeahead = (await Promise.all([
  source('utils/typeahead_match.js'), source('hooks/use_tree_focus.js'),
])).join('\n');
const controller = await source('hooks/use_tree_focus/dom.js');
const moduleUrl = `data:text/javascript;base64,${Buffer.from(controller).toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {createTreeFocus} = await import(${JSON.stringify(moduleUrl)});
    window.el = id => document.getElementById(id);
    window.active = () => document.activeElement.id;
    window.key = (key, target = document.activeElement, init = {}) => !target.dispatchEvent(
      new KeyboardEvent('keydown', {key, bubbles: true, cancelable: true, ...init}));
    window.tabs = () => [...el('tree').querySelectorAll('[role="treeitem"]')]
      .map(item => item.getAttribute('tabindex'));
    window.fixture = (html, {selector, roving, typeahead, disabled, level, activate, toggle} = {}) => {
      window.dom?.disconnect();
      document.body.innerHTML = html;
      window.changes = [];
      const tree = el('tree');
      window.dom = createTreeFocus(tree, ${JSON.stringify(typeahead)});
      dom.setCallbacks(disabled, level, toggle, activate, id => changes.push(id ?? null));
      dom.configure(selector, roving, typeahead);
      tree.addEventListener('keydown', event => dom.handleKeyDown(event));
      tree.addEventListener('focusin', () => dom.handleFocus());
    };
  })()`);
  const checkKey = async (key, id, consumed = true) => {
    assert.deepEqual(await evaluate(`[key(${JSON.stringify(key)}), active()]`), [consumed, id], key);
  };
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };

  // Flat DOM order within a tree, native visibility, and default disabled/level checks.
  await evaluate(`fixture(\`
    <ul id="tree" role="tree">
      <li role="treeitem" id="before" tabindex="-1" data-tree-disabled="false">Disabled</li>
      <li role="treeitem" id="branch" tabindex="0" data-tree-id="p" aria-expanded="false">Parent
        <ul role="group" id="group" hidden>
          <li role="treeitem" id="disabled" tabindex="-1" aria-level="2" aria-disabled="true">Disabled child</li>
          <li role="treeitem" id="child" tabindex="-1" aria-level="2" data-tree-id="c">Child</li>
        </ul>
      </li>
      <li role="treeitem" id="css-hidden" style="display:none" tabindex="-1">Hidden</li>
      <li role="treeitem" id="leaf" tabindex="0">Leaf</li>
      <li role="treeitem" id="after" style="visibility:hidden" tabindex="-1">Hidden</li>
    </ul>\`, {
      toggle: id => {
        if (id !== 'p') throw new Error('wrong branch ID: ' + id);
        const group = el('group');
        group.hidden = !group.hidden;
        el('branch').setAttribute('aria-expanded', String(!group.hidden));
      },
    }); el('tree').tabIndex = -1; el('tree').focus()`);
  await checkKey('ArrowDown', 'branch');
  await checkKey('ArrowUp', 'branch');
  await checkKey('ArrowDown', 'leaf');
  await checkKey('ArrowDown', 'leaf');
  await checkKey('Home', 'branch');
  await checkKey('ArrowRight', 'branch');
  assert.equal(await evaluate(`el('group').hidden`), false);
  await checkKey('ArrowRight', 'child');
  await checkKey('ArrowLeft', 'branch');
  await checkKey('ArrowLeft', 'branch');
  assert.equal(await evaluate(`el('group').hidden`), true);
  await checkKey('End', 'leaf');
  assert.deepEqual(await evaluate(`[
    dom.focusFirst(), active(), dom.focusLast(), active(), changes, tabs()
  ]`), [true, 'branch', true, 'leaf', ['p', null, 'p', 'c', 'p', null, 'p', null],
    ['-1', '0', '-1', '-1', '-1', '0', '-1']]);
  await evaluate(`el('tree').dir = 'rtl'; el('branch').focus()`);
  await checkKey('ArrowLeft', 'branch');
  await checkKey('ArrowLeft', 'child');
  await checkKey('ArrowRight', 'branch');

  // Default lookup follows live DOM order, not IDs, tabindex, or insertion history.
  await evaluate(`fixture(\`<div id="tree" role="tree">
    <button role="treeitem" id="one" aria-disabled="false" tabindex="0">One</button>
    <button role="treeitem" id="two" tabindex="0">Two</button>
    <button role="treeitem" id="three" tabindex="-1">Three</button>
  </div>\`); el('one').focus(); el('tree').prepend(el('three'))`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '0']);
  await checkKey('Home', 'three');
  await checkKey('ArrowDown', 'one');
  await checkKey('ArrowDown', 'two');
  await checkKey('ArrowUp', 'one');
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '0']);

  // Default aria-level is 1-based; Left chooses the nearest shallower ancestor.
  await evaluate(`fixture(\`<div id="tree" role="tree">
    <button role="treeitem" id="root" aria-expanded="true">Root</button>
    <button role="treeitem" id="child" aria-level="2" aria-expanded="true">Child</button>
    <button role="treeitem" id="grandchild" aria-level="3">Grandchild</button>
    <button role="treeitem" id="sibling">Sibling</button>
  </div>\`); el('root').focus()`);
  await checkKey('ArrowRight', 'child');
  await checkKey('ArrowRight', 'grandchild');
  await checkKey('ArrowLeft', 'child');
  await evaluate(`el('child').setAttribute('aria-expanded', 'false')`);
  await checkKey('ArrowLeft', 'root');
  await evaluate(`el('sibling').focus()`);
  await checkKey('ArrowLeft', 'sibling');
  await checkKey('ArrowRight', 'sibling');

  // The nearest custom target owns the event, not an outer containing row.
  await evaluate(`fixture(\`<div id="tree" role="tree">
    <div id="outer" class="row" tabindex="0" data-depth="1" data-tree-id="outer" aria-expanded="true">Outer
      <div id="inner" class="row" tabindex="-1" data-depth="2" data-tree-id="inner" aria-disabled="true">Inner</div>
    </div>
    <div id="replacement" class="row" tabindex="-1" data-depth="1" data-skip>Skip</div>
    <div id="unmatched" role="treeitem" tabindex="-1">Unmatched</div>
    <div role="tree"><div id="foreign" class="row" tabindex="0">Nested widget</div></div>
  </div>\`, {selector: '.row', disabled: item => item.hasAttribute('data-skip'), level: item => Number(item.dataset.depth)});
  el('outer').focus()`);
  await checkKey('ArrowRight', 'inner');
  await checkKey('ArrowLeft', 'outer');
  await checkKey('End', 'inner');
  await evaluate(`el('foreign').focus()`);
  await checkKey('Home', 'foreign', false);
  await evaluate(`dom.configure('['); el('outer').focus()`);
  await checkKey('Home', 'outer', false);

  // Activation consumes Enter/Space on enabled items; fallback only toggles a parent with an ID.
  await evaluate(`window.calls = []; window.handled = true;
    fixture(\`<div id="tree" role="tree">
      <div role="treeitem" id="p" data-tree-id="docs" aria-expanded="false" tabindex="0">Docs</div>
      <div role="treeitem" id="l" tabindex="-1">Leaf</div>
      <div role="treeitem" id="d" tabindex="-1" data-tree-disabled>Disabled</div>
    </div>\`, {activate: (item, id) => { calls.push(['activate', item.id, id ?? null]); return handled; },
      toggle: id => calls.push(['toggle', id])}); el('p').focus()`);
  await checkKey('Enter', 'p');
  await evaluate(`handled = false`);
  await checkKey(' ', 'p');
  await evaluate(`handled = undefined`);
  await checkKey('Enter', 'p');
  await evaluate(`el('l').focus()`);
  await checkKey(' ', 'l');
  await evaluate(`el('d').focus()`);
  await checkKey('Enter', 'd', false);
  assert.deepEqual(await evaluate(`calls`), [
    ['activate', 'p', 'docs'], ['activate', 'p', 'docs'], ['toggle', 'docs'],
    ['activate', 'p', 'docs'], ['toggle', 'docs'], ['activate', 'l', null],
  ]);

  // Tab entry preserves the seed; a real pointer click moves the sole stop.
  await evaluate(`fixture(\`<button id="entry">Entry</button>
    <div id="tree" role="tree" style="display:flex;gap:12px">
      <button id="first" role="treeitem" tabindex="-1">First</button>
      <button id="seed" role="treeitem" tabindex="0">Seed</button>
      <button id="disabled" role="treeitem" tabindex="0" aria-disabled="true">Disabled</button>
      <button id="hidden" role="treeitem" tabindex="0" hidden>Hidden</button>
    </div><button id="outside">Outside</button>\`, {roving: true}); el('entry').focus()`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '-1', '-1']);
  await press('Tab', 'Tab', 9);
  assert.equal(await evaluate(`active()`), 'seed');
  const point = await evaluate(`(() => {
    const r = el('first').getBoundingClientRect();
    return {x: r.x + r.width / 2, y: r.y + r.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...point});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point});
  assert.deepEqual(await evaluate(`[active(), tabs(), changes]`), ['first', ['0', '-1', '-1', '-1'], []]);
  await press('Tab', 'Tab', 9);
  assert.equal(await evaluate(`active()`), 'outside');
  await evaluate(`el('first').setAttribute('data-tree-disabled', '')`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '-1', '-1']);
  await evaluate(`el('seed').remove()`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '-1', '-1']);
  await evaluate(`el('disabled').removeAttribute('aria-disabled')`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '-1']);
  await evaluate(`el('disabled').style.display = 'none'; el('hidden').hidden = false`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '-1', '0']);
  await evaluate(`dom.configure(undefined, false)`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '0']);
  await evaluate(`el('first').removeAttribute('data-tree-disabled'); el('first').focus()`);
  assert.deepEqual(await evaluate(`tabs()`), ['-1', '0', '0']);

  // Test the shared matcher through real DOM focus, in both Turkish and English.
  for (const [lang, locale] of [['en', 'en_US'], ['tr', 'tr_TR']]) {
    await send('Emulation.setLocaleOverride', {locale});
    for (const [input, label] of [['d', 'Đor'], ['l', 'Łódź'], ['o', 'Øre'], ['h', 'Ħal'],
      ['t', 'Ŧal'], ['b', 'ƀar'], ['i', 'İzmir'], ['I', 'ıhlamur'], ['e', 'École'],
      ['D', 'đor'], ['L', 'łódź'], ['O', 'øre'], ['H', 'ħal'], ['T', 'ŧal'],
      ['đ', 'Dora'], ['ł', 'Lodz'], ['ø', 'Orebro'], ['ħ', 'Hal'], ['ŧ', 'Tal'],
      ['ƀ', 'Bar'], ['ı', 'Ihlamur'], ['İ', 'Izmir']]) {
      await evaluate(`fixture(\`<div id="tree" role="tree" lang="${lang}">
        <button id="start" role="treeitem">Start</button>
        <button id="skipped" role="treeitem" data-tree-disabled>${label}</button>
        <button id="target" role="treeitem" aria-label="Unrelated label">${label}</button>
      </div>\`); el('start').focus()`);
      await checkKey(input, 'target');
    }
    // A longer prefix refines the current match, then can move to another match.
    await evaluate(`fixture(\`<div id="tree" role="tree" lang="${lang}">
      <button id="start" role="treeitem">Start</button>
      <button id="short" role="treeitem">Éclair</button>
      <button id="long" role="treeitem">École</button>
    </div>\`); el('start').focus()`);
    assert.deepEqual(await evaluate(`['E', 'c', 'o'].map(input => [key(input), active()])`),
      [[true, 'short'], [true, 'short'], [true, 'long']]);
    await evaluate(`dom.configure(undefined, false, false); el('start').focus()`);
    await checkKey('e', 'start', false);
  }
  await send('Emulation.setLocaleOverride', {locale: ''});
  await evaluate(`fixture(\`<div id="tree" role="tree">
    <button id="cafe" role="treeitem">Café</button>
    <button id="cedar" role="treeitem">Cedar</button>
  </div>\`); el('cafe').focus()`);
  assert.deepEqual(await evaluate(`['C', 'c', 'e'].map(input => [key(input), active()])`),
    [[true, 'cedar'], [true, 'cafe'], [true, 'cedar']]);
  assert.equal(await evaluate(`key('c', el('cedar'), {altKey: true})`), false);
  await evaluate(`dom.configure(undefined, false, false)`);
  await checkKey('c', 'cedar', false);

  // Optional actual Dioxus bridge check, once the coordinator registers the example.
  if (process.env.USE_TREE_FOCUS_SHOWCASE_URL) {
    await send('Page.navigate', {url: process.env.USE_TREE_FOCUS_SHOWCASE_URL});
    await waitFor(`!!document.querySelector('[data-use-tree-focus-example] [role="tree"]')`);
    const item = id => `document.querySelector('[data-use-tree-focus-example] [data-tree-id="${id}"]')`;
    await evaluate(`${item('projects')}.focus()`);
    await press('ArrowRight', 'ArrowRight', 39);
    await waitFor(`!!${item('brief')}`);
    await press('ArrowRight', 'ArrowRight', 39);
    await waitFor(`document.activeElement === ${item('brief')}`);
    await press('Enter', 'Enter', 13);
    await waitFor(`document.querySelector('[data-tree-focus-opened]').textContent.includes('Design brief')`);
    assert.equal(await evaluate(`${item('brief')}.tabIndex`), 0);
    assert.match(await evaluate(`document.querySelector('[data-tree-focus-active]').textContent`), /brief/);
    await press('ArrowLeft', 'ArrowLeft', 37);
    await press('ArrowLeft', 'ArrowLeft', 37);
    await waitFor(`!${item('brief')}`);
  }
  assert.deepEqual(exceptions, []);
});
console.log('useTreeFocus browser regression checks passed');
