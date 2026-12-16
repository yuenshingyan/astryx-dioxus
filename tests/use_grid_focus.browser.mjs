import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/hooks/use_grid_focus/dom.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled', {enabled: true});
  await waitFor('document.hasFocus()');
  await evaluate(`(async () => {
    const {GridFocusController} = await import(${JSON.stringify(moduleUrl)});
    window.el = id => document.getElementById(id);
    window.active = () => document.activeElement.id;
    window.defaultSelector = 'button:not([disabled]), [tabindex]:not([tabindex="-1"])';
    window.setup = (html, {columns = 3, selector = defaultSelector, roving = false, filter, resolve} = {}) => {
      window.grid?.disconnect();
      document.body.innerHTML = html;
      const root = el('grid');
      window.boundaries = [];
      window.pages = [];
      window.bubbled = 0;
      const controller = new GridFocusController(root, filter, resolve,
        (before, column, offset) => boundaries.push([before, column, offset]));
      window.grid = controller;
      controller.configure(columns, selector, roving);
      root.onkeydown = event => {
        if (!controller.handleKeyDown(event)) return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === 'PageUp' || event.key === 'PageDown') pages.push([event.key, event.shiftKey]);
      };
      root.addEventListener('focusin', () => controller.handleFocus());
      document.body.onkeydown = () => ++bubbled;
    };
    window.key = (key, mods = {}) => !document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {
      key, bubbles: true, cancelable: true, ...mods,
    }));
    window.tabs = (...ids) => ids.map(id => el(id).getAttribute('tabindex'));
  })()`);
  const check = async (key, id, mods = {}, consumed = true) => {
    assert.deepEqual(await evaluate(`[key(${JSON.stringify(key)}, ${JSON.stringify(mods)}), active()]`),
      [consumed, id], key);
  };
  const pressTab = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
    }
  };

  // Default selector, direct cell focus, and no writes to caller-owned tab indices.
  await evaluate(`setup('<div id="grid"><button id="a">A</button><button disabled id="b">B</button>' +
    '<span tabindex="-1" id="c">C</span><span tabindex="2" id="d">D</span><button id="e">E</button></div>');
    el('a').focus()`);
  await check('ArrowRight', 'd');
  await check('ArrowRight', 'e');
  await check('Enter', 'e', {}, false);
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c', 'd', 'e')`), [null, null, '-1', '2', null]);
  assert.equal(await evaluate(`bubbled`), 1);
  await evaluate(`grid.configure(0, defaultSelector, false)`);
  await check('ArrowLeft', 'e', {}, false);
  await evaluate(`grid.configure(3, '[', false)`);
  assert.equal(await evaluate(`grid.focusFirst()`), false);

  // A custom selector is independent of tabindex. Without a predicate or resolver,
  // every matched cell is a destination, including empty and aria-disabled cells.
  await evaluate(`setup('<div id="grid">' +
    '<div data-cell id="a" tabindex="-1"><button id="inner">Inner</button></div>' +
    '<div data-cell id="empty" tabindex="-1"></div>' +
    '<div data-cell id="disabled" aria-disabled="true" tabindex="-1">Disabled by application</div>' +
    '<div data-cell id="last" tabindex="-1">Last</div></div>', {
      columns: 2, selector: '[data-cell]',
    }); el('a').focus()`);
  await check('ArrowRight', 'empty');
  await check('ArrowRight', 'disabled');
  await check('ArrowUp', 'a'); // Two-column stride, focusing the wrapper, not its button.
  await check('ArrowDown', 'disabled');
  assert.deepEqual(await evaluate(`tabs('a', 'empty', 'disabled', 'last', 'inner')`),
    ['-1', '-1', '-1', '-1', null]);

  // Wrappers occupy all positions: (disabled, 1, 2), (3, empty, 5), (6, 7).
  await evaluate(`setup('<div id="grid" role="grid">' + Array.from({length: 8}, (_, i) =>
    '<div role="gridcell">' + (i === 4 ? '' : '<button id="n' + i + '" ' + (i === 0 ? 'disabled' : '') +
    (i === 1 ? ' tabindex="0"' : '') + '>' + i + '</button>') + '</div>').join('') + '</div>', {
      selector: '[role=gridcell]', filter: cell => !!cell.querySelector('button:enabled'),
      resolve: cell => cell.querySelector('button'),
    }); el('n1').focus()`);
  await check('ArrowDown', 'n7'); // Skip empty n4 without changing columns.
  await check('ArrowUp', 'n1');
  await check('Home', 'n1'); // Disabled cell at the row start.
  await check('End', 'n2');
  await check('ArrowRight', 'n3'); // Row wrap in DOM order.
  await check('End', 'n5');
  await check('Home', 'n3');
  await check('End', 'n7', {ctrlKey: true});
  await check('Home', 'n6'); // Only two cells in the final row.
  await check('Home', 'n1', {ctrlKey: true});
  await check('ArrowUp', 'n1');
  await check('ArrowLeft', 'n1');
  await check('PageUp', 'n1', {shiftKey: true});
  await check('PageDown', 'n1');
  await check('End', 'n7', {ctrlKey: true});
  await check('ArrowRight', 'n7');
  await check('ArrowDown', 'n7');
  assert.deepEqual(await evaluate(`boundaries`), [[true, 1, 3], [true, 0, 1], [false, 2, 1], [false, 1, 3]]);
  assert.deepEqual(await evaluate(`pages`), [['PageUp', true], ['PageDown', false]]);
  assert.deepEqual(await evaluate(`(() => [grid.focusCell(-99), active(), grid.focusCell(99), active(),
    grid.focusCell(4), active(), grid.focusFirst(), active(), grid.focusLast(), active()])()`),
    [true, 'n1', true, 'n7', true, 'n5', true, 'n1', true, 'n7']);
  await evaluate(`el('grid').dir = 'rtl'`);
  await check('ArrowRight', 'n6');
  await check('ArrowLeft', 'n7');
  await check('ArrowUp', 'n1');

  // Public helpers clamp within the full cell list, prefer forward search, and
  // fall back backward when the remaining suffix has no eligible destination.
  // Run both ownership modes; helpers must never invoke navigation callbacks.
  for (const roving of [false, true]) {
    await evaluate(`setup('<button id="outside">Outside</button><div id="grid">' +
      '<div data-cell><button disabled id="h0">Disabled first</button></div>' +
      '<div data-cell><button id="h1">First eligible</button></div>' +
      '<div data-cell></div>' +
      '<div data-cell><button id="h3">Last eligible</button></div>' +
      '<div data-cell><button disabled id="h4">Disabled last</button></div>' +
      '<div data-cell></div></div>', {
        selector: '[data-cell]', roving: ${roving},
        filter: cell => !!cell.querySelector('button:enabled'),
        resolve: cell => cell.querySelector('button'),
      }); el('outside').focus()`);
    const helper = async (call, expected) => {
      assert.deepEqual(await evaluate(`[${call}, active()]`), [true, expected],
        `${call}, roving=${roving}`);
      if (roving) {
        assert.deepEqual(await evaluate(`tabs('h1', 'h3')`),
          expected === 'h1' ? ['0', '-1'] : ['-1', '0']);
      }
    };
    await helper('grid.focusCell(-2147483648)', 'h1');
    await helper('grid.focusCell(2147483647)', 'h3');
    await helper('grid.focusCell(1)', 'h1'); // Exact eligible index is retained.
    await helper('grid.focusCell(2)', 'h3'); // Forward wins over eligible h1.
    await helper('grid.focusCell(4)', 'h3'); // Backward fallback within range.
    await helper('grid.focusFirst()', 'h1');
    await helper('grid.focusLast()', 'h3');
    assert.deepEqual(await evaluate('boundaries'), [], `helper callbacks, roving=${roving}`);

    for (const cells of ['', '<div data-cell><button disabled>Disabled</button></div><div data-cell></div>']) {
      await evaluate(`setup('<button id="outside">Outside</button><div id="grid">' +
        ${JSON.stringify(cells)} + '</div>', {
          selector: '[data-cell]', roving: ${roving},
          filter: cell => !!cell.querySelector('button:enabled'),
          resolve: cell => cell.querySelector('button'),
        }); el('outside').focus()`);
      assert.deepEqual(await evaluate(`[
        grid.focusCell(-2147483648), active(), grid.focusCell(2147483647), active(),
        grid.focusFirst(), active(), grid.focusLast(), active(), boundaries,
      ]`), [false, 'outside', false, 'outside', false, 'outside', false, 'outside', []],
      `no helper destination, roving=${roving}, cells=${cells}`);
    }
  }

  // With no predicate, an unresolved position still occupies a column, but isn't a destination.
  await evaluate(`setup('<div id="grid"><div data-cell><button id="a">A</button></div>' +
    '<div data-cell></div><div data-cell><button id="c">C</button></div></div>', {
      selector: '[data-cell]', resolve: cell => cell.querySelector('button'),
    }); el('a').focus()`);
  await check('ArrowRight', 'c');
  await check('ArrowLeft', 'a');

  // Native Tab sees one seeded stop. A filtered target cannot retain the stop,
  // even if still programmatically focusable (aria-disabled), and changes repair it.
  await evaluate(`setup('<button id="before">Before</button><div id="grid">' +
    '<div data-cell><button id="a">A</button></div><div data-cell><button id="b" tabindex="0">B</button></div>' +
    '<div data-cell><button id="c">C</button></div></div><button id="after">After</button>', {
      selector: '[data-cell]', roving: true, filter: cell => !cell.hasAttribute('aria-disabled'),
      resolve: cell => cell.querySelector('button'),
    }); el('before').focus()`);
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c')`), ['-1', '0', '-1']);
  await pressTab();
  assert.equal(await evaluate(`active()`), 'b');
  await pressTab();
  assert.equal(await evaluate(`active()`), 'after');
  await evaluate(`el('c').focus()`);
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c')`), ['-1', '-1', '0']);
  await check('ArrowLeft', 'b');
  await evaluate(`el('b').parentElement.setAttribute('aria-disabled', 'true')`);
  await waitFor(`tabs('a', 'b', 'c').join() === '0,-1,-1'`);
  await evaluate(`el('a').parentElement.remove()`);
  await waitFor(`tabs('b', 'c').join() === '-1,0'`);
  await evaluate(`el('c').parentElement.setAttribute('aria-disabled', 'true')`);
  await waitFor(`tabs('b', 'c').join() === '-1,-1'`);
  assert.deepEqual(await evaluate(`[grid.focusFirst(), grid.focusLast(), grid.focusCell(3)]`), [false, false, false]);
  await evaluate(`el('grid').insertAdjacentHTML('beforeend', '<div data-cell><button id="fresh">New</button></div>')`);
  await waitFor(`el('fresh').getAttribute('tabindex') === '0'`);
  await evaluate(`grid.disconnect(); el('c').parentElement.removeAttribute('aria-disabled')`);
  assert.deepEqual(await evaluate(`tabs('b', 'c', 'fresh')`), ['0', null, null]);

  // Duplicate caller seeds are repaired to exactly one stop on resolved targets,
  // never on the wrappers. Repair also handles a later externally introduced seed.
  await evaluate(`setup('<div id="grid">' +
    '<div data-cell><button id="a" tabindex="0">A</button></div>' +
    '<div data-cell><button id="b" tabindex="0">B</button></div>' +
    '<div data-cell><button id="c">C</button></div></div>', {
      selector: '[data-cell]', roving: true, resolve: cell => cell.querySelector('button'),
    })`);
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c')`), ['0', '-1', '-1']);
  assert.equal(await evaluate(`Array.from(el('grid').children).every(cell => !cell.hasAttribute('tabindex'))`), true);
  await evaluate(`el('b').setAttribute('tabindex', '0')`);
  await waitFor(`tabs('a', 'b', 'c').join() === '0,-1,-1'`);
  await evaluate(`el('c').focus()`); // The attached focusin handler follows external focus.
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c')`), ['-1', '-1', '0']);

  // The default selector must keep generic cells after it stamps them -1.
  await evaluate(`setup('<div id="grid"><span id="a" tabindex="0">A</span><span id="b" tabindex="1">B</span>' +
    '<button id="c">C</button><span id="d" tabindex="-1">D</span></div>', {roving: true}); el('a').focus()`);
  await check('ArrowRight', 'b');
  await check('ArrowRight', 'c');
  await check('ArrowLeft', 'b');
  await check('ArrowLeft', 'a');
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c', 'd')`), ['0', '-1', '-1', '-1']);
  await evaluate(`grid.configure(3, 'button', false)`);
  assert.deepEqual(await evaluate(`tabs('a', 'b', 'c', 'd')`), ['0', '1', null, '-1']);

  // Mandatory compiled integration: the direct JS controller checks above do
  // not establish Rust callback delivery or actual calendar rerender behavior.
  const showcase = process.env.USE_GRID_FOCUS_SHOWCASE_URL ?? process.env.SHOWCASE_URL;
  assert.ok(showcase, 'A mounted showcase URL is required; compiled grid-hook checks must not be skipped.');
  {
    await send('Page.navigate', {url: showcase});
    await waitFor('document.hasFocus()');
    await waitFor(`!!document.querySelector('#grid-focus-calendar button[tabindex="0"]')`);
    const codes={Tab:9,Enter:13,Home:36,End:35,PageUp:33,PageDown:34,ArrowLeft:37,ArrowRight:39,ArrowDown:40};
    const nativeKey=async(key,modifiers=0)=>{for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key,code:key,windowsVirtualKeyCode:codes[key],modifiers,...(key==='Enter'&&type==='keyDown'?{text:'\r',unmodifiedText:'\r'}:{})});};
    await evaluate(`document.querySelector('#grid-focus-basic button').focus()`);
    await nativeKey('ArrowDown');
    assert.equal(await evaluate('document.activeElement.textContent'),'4');
    await nativeKey('End');assert.equal(await evaluate('document.activeElement.textContent'),'6');
    await nativeKey('Home',2);assert.equal(await evaluate('document.activeElement.textContent'),'1');
    await nativeKey('Tab');assert.equal(await evaluate('document.activeElement.textContent'),'2');
    assert.equal(await evaluate(`Array.from(document.querySelectorAll('#grid-focus-basic button')).every(button=>!button.hasAttribute('tabindex'))`),true);
    await evaluate(`document.querySelector('#grid-focus-colors [aria-label="Red"]').focus()`);
    await nativeKey('ArrowDown');assert.equal(await evaluate(`document.activeElement.getAttribute('aria-label')`),'Indigo');
    assert.equal(await evaluate(`document.getElementById('grid-focus-color-selection').textContent`),'Selected: Red','focus movement does not select a swatch');
    await nativeKey('End');await nativeKey('Enter');
    await waitFor(`document.getElementById('grid-focus-color-selection').textContent==='Selected: Black'`);
    assert.equal(await evaluate(`document.querySelector('#grid-focus-colors [aria-pressed="true"]').getAttribute('aria-label')`),'Black');
    assert.equal(await evaluate(`document.querySelectorAll('#grid-focus-colors button[tabindex="0"]').length`),1);
    await evaluate(`document.querySelector('#grid-focus-calendar button[tabindex="0"]').focus()`);
    const turn = async (key, shiftKey, month, day) => {
      await nativeKey(key,shiftKey?8:0);
      await waitFor(`document.getElementById('grid-focus-month')?.textContent === '${month}' &&
        document.activeElement.getAttribute('aria-label') === '${month}-${day}' &&
        document.activeElement.tabIndex === 0`);
    };
    await turn('PageDown', false, '2026-05', '01');
    await turn('PageUp', true, '2025-05', '01');
    await turn('ArrowLeft', false, '2025-04', '30');
    await turn('ArrowDown', false, '2025-05', '07');
  }
  assert.deepEqual(exceptions, []);
  console.log('useGridFocus: selector, geometry, boundaries, page modifiers, and roving tab stops');
});
