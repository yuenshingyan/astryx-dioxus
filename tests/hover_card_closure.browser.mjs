import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Run against the real WASM showcase. No controller code is reproduced here.
await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8266'});
  await waitFor("document.getElementById('hover-card-policy-examples')");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
  const root = id => `document.getElementById(${JSON.stringify(id)})`;
  const surface = id => `${root(id)}.querySelector('.astryx-hover-card')`;
  const open = id => `${surface(id)}.matches(':popover-open')`;
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key:'Escape', code:'Escape', windowsVirtualKeyCode:27});
    }
  };
  const closedAfterFocus = async id => {
    await pause(400);
    assert.equal(await evaluate(open(id)), false, `${id}: focus must not reveal`);
  };

  // Auto ignores descendants of a non-tab-stop wrapper; always accepts them.
  for (const mode of ['auto', 'always', 'never']) {
    const id = `hover-focus-${mode}`;
    await evaluate(`${root(id)}.querySelector('button').focus()`);
    if (mode === 'always') {
      await waitFor(open(id));
      await escape();
      await waitFor(`!${open(id)}`);
    } else await closedAfterFocus(id);
    await evaluate('document.activeElement.blur()');
  }
  // A roving composite changes tabindex AFTER listeners attach. ArrowRight
  // promotes the wrapper, then moves focus inside it; auto must re-read it.
  await evaluate(`(() => {
    const wrapper = ${root('hover-focus-auto')}.querySelector('.astryx-hover-card__anchor').firstElementChild;
    wrapper.addEventListener('keydown', event => {
      if (event.key === 'ArrowRight') {
        wrapper.tabIndex = 0;
        wrapper.querySelector('button').focus();
      }
    });
    wrapper.focus();
  })()`);
  await waitFor(open('hover-focus-auto'));
  await escape();
  await waitFor(`!${open('hover-focus-auto')}`);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key:'ArrowRight', code:'ArrowRight', windowsVirtualKeyCode:39});
  }
  await waitFor(open('hover-focus-auto'));
  assert.equal(await evaluate(`${root('hover-focus-auto')}.querySelector('.astryx-hover-card__anchor').firstElementChild.tabIndex`), 0);
  await escape();
  await waitFor(`!${open('hover-focus-auto')}`);
  await evaluate('document.activeElement.blur()');
  await evaluate(`${root('hover-focus-never')}.querySelector('.astryx-hover-card__anchor').firstElementChild.focus()`);
  await closedAfterFocus('hover-focus-never');
  await evaluate('document.activeElement.blur()');

  await send('Emulation.setTouchEmulationEnabled', {enabled:true, maxTouchPoints:1});
  const tap = async (id, selector = 'button') => {
    const point = await evaluate(`(() => {
      const button = ${root(id)}.querySelector(${JSON.stringify(selector)});
      button.scrollIntoView({block:'center'});
      const r = button.getBoundingClientRect();
      return {x:r.x+r.width/2, y:r.y+r.height/2};
    })()`);
    await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[{...point, id:1}]});
    await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  };
  for (const mode of ['auto', 'tap', 'none']) {
    const id = `hover-touch-${mode}`;
    await evaluate(`${root(id)}.querySelector('button').addEventListener('click', event => {
      event.currentTarget.dataset.clicks = String(Number(event.currentTarget.dataset.clicks ?? 0) + 1);
    })`);
    await tap(id);
    await waitFor(`${root(id)}.querySelector('button').dataset.clicks === '1'`);
    if (mode === 'tap') {
      await waitFor(open(id));
      await tap(id);
      await waitFor(`!${open(id)}`);
    } else {
      await pause(400);
      assert.equal(await evaluate(open(id)), false, `${mode}: working control retains tap`);
    }
  }
  await evaluate(`${root('hover-touch-auto')}.querySelector('button').setAttribute('aria-disabled', 'true')`);
  await tap('hover-touch-auto');
  await waitFor(open('hover-touch-auto'));
  await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[{x:1, y:1, id:1}]});
  await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  await waitFor(`!${open('hover-touch-auto')}`);
  await evaluate(`${root('hover-touch-none')}.querySelector('button').setAttribute('aria-disabled', 'true')`);
  await tap('hover-touch-none');
  await pause(400);
  assert.equal(await evaluate(open('hover-touch-none')), false, 'none also ignores disabled-control taps');
  await tap('hover-indication-auto', '[data-hover-text]');
  await waitFor(open('hover-indication-auto'));
  await tap('hover-indication-auto', '[data-hover-text]');
  await waitFor(`!${open('hover-indication-auto')}`);
  await send('Emulation.setTouchEmulationEnabled', {enabled:false});
  // Ending CDP touch emulation does not emit a DOM input event. Resume
  // keyboard modality before focus assertions; touch-origin focus is ignored.
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key:'Shift', code:'ShiftLeft', windowsVirtualKeyCode:16});
  }

  // Computed decoration verifies the policy, NOT pinned visual parity.
  for (const mode of ['auto', 'true', 'false']) {
    const result = await evaluate(`(() => {
      const anchors = ${root(`hover-indication-${mode}`)}.querySelectorAll('.astryx-hover-card__anchor');
      const text = getComputedStyle(anchors[0]);
      const element = getComputedStyle(anchors[1].firstElementChild);
      return {line:text.textDecorationLine, style:text.textDecorationStyle, elementLine:element.textDecorationLine};
    })()`);
    assert.equal(result.line, mode === 'false' ? 'none' : 'underline', mode);
    if (mode !== 'false') assert.equal(result.style, 'dashed', mode);
    assert.equal(result.elementLine, 'none', `${mode}: element retains its own styling`);
  }
  // Default timers are measured from delivery of the actual trigger event to
  // the popover toggle, not inferred from data attributes or Node sleep time.
  for (const enabled of [true, false]) {
    const id = `hover-closure-enabled-${enabled}`;
    await evaluate(`(() => {
      const trigger = ${root(id)}.querySelector('button');
      const card = ${surface(id)};
      window.hoverClosureTimes = {};
      card.addEventListener('beforetoggle', event => {
        window.hoverClosureTimes[event.newState] = performance.now();
      });
      window.hoverClosureTimes.enter = performance.now();
      trigger.dispatchEvent(new PointerEvent('pointerenter', {pointerType:'mouse'}));
    })()`);
    if (enabled) {
      await waitFor(open(id));
      const elapsed = await evaluate('hoverClosureTimes.open - hoverClosureTimes.enter');
      assert.ok(elapsed >= 290, `default show must wait 300ms (10ms clock tolerance): ${elapsed}`);
      await evaluate(`(() => {
        window.hoverClosureTimes.leave = performance.now();
        ${root(id)}.querySelector('button').dispatchEvent(new PointerEvent('pointerleave', {pointerType:'mouse'}));
      })()`);
      await waitFor(`!${open(id)}`);
      const hiddenAfter = await evaluate('hoverClosureTimes.closed - hoverClosureTimes.leave');
      assert.ok(hiddenAfter >= 190, `default hide must wait 200ms (10ms clock tolerance): ${hiddenAfter}`);
    } else {
      await pause(400);
      assert.equal(await evaluate(open(id)), false, 'isEnabled=false suppresses hover');
      await evaluate(`${root(id)}.querySelector('button').focus()`);
      await pause(400);
      assert.equal(await evaluate(open(id)), false, 'isEnabled=false suppresses focus');
      await evaluate('document.activeElement.blur()');
    }
  }

  for (const [kind, text] of [['text', 'Text'], ['number', '42'], ['mixed', 'Edited 42']]) {
    const id = `hover-closure-${kind}`;
    const anchor = `${root(id)}.querySelector('.astryx-hover-card__anchor')`;
    assert.equal(await evaluate(`${anchor}.tagName`), 'SPAN', kind);
    assert.equal(await evaluate(`${anchor}.tabIndex`), 0, kind);
    assert.equal(await evaluate(`getComputedStyle(${anchor}).display`), 'inline', kind);
    assert.equal(await evaluate(`${anchor}.textContent.trim()`), text, `${kind}: holes render nothing`);
    await evaluate(`${anchor}.focus()`);
    await waitFor(open(id));
    assert.equal(await evaluate(`${surface(id)}.getAttribute('role')`), 'group');
    assert.equal(await evaluate(`${surface(id)}.hasAttribute('aria-label')`), false);
    assert.ok(await evaluate(`!!${surface(id)}.querySelector('strong')`), 'rich content retained');
    await escape();
    await waitFor(`!${open(id)}`);
    await evaluate('document.activeElement.blur()');
  }

  const firstId = 'hover-closure-first-element';
  const firstAnchor = `${root(firstId)}.querySelector('.astryx-hover-card__anchor')`;
  assert.equal(await evaluate(`getComputedStyle(${firstAnchor}).display`), 'contents');
  await evaluate(`${firstAnchor}.children[1].focus()`);
  await pause(400);
  assert.equal(await evaluate(open(firstId)), false, 'second element is not wired');
  await evaluate(`${firstAnchor}.firstElementChild.focus()`);
  await waitFor(open(firstId));
  assert.equal(await evaluate(`${surface(firstId)}.getAttribute('role')`), 'dialog');
  assert.equal(await evaluate(`${surface(firstId)}.getAttribute('aria-label')`), 'Supplementary profile');
  assert.ok(await evaluate(`!!${surface(firstId)}.querySelector('strong') && !!${surface(firstId)}.querySelector('p')`));
  await escape();
  await waitFor(`!${open(firstId)}`);
  assert.deepEqual(exceptions, []);
  console.log('HoverCard closure: focus arrival/roving, touch modes, text-only indication');
});
