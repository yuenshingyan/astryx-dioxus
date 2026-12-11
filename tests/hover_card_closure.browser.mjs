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
  assert.deepEqual(exceptions, []);
  console.log('HoverCard closure: focus arrival/roving, touch modes, text-only indication');
});
