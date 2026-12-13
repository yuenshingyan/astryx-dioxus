import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

import {withTarget} from './card_metrics.mjs';

const source = path => readFile(new URL(path, import.meta.url), 'utf8');
const toModule = text => `data:text/javascript;base64,${Buffer.from(text).toString('base64')}`;
const matcherSource = await source('../src/utils/typeahead_match.js');
const typeaheadModule = toModule(await source('../src/utils/use_typeahead.js'));
const {createTypeahead} = await import(typeaheadModule);

function fixture(labels, options = {}) {
  let time = 0;
  const controller = createTypeahead(matcherSource, () => time);
  const matches = [];
  return {
    matches,
    reset: () => controller.reset(),
    advance: ms => { time += ms; },
    key: (key, modifiers) => controller.onKeyDown(
      {key, ...modifiers},
      () => labels,
      index => matches.push(index),
      options.current,
      options.disabled,
      options.resetMs,
    ),
  };
}

const slots = fixture([null, undefined, '', '  ', 'Apple', 'Apricot'], {disabled: i => i === 4});
assert.equal(slots.key('A'), true);
assert.deepEqual(slots.matches, [5]);
const noneCurrent = fixture(['Apple', 'Apricot']);
noneCurrent.key('a');
noneCurrent.key('A');
assert.deepEqual(noneCurrent.matches, [0, 0]);
const cycling = fixture(['Apple', 'Banana', 'Apricot', 'Avocado'], {
  current: () => cycling.matches.at(-1) ?? 0,
});
for (const key of ['a', 'A', 'a']) assert.equal(cycling.key(key), true);
assert.deepEqual(cycling.matches, [2, 3, 0], 'repeated letters advance and wrap');
const reorderedLabels = ['Apple', 'Berry'];
const reordered = fixture(reorderedLabels);
reordered.key('a');
reorderedLabels.reverse();
reordered.key('a');
assert.deepEqual(reordered.matches, [0, 1]);
const refining = fixture(['Apple', 'Apricot'], {current: () => 0});
refining.key('a');
refining.key('p');
assert.deepEqual(refining.matches, [1, 0]);
assert.equal(fixture([]).key('a'), false);
const noMatch = fixture(['Apple']);
assert.equal(noMatch.key('z'), true);
assert.deepEqual(noMatch.matches, []);

const defaults = fixture(['Apple', 'Pear', 'Banana']);
defaults.key('a');
defaults.advance(749);
defaults.key('p');
defaults.advance(749);
defaults.key('p');
assert.deepEqual(defaults.matches, [0, 0, 0], 'each key renews the 750 ms window');
defaults.advance(750);
defaults.key('b');
assert.deepEqual(defaults.matches, [0, 0, 0, 2], 'the query expires at 750 ms');
const configured = fixture(['Apple', 'Pear'], {resetMs: 50});
configured.key('a');
configured.advance(50);
configured.key('p');
assert.deepEqual(configured.matches, [0, 1]);
// A caller closes and reopens the same collection before the timeout.
configured.reset();
assert.equal(configured.key(' '), false);
configured.key('a');
assert.deepEqual(configured.matches, [0, 1, 0], 'reopening starts with a fresh prefix');

const shortcuts = fixture(['Newark', 'New York']);
for (const key of [' ', 'ArrowDown', 'Dead', '\u0301', '\t']) {
  assert.equal(shortcuts.key(key), false, key);
}
shortcuts.key('n');
for (const modifiers of [{ctrlKey: true}, {metaKey: true}, {isComposing: true}, {nativeEvent: {isComposing: true}}]) {
  assert.equal(shortcuts.key(' ', modifiers), false);
  assert.equal(shortcuts.key('e', modifiers), false);
}
for (const key of 'ew y') assert.equal(shortcuts.key(key), true, key);
assert.equal(shortcuts.matches.at(-1), 1);

const reactEvent = fixture(['Apple']);
assert.equal(reactEvent.key('a', {nativeEvent: {key: 'a', isComposing: true}}), false);
assert.deepEqual(reactEvent.matches, [], 'do not match during React native-event composition');
assert.equal(reactEvent.key('a', {nativeEvent: {key: 'a', isComposing: false}}), true);
assert.deepEqual(reactEvent.matches, [0], 'consume a printable React-shaped keydown');

for (const [base, marked] of Object.entries({a: 'á', d: 'đ', l: 'ł', o: 'ø', h: 'ħ', t: 'ŧ', b: 'ƀ', i: 'ı'})) {
  const folded = fixture([marked.toUpperCase() + 'land']);
  assert.equal(folded.key(base), true);
  assert.deepEqual(folded.matches, [0], `fold ${marked}`);
  const exact = fixture([base + 'land', marked.toUpperCase() + 'land']);
  assert.equal(exact.key(marked, {altKey: true}), true);
  assert.deepEqual(exact.matches, [1], `prefer ${marked}`);
}
for (const marked of ['ı', 'İ']) {
  const folded = fixture([marked + 'zmir']);
  folded.key('i');
  assert.deepEqual(folded.matches, [0], `fold Turkish ${marked}`);
}
const dotted = fixture(['Isparta', 'İzmir']);
dotted.key('İ');
assert.deepEqual(dotted.matches, [1]);
const exactFirst = fixture(['Álpha', 'Almond'], {current: () => 0});
exactFirst.key('á');
assert.deepEqual(exactFirst.matches, [0], 'an exact match at index zero wins after wrap');
const foldedFallback = fixture(['Almond']);
foldedFallback.key('á');
assert.deepEqual(foldedFallback.matches, [0], 'use the folded match if none is exact');
const decomposed = fixture(['Ada', 'A\u0301nh']);
for (const key of ['a', '\u0301', 'n']) decomposed.key(key);
assert.deepEqual(decomposed.matches, [0, 1, 1]);

