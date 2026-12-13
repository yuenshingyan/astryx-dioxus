import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, pause, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8266'});
  await send('Page.bringToFront');
  const root = "document.getElementById('hover-hook-policy-probe')";
  const card = `${root}.querySelector('.astryx-hover-card')`;
  const scope = "document.getElementById('hover-hook-direction')";
  const trigger = `${scope}.firstElementChild`;
  const child = "document.getElementById('hover-hook-child')";
  const visible = `${card}.matches(':popover-open')`;
  await waitFor(`document.hasFocus() && ${root} && ${card} && ${trigger}.style.getPropertyValue('anchor-name')`);
  assert.deepEqual(await evaluate(`(() => {
    const d = ${card}.dataset;
    return [d.placement, d.alignment, d.hoverFocus, d.hoverDelay, d.hideDelay];
  })()`), ['above', 'center', 'auto', '300', '200']);
  assert.ok(await evaluate(`!${visible}`));
  const anchorName = await evaluate(`${trigger}.style.getPropertyValue('anchor-name')`);

  const hide = async () => {
    await evaluate(`document.activeElement?.blur(); document.getElementById('hover-hook-hide').click()`);
    await waitFor(`!${visible}`);
  };
  const focusMode = async mode => {
    await hide();
    await evaluate(`{ const select = document.getElementById('hover-hook-focus');
      select.value = '${mode}'; select.dispatchEvent(new Event('change', {bubbles:true})); }`);
    await waitFor(`${card}.dataset.hoverFocus === '${mode}'`);
  };
  const focusOpens = async (target, expected, context) => {
    await evaluate(`${target}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${target}`), `${context}: focus arrived`);
    if (expected) await waitFor(visible);
    else {
      await pause(400);
      assert.ok(await evaluate(`!${visible}`), `${context}: stays closed`);
    }
    await hide();
  };

  // Auto is evaluated on arrival, not when the hook first binds its listeners.
  await focusOpens(trigger, true, 'auto: direct programmatic focus with tabindex -1');
  await focusOpens(child, false, 'auto: descendant of non-tabstop trigger');
  await evaluate(`${child}.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowRight', bubbles:true}))`);
  await waitFor(`${trigger}.tabIndex === 0`);
  await focusOpens(child, true, 'auto: descendant after ArrowRight promotes roving tabstop');
  await evaluate(`${trigger}.tabIndex = -1`);
  await focusOpens(child, false, 'auto: descendant after live demotion');
  await focusMode('always');
  await focusOpens(child, true, 'always: descendant of non-tabstop trigger');
  await focusOpens(trigger, true, 'always: trigger itself');
  await focusMode('never');
  await focusOpens(child, false, 'never: descendant');
  await focusOpens(trigger, false, 'never: trigger itself');
  await focusMode('auto');

  // Timestamp the actual popover transitions, not merely the eventual DOM state.
  await evaluate(`${card}.addEventListener('beforetoggle', event => {
    window.__hookTransition = {state:event.newState, at:performance.now()};
  })`);
  const pointer = kind => `${trigger}.dispatchEvent(new PointerEvent('pointer${kind}', {pointerType:'mouse'}))`;
  for (const [openingDelay, leavingDelay] of [[300, 200], [650, 400]]) {
    if (openingDelay === 650) {
      await evaluate("document.getElementById('hover-hook-delays').click()");
      await waitFor(`${card}.dataset.hoverDelay === '650' && ${card}.dataset.hideDelay === '400'`);
    }
    await evaluate(`window.__hookTransition = null; window.__hookStart = performance.now(); ${pointer('enter')}`);
    await pause(80);
    assert.ok(await evaluate(`!${visible}`), `${openingDelay}ms opening does not happen immediately`);
    await waitFor(visible);
    let transition = await evaluate('({...window.__hookTransition, elapsed:window.__hookTransition.at - window.__hookStart})');
    assert.equal(transition.state, 'open');
    assert.ok(transition.elapsed >= openingDelay - 10, `opening waited ${transition.elapsed}ms, expected ${openingDelay}ms`);
    await evaluate(`window.__hookTransition = null; window.__hookStart = performance.now(); ${pointer('leave')}`);
    await pause(80);
    assert.ok(await evaluate(visible), `${leavingDelay}ms leaving delay keeps card open`);
    await waitFor(`!${visible}`);
    transition = await evaluate('({...window.__hookTransition, elapsed:window.__hookTransition.at - window.__hookStart})');
    assert.equal(transition.state, 'closed');
    assert.ok(transition.elapsed >= leavingDelay - 10, `leaving waited ${transition.elapsed}ms, expected ${leavingDelay}ms`);
  }

  // Commands bypass both configured intent delays, measured at the actual toggle.
  for (const [command, state, expected] of [['show', 'open', true], ['hide', 'closed', false]]) {
    await evaluate(`window.__hookTransition = null; window.__hookStart = performance.now();
      document.getElementById('hover-hook-${command}').click()`);
    await waitFor(expected ? visible : `!${visible}`);
    const elapsed = await evaluate('window.__hookTransition.at - window.__hookStart');
    assert.equal(await evaluate('window.__hookTransition.state'), state);
    assert.ok(elapsed < 350, `${command} bypasses 650/400ms intent delays: ${elapsed}ms`);
  }

  await evaluate("document.getElementById('hover-hook-enabled').click()");
  await waitFor(`${card}.dataset.hoverEnabled === 'false'`);
  await evaluate(pointer('enter'));
  await pause(750);
  assert.ok(await evaluate(`!${visible}`), 'disabled hook rejects hover');
  await evaluate(`${pointer('leave')}; ${trigger}.focus()`);
  await pause(750);
  assert.ok(await evaluate(`!${visible}`), 'disabled hook rejects focus');
  await hide();
  await evaluate("document.getElementById('hover-hook-enabled').click()");
  await waitFor(`${card}.dataset.hoverEnabled === 'true'`);
  await focusOpens(trigger, true, 're-enabled hook accepts focus');

  // Completed CDP taps exercise the real hook, not a copied controller.
  await send('Emulation.setTouchEmulationEnabled', {enabled:true, maxTouchPoints:1});
  const tap = async target => {
    const point = await evaluate(`(() => {
      const node = ${target}; node.scrollIntoView({block:'center'});
      const r = node.getBoundingClientRect(); return {x:r.x+r.width/2, y:r.y+r.height/2};
    })()`);
    await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[{...point, id:1}]});
    await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  };
  await evaluate(`${child}.addEventListener('click', () => {
    window.__hookClicks = (window.__hookClicks ?? 0) + 1;
  })`);
  for (const mode of ['auto', 'tap', 'none']) {
    await evaluate(`{ const select = document.getElementById('hover-hook-touch');
      select.value = '${mode}'; select.dispatchEvent(new Event('change', {bubbles:true})); }
      ${child}.removeAttribute('aria-disabled')`);
    await waitFor(`${card}.dataset.hoverTouch === '${mode}'`);
    const clicks = await evaluate('window.__hookClicks ?? 0');
    await tap(child);
    await waitFor(`window.__hookClicks === ${clicks + 1}`);
    if (mode === 'tap') await waitFor(visible);
    else {
      await pause(750);
      assert.ok(await evaluate(`!${visible}`), `${mode}: action retains tap without opening`);
    }
    await hide();
    await evaluate(`${child}.setAttribute('aria-disabled', 'true')`);
    await tap(child);
    if (mode === 'none') {
      await pause(750);
      assert.ok(await evaluate(`!${visible}`), 'none rejects even an aria-disabled control');
    } else await waitFor(visible);
    await hide();
  }
  // A role-less trigger with no action opens under default auto policy.
  await evaluate(`{ const select = document.getElementById('hover-hook-touch');
    select.value = 'auto'; select.dispatchEvent(new Event('change', {bubbles:true})); }
    ${child}.style.display = 'none'; Object.assign(${trigger}.style, {width:'160px', height:'48px'})`);
  await waitFor(`${card}.dataset.hoverTouch === 'auto'`);
  await tap(trigger);
  await waitFor(visible);
  await hide();
  await evaluate(`${child}.style.display = ''`);
  await send('Emulation.setTouchEmulationEnabled', {enabled:false});
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key:'Shift', code:'ShiftLeft', windowsVirtualKeyCode:16});
  }

  assert.equal(await evaluate(`${trigger}.style.getPropertyValue('anchor-name')`), anchorName,
    'touch fixture preserves the hook-owned CSS anchor binding');

  // Shared surface CSS is exercised through a real direct-hook instance.
  // These are geometry comparisons, not screenshot/appearance parity evidence.
  await evaluate(`Object.assign(${trigger}.style, {position:'fixed', left:'500px', top:'650px', width:'160px', height:'48px'});
    ${card}.style.inlineSize = '240px'; document.getElementById('hover-hook-show').click()`);
  await waitFor(visible);
  for (const dir of ['ltr', 'rtl']) {
    await evaluate(`${scope}.dir = '${dir}'`);
    await waitFor(`getComputedStyle(${card}).direction === '${dir}'`);
    assert.equal(await evaluate(`${trigger}.hasAttribute('dir')`), false, 'direction is inherited by trigger');
    for (const placement of ['above', 'below', 'start', 'end']) {
      for (const alignment of ['start', 'center', 'end']) {
        const {t, c} = await evaluate(`(async () => {
          Object.assign(${card}.dataset, {placement:'${placement}', alignment:'${alignment}'});
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          return {t:${trigger}.getBoundingClientRect().toJSON(), c:${card}.getBoundingClientRect().toJSON()};
        })()`);
        const context = `${dir} ${placement}/${alignment}`;
        const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 2,
          `${context}: ${actual} not within 2px of ${expected}`);
        if (placement === 'above' || placement === 'below') {
          assert.ok(placement === 'above' ? c.bottom <= t.top : c.top >= t.bottom, `${context}: block side`);
          if (alignment === 'center') near(c.left + c.width / 2, t.left + t.width / 2);
          else if ((alignment === 'start') === (dir === 'ltr')) near(c.left, t.left);
          else near(c.right, t.right);
        } else {
          const isLeft = (placement === 'start') === (dir === 'ltr');
          assert.ok(isLeft ? c.right <= t.left : c.left >= t.right, `${context}: logical inline side`);
          if (alignment === 'center') near(c.top + c.height / 2, t.top + t.height / 2);
          else if (alignment === 'start') near(c.top, t.top);
          else near(c.bottom, t.bottom);
        }
      }
    }
  }
  await hide();
  assert.deepEqual(exceptions, []);
});
