import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/hooks/use_focus_trap/dom.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {FocusTrapController} = await import(${JSON.stringify(moduleUrl)});
    window.el = id => document.getElementById(id);
    window.active = () => document.activeElement.id || document.activeElement.tagName;
    window.fixture = (html, onEscape) => {
      window.trap?.setOptions(false, false);
      document.body.innerHTML = html;
      window.trap = new FocusTrapController(el('panel'), onEscape);
    };
  })()`);

  const press = async (key, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode, modifiers});
    }
  };
  const tab = async (expected, backward = false) => {
    await press('Tab', 9, backward ? 8 : 0);
    assert.equal(await evaluate('active()'), expected, backward ? 'Shift+Tab' : 'Tab');
  };
  const click = async id => {
    const {x, y} = await evaluate(`(() => {
      const element = el(${JSON.stringify(id)});
      element.scrollIntoView({block: 'center'});
      const rect = element.getBoundingClientRect();
      return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };

  await evaluate(`fixture('<button id="opener">Open</button><button id="page">Page</button>' +
    '<div id="panel" role="dialog" aria-label="Edit">' +
    '<button disabled>Disabled</button><div style="display:none"><button>Hidden</button></div>' +
    '<div inert><button>Inert</button></div><button id="first">First</button>' +
    '<input id="middle" aria-label="Title"><button id="last">Last</button></div>' +
    '<button id="outside">Outside</button>', () => {
      ++window.dismissals;
      trap.setOptions(false, false);
    });
    window.dismissals = 0;
    window.outsideClicks = 0;
    el('outside').addEventListener('click', () => ++window.outsideClicks);
    el('last').focus();`);
  await tab('outside'); // Inactive traps do not wrap.
  await evaluate(`el('opener').focus(); trap.setOptions(true, true)`);
  assert.equal(await evaluate('active()'), 'opener'); // Entry is explicit.
  await tab('page'); // A Tab starting outside remains page-owned.
  await tab('opener', true);
  await press('Escape', 27);
  assert.equal(await evaluate('dismissals'), 0);
  assert.deepEqual(await evaluate('[trap.focusFirst(), active()]'), [true, 'first']);
  await tab('last', true);
  await tab('first');
  await tab('middle');
  await tab('last');
  await evaluate(`el('last').addEventListener('keydown', event => event.preventDefault(), {once: true})`);
  await tab('last'); // Content may claim its own Tab.
  await evaluate(`el('last').dispatchEvent(new KeyboardEvent('keydown', {
    key: 'Escape', bubbles: true, cancelable: true, isComposing: true,
  }))`);
  assert.equal(await evaluate('dismissals'), 0);
  await evaluate(`el('last').addEventListener('keydown', event => event.preventDefault(), {once: true})`);
  await press('Escape', 27);
  assert.deepEqual(await evaluate('[dismissals, active()]'), [0, 'last'], 'child owns canceled Escape');
  await press('Escape', 27);
  assert.deepEqual(await evaluate('[dismissals, active()]'), [1, 'opener']);

  // A second activation captures a fresh return target. Deactivate with the
  // panel still mounted so subsequent keys also check that listeners are gone.
  await evaluate(`el('page').focus(); trap.setOptions(true, true); trap.focusFirst()`);
  assert.equal(await evaluate('active()'), 'first');
  await evaluate(`trap.setOptions(false, true)`);
  assert.equal(await evaluate('active()'), 'page', 'deactivation restores the latest opener');
  await evaluate(`el('last').focus()`);
  await press('Escape', 27);
  assert.deepEqual(await evaluate('[dismissals, active()]'), [1, 'last'], 'inactive Escape is ignored');
  await tab('outside');

  await evaluate(`el('opener').focus(); trap.setOptions(true, false); trap.focusFirst()`);
  assert.equal(await evaluate(`el('first').dispatchEvent(new KeyboardEvent('keydown', {
    key: 'Escape', bubbles: true, cancelable: true,
  }))`), true, 'Escape is not canceled when no callback is configured');
  assert.deepEqual(await evaluate('[dismissals, active()]'), [1, 'first']);
  await tab('middle');

  // A trap with Escape handling still leaves outside mouse interaction alone.
  const mouseEvents = ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click'];
  await evaluate(`trap.setOptions(true, true);
    window.outsideEvents = [];
    for (const type of ${JSON.stringify(mouseEvents)}) {
      window.addEventListener(type, event => {
        outsideEvents.push([event.type, event.target.id, event.defaultPrevented]);
      }, {once: true});
    }`);
  await click('outside');
  assert.deepEqual(await evaluate('outsideEvents'), mouseEvents.map(type => [type, 'outside', false]),
    'outside mouse events reach the page uncanceled');
  assert.deepEqual(await evaluate('[outsideClicks, active(), dismissals]'), [1, 'outside', 1],
    'outside click fires, retains native focus and does not invoke onEscape');
  await evaluate(`el('last').focus()`);
  await tab('first'); // The outside click did not deactivate the trap.

  // Light dismissal is a separate caller-owned policy, not part of the hook.
  await evaluate(`document.addEventListener('click', function lightDismiss(event) {
    if (el('panel').contains(event.target)) return;
    document.removeEventListener('click', lightDismiss);
    el('panel').hidden = true;
    trap.setOptions(false, false);
  })`);
  await click('last');
  assert.deepEqual(await evaluate(`[el('panel').hidden, active()]`), [false, 'last'],
    'caller light dismissal ignores an inside click');
  await click('outside');
  assert.deepEqual(await evaluate(`[el('panel').hidden, outsideClicks, active(), dismissals]`),
    [true, 2, 'outside', 1], 'caller closes the panel without stealing outside focus or invoking onEscape');

  // The browser can leave the region in either direction from a middle
  // control. Check the native destinations, then check the actual wrap targets.
  await evaluate(`fixture('<div id="panel"><button id="early" tabindex="1">Early</button>' +
    '<button id="middle" tabindex="3">Middle</button><button id="late" tabindex="5">Late</button></div>' +
    '<button id="page-before" tabindex="2">Before</button><button id="page-after" tabindex="4">After</button>');
    el('middle').focus()`);
  await tab('page-after');
  await evaluate(`el('middle').focus()`);
  await tab('page-before', true);
  await evaluate(`trap.setOptions(true, false); el('middle').focus()`);
  await tab('early');
  await evaluate(`el('middle').focus()`);
  await tab('late', true);

  // Unmounting drops DOM focus; invoking the same cleanup repairs the opener.
  await evaluate(`fixture('<button id="opener">Open</button><div id="panel" tabindex="-1">Read only</div>');
    el('opener').focus(); trap.setOptions(true, false); el('panel').focus()`);
  assert.equal(await evaluate('trap.focusFirst()'), false);
  await tab('panel');
  await tab('panel', true);
  assert.equal(await evaluate(`el('panel').remove(); trap.setOptions(false, false); active()`), 'opener');

  // A trigger-focused combobox must remain blurred when light-dismiss closes
  // its popup, rather than being refocused and unable to reopen via focus.
  await evaluate(`fixture('<input id="combobox" role="combobox" aria-controls="panel" aria-expanded="true">' +
    '<div id="panel" role="listbox"><div role="option">Result</div></div>' +
    '<p id="dismiss">Outside light dismissal</p>');
    window.reopenCount = 0;
    const combo = el('combobox');
    combo.addEventListener('focus', () => ++window.reopenCount);
    combo.focus(); trap.setOptions(true, false);
    el('dismiss').addEventListener('click', () => trap.setOptions(false, false));`);
  await click('dismiss');
  assert.deepEqual(await evaluate('[active(), reopenCount]'), ['BODY', 1]);
  await click('combobox');
  assert.deepEqual(await evaluate('[active(), reopenCount]'), ['combobox', 2]);

  // Exercise the real Rust/Dioxus bridge once the example is registered in the showcase.
  if (process.env.USE_FOCUS_TRAP_SHOWCASE_URL) {
    await send('Page.navigate', {url: process.env.USE_FOCUS_TRAP_SHOWCASE_URL});
    await waitFor(`document.getElementById('focus-trap-trigger')`);
    await evaluate(`window.el = id => document.getElementById(id);
      window.active = () => document.activeElement.id;`);
    const open = async () => {
      await click('focus-trap-trigger');
      await waitFor(`active() === 'focus-trap-input'`);
    };
    const closed = () => waitFor(`!el('focus-trap-panel') && active() === 'focus-trap-trigger'`);
    await open();
    await tab('focus-trap-save', true);
    await tab('focus-trap-input');
    await press('Escape', 27);
    await closed();
    await open();
    await evaluate(`el('focus-trap-input').select()`);
    await send('Input.insertText', {text: 'Revised guide'});
    await click('focus-trap-save');
    await closed();
    assert.equal(await evaluate(`el('focus-trap-title').textContent`), 'Revised guide');
    await open();
    await click('focus-trap-cancel');
    await closed();
  }

  assert.deepEqual(exceptions, []);
  console.log('useFocusTrap: activation, keyboard boundaries, outside clicks and focus restoration');
});