if (!process.argv.includes('--logic-only')) {
  const focusModule = toModule(await source('../src/hooks/list_focus_dom.js'));
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await evaluate(`(async () => {
      const {createTypeahead} = await import(${JSON.stringify(typeaheadModule)});
      const {ListFocusController} = await import(${JSON.stringify(focusModule)});
      document.body.innerHTML = '<div id="root" role="menu" aria-label="Actions">' +
        '<button id="open" role="menuitem">Open</button>' +
        '<button id="blank" role="menuitem">Not searchable</button>' +
        '<button id="off" role="menuitem" aria-disabled="true">Order</button>' +
        '<button id="outline" role="menuitem">Outline</button>' +
        '<button id="other" role="menuitem">Other</button></div>' +
        '<input id="text" aria-label="Editable text">';
      const root = document.getElementById('root');
      const focus = new ListFocusController(root);
      focus.setItems('[role="menuitem"]', undefined, true);
      focus.setNavigation('vertical', true, true, false, false);
      const typeahead = createTypeahead(${JSON.stringify(matcherSource)}, () => 0);
      window.reset = () => typeahead.reset();
      window.shouldMove = false;
      const matches = [];
      const route = [];
      root.addEventListener('focusin', () => focus.handleFocus());
      root.addEventListener('keydown', event => {
        const items = focus.getItems();
        const consumed = typeahead.onKeyDown(event,
          () => items.map(item => item.id === 'blank' ? null : item.textContent),
          index => { matches.push(index); if (shouldMove) focus.focusItem(index); },
          () => items.indexOf(document.activeElement),
          index => items[index].getAttribute('aria-disabled') === 'true',
        );
        route.push(['typeahead', consumed]);
        if (consumed) {
          event.preventDefault();
        } else {
          route.push(['navigation']);
          focus.handleKeyDown(event, false);
        }
      });
      focus.focusFirst();
      window.key = key => {
        matches.length = 0;
        route.length = 0;
        const prevented = !document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {
          key, bubbles: true, cancelable: true,
        }));
        return [prevented, document.activeElement.id, matches, route];
      };
    })()`);
    const consumed = [['typeahead', true]];
    const fallback = [['typeahead', false], ['navigation']];
    const menuMarkup = `document.getElementById('root').outerHTML`;
    const before = await evaluate(menuMarkup);
    assert.deepEqual(await evaluate(`key('o')`), [true, 'open', [3], consumed],
      'report a native printable match without moving focus');
    assert.equal(await evaluate(menuMarkup), before, 'reporting a match does not mutate the menu');
    await evaluate('reset(); shouldMove = true');
    assert.deepEqual(await evaluate(`key('z')`), [true, 'open', [], consumed],
      'no navigation fallback even when the consumed key has no match');
    await evaluate('reset()');
    assert.deepEqual(await evaluate(`key('o')`), [true, 'outline', [3], consumed],
      'onMatch delegates movement to the menu focus manager');
    assert.deepEqual(await evaluate(`key('o')`), [true, 'other', [4], consumed]);
    assert.deepEqual(await evaluate(`key('o')`), [true, 'open', [0], consumed]);
    assert.deepEqual(await evaluate(`key('ArrowDown')`), [true, 'blank', [], fallback],
      'native arrow runs navigation only after typeahead declines');
    await evaluate('reset()');
    assert.deepEqual(await evaluate(`key(' ')`), [false, 'blank', [], fallback],
      'Space remains available for activation');
    await evaluate(`document.getElementById('text').focus()`);
    assert.deepEqual(await evaluate(`key('o')`), [false, 'text', [], []],
      'the caller does not wire the editable field to typeahead');

    if (process.env.USE_TYPEAHEAD_SHOWCASE_URL) {
      await send('Page.navigate', {url: process.env.USE_TYPEAHEAD_SHOWCASE_URL});
      await waitFor(`document.querySelector('#use-typeahead-countries button[tabindex="0"]') !== null`);
      await evaluate(`document.querySelectorAll('#use-typeahead-countries button')[2].focus()`);
      await waitFor(`document.activeElement.textContent.trim() === 'Bulgaria' &&
        document.activeElement.tabIndex === 0 &&
        document.querySelectorAll('#use-typeahead-countries button[tabindex="0"]').length === 1`);
      await evaluate(`document.querySelector('#use-typeahead-countries button').focus()`);
      const key = async (value, expected) => {
        assert.deepEqual(await evaluate(`(() => {
          const event = new KeyboardEvent('keydown', {key: ${JSON.stringify(value)}, bubbles: true, cancelable: true});
          document.activeElement.dispatchEvent(event);
          return [event.defaultPrevented, document.activeElement.textContent.trim()];
        })()`), [true, expected], value);
      };
      await key('b', 'Brazil');
      await key('b', 'Bulgaria');
      await key('b', 'Belgium');
      await key('ArrowDown', 'Brazil');
      await evaluate(`(() => {
        const press = key => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {
          key, bubbles: true, cancelable: true,
        }));
        press('b');
        const outside = document.createElement('button');
        document.body.appendChild(outside);
        outside.focus();
        document.querySelector('#use-typeahead-countries button').focus();
        for (const key of 'can') press(key);
      })()`);
      assert.equal(await evaluate(`document.activeElement.textContent.trim()`), 'Canada');
      assert.equal(await evaluate(`document.querySelector('#use-typeahead-selection').textContent.trim()`), 'Selected: none');
      await evaluate('document.activeElement.click()');
      await waitFor(`document.querySelector('#use-typeahead-selection').textContent.trim() === 'Selected: Canada'`);
    }
    assert.deepEqual(exceptions, []);
  });
}
console.log('useTypeahead regression checks passed');
