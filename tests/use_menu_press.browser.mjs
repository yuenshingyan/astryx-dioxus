import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/hooks/use_menu_press/menu_press.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const {frameTree} = await send('Page.getFrameTree');
  await send('Page.setDocumentContent', {frameId: frameTree.frame.id, html: `<!doctype html>
    <style>
      #trigger-box { position: absolute; left: 20px; top: 20px; }
      #trigger-box.scroll { height: 50px; overflow: auto; }
      #trigger-box.scroll::after { content: ''; display: block; height: 200px; }
      #menu { position: absolute; top: 100px; left: 20px; width: 200px; touch-action: pinch-zoom; }
      #menu.scroll, .scroll #inner { max-height: 160px; overflow-y: auto; }
      #menu.scroll { touch-action: pan-y pinch-zoom; overscroll-behavior: contain; }
      #menu button, #menu [role=separator], #menu h4 { display: block; box-sizing: border-box; height: 40px; margin: 0; width: 100%; }
      #outside { position: absolute; left: 300px; top: 100px; }
    </style>
    <div id="trigger-box"><button id="trigger">Actions</button></div>
    <div id="menu" role="menu" tabindex="-1" data-astryx-menu-press hidden><div id="inner">
      <button id="a" role="menuitem">A</button>
      <h4 id="heading">Heading</h4><div id="divider" role="separator"></div>
      <button id="disabled" role="menuitem" aria-disabled="true">Disabled</button>
      <button id="b" role="menuitem"><span>B</span></button>
      <button id="c" role="menuitem">C</button>
    </div></div>
    <button id="outside">Outside</button>`});
  await evaluate(`(async () => {
    const {MenuPressController, isMenuPressActivation} = await import(${JSON.stringify(moduleUrl)});
    const byId = id => document.getElementById(id);
    const menu = byId('menu'), trigger = byId('trigger');
    const model = new MenuPressController();
    const selector = '[role=menuitem]:not([aria-disabled=true])';
    model.setMenu(menu);
    model.setTrigger(trigger);
    window.f = {model, menu, trigger, actions: [], opens: [], clicks: [], highlights: [], dismisses: 0};
    f.configure = (enabled = true, delay) => model.configure(selector, enabled, delay);
    f.configure();
    const open = kind => {
      f.opens.push(kind);
      menu.hidden = !menu.hidden;
      return !menu.hidden;
    };
    const dismiss = () => { f.dismisses++; menu.hidden = true; };
    f.callbacks = ({highlight, activate, scroller} = {}) => model.setCallbacks(open, highlight, activate, dismiss, scroller);
    f.callbacks();
    trigger.addEventListener('click', () => {
      f.clicks.push(model.isTriggerClickFromPress());
      if (!model.isTriggerClickFromPress()) menu.hidden = !menu.hidden;
    });
    menu.addEventListener('click', event => {
      f.actions.push([event.target.closest('[role=menuitem]')?.id, isMenuPressActivation(), event.button,
        event.shiftKey, event.ctrlKey, event.altKey, event.metaKey, event.detail]);
    });
    f.focus = () => [document.activeElement.id, document.activeElement.matches(':focus-visible')];
    const focus = byId('a').focus;
    byId('a').focus = function (options) { f.focusOptions = options; focus.call(this, options); };
    menu.focus = function (options) { f.rootFocusOptions = options; focus.call(this, options); };
    f.point = id => {
      const {x, y, height} = byId(id).getBoundingClientRect();
      return {x: Math.round(x + 10), y: Math.round(y + height / 2)};
    };
    f.pointer = (type, target, {id = 7, kind = 'touch', at = target, dx = 0, dy = 0, ...props} = {}) => {
      const {x, y} = f.point(at);
      const event = new PointerEvent(type, {pointerId: id, isPrimary: true, pointerType: kind, button: 0,
        clientX: x + dx, clientY: y + dy, bubbles: true, cancelable: true, ...props});
      byId(target).dispatchEvent(event);
      return event.defaultPrevented;
    };
    f.click = (id, detail = 1) => byId(id).dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, detail}));
    f.touch = (type, id) => {
      const touch = new Touch({identifier: id, target: byId('a')});
      return byId('a').dispatchEvent(new TouchEvent(type, {changedTouches: [touch], bubbles: true, cancelable: true}));
    };
    f.context = () => trigger.dispatchEvent(new MouseEvent('contextmenu', {bubbles: true, cancelable: true}));
  })()`);

  const mouse = async (type, id) => {
    const point = await evaluate(`f.point(${JSON.stringify(id)})`);
    await send('Input.dispatchMouseEvent', {type, ...point, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: 1,
      buttons: type === 'mouseReleased' ? 0 : 1});
  };
  await mouse('mousePressed', 'trigger');
  assert.equal(await evaluate('f.menu.hidden'), false, 'mouse opens before lift');
  await mouse('mouseMoved', 'a');
  assert.deepEqual(await evaluate('f.focus()'), ['a', false], 'pointer focus has no visible keyboard ring');
  assert.equal(await evaluate('f.focusOptions.preventScroll'), true);
  for (const chrome of ['heading', 'divider', 'disabled']) {
    await mouse('mouseMoved', 'a');
    assert.equal(await evaluate('f.focus()[0]'), 'a');
    await mouse('mouseMoved', chrome);
    assert.deepEqual(await evaluate('f.focus()'), ['menu', false], `${chrome} clears an enabled-row highlight`);
    assert.equal(await evaluate('f.rootFocusOptions.preventScroll'), true,
      `${chrome}: null highlight focuses the root with preventScroll`);
  }
  await mouse('mouseMoved', 'b');
  await mouse('mouseReleased', 'b');
  assert.deepEqual(await evaluate('f.actions'), [['b', true, 0, false, false, false, false, 0]]);

  await mouse('mousePressed', 'trigger');
  assert.equal(await evaluate('f.menu.hidden'), true, 'false result closed on press');
  await mouse('mouseReleased', 'trigger');
  assert.deepEqual(await evaluate('f.clicks'), [true], 'real trigger click is flagged and does not reopen');
  assert.equal(await evaluate('f.menu.hidden'), true);
  await evaluate('f.trigger.click()');
  assert.deepEqual(await evaluate('f.clicks'), [true, false], 'non-pointer click still opens');
  await mouse('mousePressed', 'trigger');
  await evaluate('f.model.cancel()');
  await mouse('mouseReleased', 'trigger');
  assert.deepEqual(await evaluate('[f.clicks.at(-1), f.menu.hidden]'), [true, true],
    'cancel detaches tracking without forgetting the trigger press already closed the menu');
  await evaluate('f.trigger.click()');

  assert.deepEqual(await evaluate(`(() => {
    f.pointer('pointerdown', 'a');
    f.touch('touchstart', 42);
    f.pointer('pointermove', 'a', {at: 'b', id: 8});
    const foreignFocus = f.focus()[0];
    f.pointer('pointermove', 'a', {at: 'b'});
    const scrubFocus = f.focus()[0];
    f.pointer('pointerup', 'a', {at: 'c', button: 1, ctrlKey: true, altKey: true, metaKey: true, shiftKey: true});
    const unrelatedLift = f.touch('touchend', 43);
    const strayClick = f.click('a');
    return [foreignFocus, scrubFocus, unrelatedLift, strayClick, f.actions.at(-1), f.actions.length];
  })()`), ['a', 'b', true, false, ['c', true, 1, true, true, true, true, 0], 2],
  'same ID tracks beyond the origin and release hit wins; stray click never acts');
  assert.deepEqual(await evaluate(`(() => {
    f.pointer('pointerdown', 'a');
    f.touch('touchstart', 99);
    f.pointer('pointerup', 'a', {at: 'outside'});
    return [f.touch('touchend', 99), f.menu.hidden, f.dismisses, f.actions.length];
  })()`), [false, false, 0, 2], 'only the claimed touchend is canceled; touch outside leaves the menu open');
  await mouse('mousePressed', 'a');
  await mouse('mouseMoved', 'outside');
  await mouse('mouseReleased', 'outside');
  assert.deepEqual(await evaluate('[f.menu.hidden, f.dismisses, f.actions.length]'), [true, 1, 2]);

  assert.deepEqual(await evaluate(`(() => {
    f.pointer('pointerdown', 'trigger', {kind: 'pen'});
    const openedWhileDown = !f.menu.hidden;
    const hasContextMenu = f.context();
    f.pointer('pointermove', 'trigger', {kind: 'pen', at: 'a'});
    f.pointer('pointermove', 'trigger', {kind: 'pen', at: 'a', dx: 9});
    const beforeHandoff = f.focus()[0];
    f.pointer('pointermove', 'trigger', {kind: 'pen', at: 'a', dx: 10});
    f.pointer('pointerup', 'trigger', {kind: 'pen', at: 'a', dx: 10});
    return [openedWhileDown, hasContextMenu, beforeHandoff !== 'a', f.opens.at(-1), f.actions.at(-1)[0]];
  })()`), [true, false, true, 'pen', 'a'], 'pen opens immediately and only picks after a 10px handoff');

  await evaluate(`f.menu.hidden = true; document.getElementById('trigger-box').className = 'scroll'`);
  assert.deepEqual(await evaluate(`(() => {
    f.pointer('pointerdown', 'trigger');
    const waits = f.menu.hidden;
    f.pointer('pointerup', 'trigger');
    f.click('trigger');
    return [waits, !f.menu.hidden, f.clicks.at(-1)];
  })()`), [true, true, false], 'a tap released during the content-touch delay keeps its click');
  assert.equal(await evaluate(`f.menu.hidden = true; f.pointer('pointerdown', 'trigger'); f.menu.hidden`), true);
  await waitFor('!f.menu.hidden');
  await evaluate(`f.pointer('pointerup', 'trigger'); f.touch('touchend', 7); f.menu.hidden = true`);
  assert.equal(await evaluate(`f.pointer('pointerdown', 'trigger'); f.pointer('pointercancel', 'trigger'); f.menu.hidden`), true);

  // Install a long delay in the scroller and then a short override outside it.
  // Observe scheduling synchronously so timer thresholds don't depend on CDP round trips.
  assert.deepEqual(await evaluate(`(() => {
    const scheduled = [], set = window.setTimeout;
    window.setTimeout = (fire, delay) => { scheduled.push(delay); return set(fire, delay); };
    try {
      f.pointer('pointerdown', 'trigger'); f.pointer('pointercancel', 'trigger');
      f.configure(true, 525);
      f.pointer('pointerdown', 'trigger'); f.pointer('pointercancel', 'trigger');
      document.getElementById('trigger-box').className = '';
      f.configure(true, 30);
      f.pointer('pointerdown', 'trigger');
      const waited = f.menu.hidden;
      return [scheduled, waited];
    } finally { window.setTimeout = set; }
  })()`), [[150, 525, 30], true]);
  await waitFor('!f.menu.hidden');
  await evaluate(`f.pointer('pointermove', 'trigger', {at: 'b'}); f.pointer('pointerup', 'trigger', {at: 'b'}); f.touch('touchend', 7)`);
  assert.equal(await evaluate('f.actions.at(-1)[0]'), 'b', 'explicit delay uses the settled drag model');

  // Exercise both finger-like pointer types and both scroll contexts. Capture
  // only the opening timer so threshold assertions need no wall-clock sleeps.
  for (const kind of ['touch', 'pen']) {
    for (const scroll of [false, true]) {
      for (const delay of [undefined, 0, 525]) {
        const expectedDelay = delay ?? (scroll ? 150 : 0);
        assert.deepEqual(await evaluate(`(() => {
          f.model.cancel(); f.menu.hidden = true;
          document.getElementById('trigger-box').className = ${JSON.stringify(scroll ? 'scroll' : '')};
          f.configure(true, ${delay});
          const scheduled = [], set = window.setTimeout;
          let fire;
          window.setTimeout = (callback, ms) => {
            scheduled.push(ms); fire = callback; return set(callback, ms);
          };
          const before = f.opens.length;
          try { f.pointer('pointerdown', 'trigger', {kind: '${kind}'}); }
          finally { window.setTimeout = set; }
          const hiddenBeforeTimer = f.menu.hidden;
          if (fire) fire();
          const result = [scheduled, hiddenBeforeTimer, f.menu.hidden,
            f.opens.length - before, f.opens.at(-1)];
          f.model.cancel();
          return result;
        })()`), [expectedDelay ? [expectedDelay] : [], expectedDelay > 0, false, 1, kind],
        `${kind}: scroll=${scroll}, delay=${delay}: opens once while held at the selected delay`);
      }

      assert.deepEqual(await evaluate(`(() => {
        f.menu.hidden = true; f.configure(true, 525);
        const before = f.opens.length;
        f.pointer('pointerdown', 'trigger', {kind: '${kind}'});
        f.pointer('pointerup', 'trigger', {kind: '${kind}'});
        f.click('trigger');
        return [f.opens.length - before, f.menu.hidden, f.clicks.at(-1)];
      })()`), [0, false, false], `${kind}: early release opens by unclaimed click in scroll=${scroll}`);
    }

    for (const distance of [9, 10]) {
      assert.deepEqual(await evaluate(`(() => {
        f.menu.hidden = true; f.configure();
        document.getElementById('trigger-box').className = '';
        f.trigger.focus();
        const before = f.actions.length;
        f.pointer('pointerdown', 'trigger', {kind: '${kind}'});
        f.pointer('pointermove', 'trigger', {kind: '${kind}', at: 'a'});
        f.pointer('pointermove', 'trigger', {kind: '${kind}', at: 'a', dx: ${distance}});
        const focused = f.focus()[0];
        f.pointer('pointerup', 'trigger', {kind: '${kind}', at: 'a', dx: ${distance}});
        return [focused, f.actions.length - before];
      })()`), [distance === 10 ? 'a' : 'trigger', distance === 10 ? 1 : 0],
      `${kind}: default handoff at ${distance}px controls highlight and release activation`);
    }

    assert.deepEqual(await evaluate(`(() => {
      f.menu.hidden = true; f.configure();
      const box = document.getElementById('trigger-box'); box.className = 'scroll';
      const before = f.opens.length, set = window.setTimeout;
      let fire;
      window.setTimeout = (callback, ms) => { fire = callback; return set(callback, ms); };
      try { f.pointer('pointerdown', 'trigger', {kind: '${kind}'}); }
      finally { window.setTimeout = set; }
      box.dispatchEvent(new Event('scroll'));
      fire();
      f.pointer('pointerup', 'trigger', {kind: '${kind}'});
      box.className = '';
      return [f.menu.hidden, f.opens.length - before];
    })()`), [true, 0], `${kind}: ancestor scrolling cancels the content-touch hold even if its callback arrives late`);
  }
  await evaluate('f.configure(); f.menu.hidden = false');

  assert.deepEqual(await evaluate(`(() => {
    f.menu.setAttribute('role', 'listbox');
    f.trigger.setAttribute('role', 'combobox');
    f.trigger.setAttribute('aria-controls', 'menu');
    for (const id of ['a', 'b', 'c']) document.getElementById(id).setAttribute('role', 'option');
    f.model.configure('[role=option]', true);
    f.callbacks({highlight: row => {
      f.highlights.push(row?.id ?? null);
      if (row) f.trigger.setAttribute('aria-activedescendant', row.id);
      else f.trigger.removeAttribute('aria-activedescendant');
    }, activate: (row, release) => f.highlights.push([row.id, release.pointerType])});
    f.trigger.focus();
    f.pointer('pointerdown', 'a');
    f.pointer('pointermove', 'a', {at: 'divider'});
    f.pointer('pointermove', 'a', {at: 'b'});
    f.pointer('pointerup', 'a', {at: 'b'});
    f.touch('touchend', 7);
    return [f.focus()[0], f.trigger.getAttribute('aria-activedescendant'), f.highlights];
  })()`), ['trigger', 'b', ['a', null, 'b', ['b', 'touch']]], 'custom callbacks can keep DOM focus on a combobox');
  await mouse('mousePressed', 'b');
  assert.equal(await evaluate('f.focus()[0]'), 'trigger', 'native mousedown cannot move listbox focus');
  await mouse('mouseReleased', 'b');
  assert.deepEqual(await evaluate(`[f.menu.getAttribute('role'), f.trigger.getAttribute('role'),
    f.trigger.getAttribute('aria-controls'), document.getElementById('b').getAttribute('role'), f.focus()[0]]`),
  ['listbox', 'combobox', 'menu', 'option', 'trigger'],
  'aria-activedescendant listbox callbacks preserve combobox DOM focus through native press and release');
  await evaluate(`(() => {
    f.menu.setAttribute('role', 'menu'); f.trigger.removeAttribute('role'); f.trigger.removeAttribute('aria-controls');
    f.trigger.removeAttribute('aria-activedescendant');
    for (const id of ['a', 'b', 'c']) document.getElementById(id).setAttribute('role', 'menuitem');
    f.configure();
  })()`);

  assert.deepEqual(await evaluate(`(() => {
    f.configure(false); f.menu.hidden = true;
    const before = f.opens.length;
    f.pointer('pointerdown', 'trigger', {kind: 'mouse'});
    f.pointer('pointerup', 'trigger', {kind: 'mouse'});
    const disabled = f.opens.length === before && f.menu.hidden;
    f.menu.hidden = false; f.configure(); f.highlights.length = 0;
    f.pointer('pointerdown', 'a');
    f.model.cancel();
    f.pointer('pointerup', 'a', {at: 'b'});
    f.pointer('pointerdown', 'a');
    f.pointer('pointerdown', 'b', {id: 8, isPrimary: false});
    f.pointer('pointerup', 'a', {at: 'b'});
    return [disabled, f.highlights];
  })()`), [true, ['a', 'a', null]], 'cancel and a second pointer end tracking without acting');

  // Closure 05–08: compare outcomes against per-gesture baselines so these
  // cases do not depend on action totals from the opening/handoff tests.
  for (const kind of ['mouse', 'touch', 'pen']) {
    assert.deepEqual(await evaluate(`(() => {
      f.model.cancel(); f.callbacks(); f.configure(false); f.menu.hidden = true;
      const before = [f.opens.length, f.actions.length, f.dismisses];
      f.pointer('pointerdown', 'trigger', {kind: '${kind}'});
      f.pointer('pointerup', 'trigger', {kind: '${kind}', at: 'b'});
      const triggerStayedClosed = f.menu.hidden;
      f.menu.hidden = false; f.trigger.focus();
      f.pointer('pointerdown', 'a', {kind: '${kind}'});
      f.pointer('pointermove', 'a', {kind: '${kind}', at: 'b'});
      f.pointer('pointerup', 'a', {kind: '${kind}', at: 'outside'});
      return [triggerStayedClosed, f.menu.hidden, f.focus()[0],
        f.opens.length - before[0], f.actions.length - before[1], f.dismisses - before[2]];
    })()`), [true, false, 'trigger', 0, 0, 0],
    `${kind}: isEnabled=false disables trigger opening, menu highlight, activation and dismissal`);

    assert.deepEqual(await evaluate(`(() => {
      f.configure(); f.menu.hidden = false;
      const before = [f.actions.length, f.dismisses];
      f.pointer('pointerdown', 'a', {kind: '${kind}'});
      const focused = f.focus()[0];
      f.configure(false);
      f.pointer('pointerup', 'a', {kind: '${kind}', at: 'b'});
      return [focused, f.actions.length - before[0], f.dismisses - before[1]];
    })()`), ['a', 0, 0], `${kind}: disabling a live enabled gesture cancels release activation`);

    for (const destination of ['outside', 'divider', 'disabled', 'trigger', 'b']) {
      assert.deepEqual(await evaluate(`(() => {
        f.configure(); f.menu.hidden = false;
        const before = [f.actions.length, f.dismisses];
        f.pointer('pointerdown', 'a', {kind: '${kind}', shiftKey: true});
        f.pointer('pointerup', 'a', {kind: '${kind}', at: '${destination}',
          button: 2, ctrlKey: true, altKey: true, metaKey: true, shiftKey: false});
        return [f.menu.hidden, f.actions.length - before[0], f.dismisses - before[1],
          f.actions.length > before[0] ? f.actions.at(-1) : null];
      })()`), [kind === 'mouse' && destination === 'outside', destination === 'b' ? 1 : 0,
        kind === 'mouse' && destination === 'outside' ? 1 : 0,
        destination === 'b' ? ['b', true, 2, false, true, true, true, 0] : null],
      `${kind}: release at ${destination} determines action/dismissal, with release rather than down modifiers`);
    }
  }

  // Closure 09–12: dispatch on a node outside the menu, not merely on the
  // original row with changed coordinates. Only the claimed pointer may act.
  assert.deepEqual(await evaluate(`(() => {
    f.model.cancel(); f.configure(); f.callbacks(); f.menu.hidden = false;
    const before = f.actions.length;
    f.pointer('pointerdown', 'a');
    f.pointer('pointermove', 'outside', {id: 88, at: 'b'});
    f.pointer('pointerup', 'outside', {id: 88, at: 'b'});
    const foreign = [f.focus()[0], f.actions.length - before];
    f.pointer('pointermove', 'outside', {at: 'b'});
    const tracked = f.focus()[0];
    f.pointer('pointerup', 'outside', {at: 'b'});
    const syntheticClickPassed = f.click('a');
    const result = [foreign, tracked, f.actions.length - before,
      f.actions.at(-1).slice(0, 2), syntheticClickPassed];
    return [...result, f.click('a', 0), f.actions.at(-1).slice(0, 2)];
  })()`), [['a', 0], 'b', 1, ['b', true], false, true, ['a', false]],
  'document capture follows off-row events by pointerId; one marked action, no stray click, unmarked detail-zero click');

  assert.deepEqual(await evaluate(`(() => {
    const before = f.actions.length;
    f.pointer('pointerdown', 'a'); f.touch('touchstart', 71);
    f.pointer('pointerup', 'outside', {at: 'b'});
    return [f.touch('touchend', 72), f.touch('touchend', 71), f.actions.length - before,
      f.actions.at(-1).slice(0, 2)];
  })()`), [true, false, 1, ['b', true]],
  'after activation only the claimed touchend is canceled to prevent a compatibility click');

  for (const kind of ['mouse', 'touch', 'pen']) {
    assert.deepEqual(await evaluate(`(() => {
      f.model.cancel(); f.menu.hidden = false;
      const before = [f.actions.length, f.dismisses];
      f.pointer('pointerdown', 'a', {kind: '${kind}'});
      f.menu.hidden = true; f.model.cancel();
      f.pointer('pointermove', 'outside', {kind: '${kind}', at: 'b'});
      f.pointer('pointerup', 'outside', {kind: '${kind}'});
      return [f.actions.length - before[0], f.dismisses - before[1], f.menu.hidden];
    })()`), [0, 0, true], `${kind}: host close plus cancel detaches document tracking without action or dismissal`);
  }

  await evaluate(`(() => {
    f.menu.hidden = false;
    const inner = document.getElementById('inner');
    for (let i = 0; i < 12; i++) {
      const row = document.createElement('button');
      row.setAttribute('role', 'menuitem'); row.textContent = 'Row ' + i; inner.append(row);
    }
    f.menu.className = 'scroll';
    inner.style.maxHeight = 'none';
    inner.style.overflow = 'visible';
    f.callbacks();
    f.pointer('pointerdown', 'a', {kind: 'mouse'});
    f.pointer('pointermove', 'a', {kind: 'mouse', dy: 133});
  })()`);
  await waitFor('f.menu.scrollTop > 12');
  const stopped = await evaluate(`f.model.cancel(); f.menu.scrollTop`);
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.equal(await evaluate('f.menu.scrollTop'), stopped, 'cancel stops default edge autoscroll');
  await evaluate(`(() => {
    const inner = document.getElementById('inner');
    f.inner = inner;
    f.menu.scrollTop = 0;
    inner.style.maxHeight = '160px';
    inner.style.overflowY = 'auto';
    inner.scrollTop = 150;
    f.callbacks({scroller: () => inner});
    f.pointer('pointerdown', 'menu', {kind: 'mouse', dy: -70});
  })()`);
  await waitFor('f.inner.scrollTop < 135');
  assert.equal(await evaluate('f.menu.scrollTop'), 0, 'custom scroller scrolls instead of the menu root');
  await evaluate(`f.model.cancel(); f.inner.scrollTop = 0; f.inner.style.maxHeight = 'none'; f.inner.style.overflow = 'visible'; f.callbacks()`);

  // Drive interval callbacks explicitly: the pointer remains held and still,
  // so every tick must scroll and re-hit-test without another pointermove.
  for (const custom of [false, true]) {
    for (const edge of ['top', 'bottom', 'center']) {
      assert.deepEqual(await evaluate(`(() => {
        f.model.cancel();
        f.menu.scrollTop = 0;
        f.inner.style.maxHeight = ${JSON.stringify(custom ? '160px' : 'none')};
        f.inner.style.overflowY = ${JSON.stringify(custom ? 'auto' : 'visible')};
        const scroller = ${custom ? 'f.inner' : 'f.menu'};
        scroller.scrollTop = 80;
        f.callbacks({scroller: ${custom ? '() => scroller' : 'undefined'},
          highlight: row => f.highlights.push(row ? row.id || row.textContent : null)});
        const rect = scroller.getBoundingClientRect();
        const y = ${edge === 'top' ? 'rect.top + 2' : edge === 'bottom' ? 'rect.bottom - 2' : '(rect.top + rect.bottom) / 2'};
        const x = rect.left + 10;
        const start = scroller.scrollTop;
        const set = window.setInterval, clear = window.clearInterval;
        let tick, scheduled = [], cleared = false;
        window.setInterval = (callback, ms) => { tick = callback; scheduled.push(ms); return 987654; };
        window.clearInterval = id => { if (id === 987654) cleared = true; else clear(id); };
        try {
          f.menu.dispatchEvent(new PointerEvent('pointerdown', {pointerId: 7, pointerType: 'mouse',
            isPrimary: true, button: 0, clientX: x, clientY: y, bubbles: true, cancelable: true}));
          const immediate = scroller.scrollTop - start;
          for (let i = 0; i < 8; i++) tick?.();
          const moved = scroller.scrollTop - start;
          const hit = document.elementFromPoint(x, y)?.closest('[role=menuitem]');
          const matchesHit = f.highlights.at(-1) === (hit?.id || hit?.textContent || null);
          f.model.cancel();
          return [scheduled, immediate, moved, matchesHit, cleared,
            ${custom ? 'f.menu.scrollTop === 0' : 'true'}];
        } finally { window.setInterval = set; window.clearInterval = clear; }
      })()`), [edge === 'center' ? [] : [16], edge === 'top' ? -6 : edge === 'bottom' ? 6 : 0,
        edge === 'top' ? -54 : edge === 'bottom' ? 54 : 0, true, edge !== 'center', true],
      `${custom ? 'custom scroller' : 'overflowing root'} ${edge}: held edge ticks re-hit-test, center stays still, cancel clears timer`);
    }
  }
  assert.deepEqual(await evaluate(`(() => {
    f.model.cancel(); f.menu.scrollTop = 0;
    f.inner.style.maxHeight = 'none'; f.inner.style.overflow = 'visible';
    f.callbacks({scroller: () => null});
    const set = window.setInterval, scheduled = [];
    window.setInterval = (callback, ms) => { scheduled.push(ms); return set(callback, ms); };
    try { f.pointer('pointerdown', 'menu', {kind: 'mouse', dy: 78}); f.model.cancel(); }
    finally { window.setInterval = set; }
    f.callbacks();
    return [scheduled, f.menu.scrollTop];
  })()`), [[], 0], 'explicit null scroller disables autoscroll even when the root overflows');

  assert.deepEqual(await evaluate(`(() => {
    f.menu.className = ''; f.callbacks();
    const set = window.setInterval, scheduled = [];
    window.setInterval = (callback, ms) => { scheduled.push(ms); return set(callback, ms); };
    try { f.pointer('pointerdown', 'menu', {kind: 'mouse', dy: f.menu.clientHeight / 2 - 2}); f.model.cancel(); }
    finally { window.setInterval = set; }
    return [f.menu.scrollHeight <= f.menu.clientHeight + 1, scheduled, f.menu.scrollTop];
  })()`), [true, [], 0], 'fitting root has no default autoscroller');

  assert.deepEqual(await evaluate(`(() => {
    const results = [];
    for (const scroll of [false, true]) {
      f.menu.className = scroll ? 'scroll' : '';
      const action = getComputedStyle(f.menu).touchAction;
      f.pointer('pointerdown', 'a');
      const touches = [new Touch({identifier: 7, target: f.menu}), new Touch({identifier: 8, target: f.menu})];
      const pan = new TouchEvent('touchmove', {touches: touches.slice(0, 1), bubbles: true, cancelable: true});
      const pinch = new TouchEvent('touchmove', {touches, bubbles: true, cancelable: true});
      f.menu.dispatchEvent(pan); f.menu.dispatchEvent(pinch);
      const before = f.actions.length;
      f.pointer('pointerdown', 'outside', {id: 8, isPrimary: false});
      f.pointer('pointerup', 'outside', {at: 'b'});
      results.push([action, pan.defaultPrevented, pinch.defaultPrevented, f.actions.length - before]);
    }
    return results;
  })()`), [['pinch-zoom', false, false, 0], ['pan-y pinch-zoom', false, false, 0]],
  'fitting/scrolling touch-action preserves browser arbitration; menu touches are not locked and a second pointer cancels picking');
  await evaluate('f.model.cancel(); f.menu.className = "scroll"; f.callbacks()');

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 2});
  const start = await evaluate('f.point("menu")');
  const touch = (type, points) => send('Input.dispatchTouchEvent', {type, touchPoints: points});
  const actionsBeforePan = await evaluate('f.actions.length');
  await touch('touchStart', [{...start, y: start.y + 15}]);
  await touch('touchMove', [{...start, y: start.y - 15}]);
  await touch('touchMove', [{...start, y: start.y - 55}]);
  await touch('touchEnd', []);
  await waitFor('f.menu.scrollTop > 12');
  assert.equal(await evaluate('f.actions.length'), actionsBeforePan, 'native pan scrolls rather than choosing a row');
  assert.deepEqual(await evaluate(`f.click('a', 0); f.actions.at(-1)`),
    ['a', false, 0, false, false, false, false, 0], 'a detail-zero non-press click still runs unmarked');
  assert.deepEqual(exceptions, []);
});

// Optional end-to-end check once the custom surfaces are registered in the showcase.
if (process.env.MENU_PRESS_SHOWCASE_URL) {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Page.navigate', {url: process.env.MENU_PRESS_SHOWCASE_URL});
    const trigger = 'document.getElementById("press-demo-trigger")';
    const menu = 'document.getElementById("press-demo-menu")';
    await waitFor(`${trigger} !== null`);
    await evaluate(`${trigger}.scrollIntoView({block: 'center'})`);
    const locate = expression => evaluate(`(() => {
      const {left, top, width, height} = ${expression}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2};
    })()`);
    const down = point => send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point,
      button: 'left', buttons: 1, clickCount: 1});
    const up = point => send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point,
      button: 'left', buttons: 0, clickCount: 1});
    const origin = await locate(trigger);
    await down(origin);
    await waitFor(`${trigger}.getAttribute('aria-expanded') === 'true'`);
    const row = await locate(`${menu}.querySelector('[role=menuitem]')`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...row, buttons: 1});
    await up(row);
    await waitFor(`document.querySelector('#use-menu-press-examples [role=status]').textContent === 'Renamed by press'`);
    assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'false');
    assert.deepEqual(exceptions, []);
  });
}
