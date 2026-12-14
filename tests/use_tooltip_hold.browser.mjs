import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// These are observable live-region writes, not evidence of screen-reader speech.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8195'});
  await waitFor(`document.getElementById('tooltip-controlled-hook-example')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const settle = () => evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  const root = `document.getElementById('tooltip-controlled-hook-example')`;
  const tip = `${root}.querySelector('[role="tooltip"]')`;
  const shown = `${tip}.matches(':popover-open')`;
  const requests = `JSON.parse(document.getElementById('tooltip-controlled-hook-requests').textContent)`;
  const count = text => evaluate(`window.heldWrites.filter(text => text.includes(${JSON.stringify(text)})).length`);
  await evaluate(`(() => {
    window.heldWrites = [];
    const previous = new WeakMap();
    window.heldObserver = new MutationObserver(() => {
      for (const region of document.querySelectorAll('[data-astryx-live-region="polite"]')) {
        const text = region.textContent;
        if (text !== previous.get(region)) {
          previous.set(region, text);
          if (text) window.heldWrites.push(text);
        }
      }
    });
    window.heldObserver.observe(document.body, {childList:true, subtree:true, characterData:true});
  })()`);
  try {
    const primary = `document.getElementById('tooltip-hook-show').parentElement`;
    const primaryTip = `${primary}.querySelector('[role="tooltip"]')`;
    const primaryTrigger = `${primary}.querySelector('button[id^="astryx-tooltip-trigger-"]')`;
    await evaluate(`(async () => {
      await document.fonts.ready;
      ${primaryTrigger}.scrollIntoView({block:'center', behavior:'instant'});
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    })()`);
    const point = await evaluate(`(() => { const r = ${primaryTrigger}.getBoundingClientRect();
      return {x:r.left+r.width/2,y:r.top+r.height/2}; })()`);
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...point});
    await waitFor(`${primaryTip}.matches(':popover-open')`);
    assert.equal(await count('Tooltip via hook'), 0, 'ordinary hover does not announce');
    await click('tooltip-hook-show');
    await waitFor(`window.heldWrites.filter(text => text.includes('Tooltip via hook')).length === 1`);
    await click('tooltip-hook-show');
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
    await new Promise(resolve => setTimeout(resolve, 250));
    assert.equal(await evaluate(`${primaryTip}.matches(':popover-open')`), true, 'held help survives pointer leave');
    assert.equal(await count('Tooltip via hook'), 1, 'repeated show does not announce the same hold again');
    await click('tooltip-hook-hide');
    await waitFor(`!${primaryTip}.matches(':popover-open') && ${primaryTip}.dataset.tooltipHeldVisible === 'false'`);
    await settle();
    await click('tooltip-hook-show');
    await waitFor(`window.heldWrites.filter(text => text.includes('Tooltip via hook')).length === 2`);
    await click('tooltip-hook-hide');
    await waitFor(`!${primaryTip}.matches(':popover-open')`);

    const expected = [];
    const command = async (id, value) => {
      await click(`tooltip-controlled-hook-${id}`);
      expected.push(value);
      await waitFor(`${requests}.length === ${expected.length}`);
      assert.deepEqual(await evaluate(requests), expected);
    };
    await command('show', true);
    await command('show', true);
    await command('hide', false);
    await command('hide', false);
    assert.equal(await evaluate(shown), false, 'controlled requests cannot commit visibility');
    assert.equal(await count('Controlled hook help'), 0, 'closed controlled requests are silent');
    await command('open', true);
    assert.equal(await evaluate(shown), true);
    assert.equal(await count('Controlled hook help'), 0, 'caller-opened preview alone is silent');
    await command('show', true);
    await waitFor(`window.heldWrites.filter(text => text.includes('Controlled hook help')).length === 1`);
    await command('show', true);
    await new Promise(resolve => setTimeout(resolve, 250));
    assert.equal(await count('Controlled hook help'), 1);
    await command('hide', false);
    await command('hide', false);
    assert.equal(await evaluate(shown), true, 'controlled hide is a request, not a visibility commit');
    await command('close', false);
    await waitFor(`!${shown}`);
    await settle();
    await command('show', true);
    assert.equal(await evaluate(shown), false);
    assert.equal(await count('Controlled hook help'), 1);
    await command('open', true);
    await waitFor(`window.heldWrites.filter(text => text.includes('Controlled hook help')).length === 2`);
    await command('close', false);
    await waitFor(`!${shown}`);

    await click('tooltip-hook-disabled-show');
    await evaluate(`document.querySelector('#tooltip-hook-disabled-example button').focus()`);
    await new Promise(resolve => setTimeout(resolve, 250));
    assert.equal(await evaluate(`document.querySelector('#tooltip-hook-disabled-example [role="tooltip"]').matches(':popover-open')`), false);
    assert.equal(await count('Disabled hook help'), 0, 'disabled imperative/focus requests are silent');
    assert.deepEqual(exceptions, []);
    console.log('useTooltip holds: preview-to-hold, once-per-hold live-region writes, rearm, disabled silence and exact controlled requests passed (not speech proof)');
  } finally {
    await evaluate('window.heldObserver?.disconnect()');
  }
});
