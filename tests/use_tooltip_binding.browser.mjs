import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior/ARIA contract only, not a raster or spoken-output comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8195'});
  await waitFor(`document.getElementById('tooltip-toggle-example')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const button = `document.querySelector('#tooltip-toggle-example button')`;
  const surface = `document.getElementById(${button}.getAttribute('aria-controls'))`;
  const shown = `${surface}.matches(':popover-open')`;
  const expanded = `${button}.getAttribute('aria-expanded')`;
  await waitFor(`!!${button} && !!${surface}`);
  await evaluate(`${button}.scrollIntoView({block: 'center', behavior: 'instant'})`);
  await evaluate(`document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))`);
  const contract = () => evaluate(`(() => {
    const button = ${button}, tip = ${surface};
    return {
      description: button.getAttribute('aria-describedby').split(/\\s+/),
      controls: button.getAttribute('aria-controls'),
      name: button.getAttribute('aria-label'),
      content: tip.textContent,
      interactive: tip.querySelectorAll('a[href],button,input,select,textarea,[tabindex],[contenteditable]').length,
      placement: tip.dataset.placement,
      alignment: tip.dataset.alignment,
      binding: tip.dataset.tooltipAnchor === button.id,
    };
  })()`);
  // Simulate a caller updating its own description: the bridge composes its ID
  // back without losing that description or duplicating its own token.
  await evaluate(`${button}.setAttribute('aria-describedby', 'tooltip-toggle-existing')`);
  await waitFor(`${button}.getAttribute('aria-describedby').split(/\\s+/).includes(${surface}.id)`);
  const initial = await contract();
  assert.deepEqual(initial.description, ['tooltip-toggle-existing', initial.controls]);
  assert.equal(initial.name, 'Toggle shortcut hint');
  assert.equal(initial.content, 'Shift+S saves your changes');
  assert.equal(initial.interactive, 0);
  assert.equal(initial.placement, 'below');
  assert.equal(initial.alignment, 'start');
  assert.equal(initial.binding, true);

  const click = () => evaluate(`${button}.click()`);
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    }
  };
  await click();
  await waitFor(`${shown} && ${expanded} === 'true'`);
  const anchor = await evaluate(`(() => {
    const button = ${button}, tip = ${surface};
    const b = button.getBoundingClientRect(), t = tip.getBoundingClientRect();
    return {
      native: tip.dataset.tooltipNativePosition !== undefined,
      named: button.style.getPropertyValue('anchor-name').split(',').map(s => s.trim()).includes('--' + tip.id),
      positioned: tip.style.positionAnchor === '--' + tip.id,
      below: t.top >= b.bottom,
      aligned: Math.abs(t.left - b.left) < 2,
    };
  })()`);
  // Native CSS anchors or the existing fallback must still honor render props.
  if (anchor.native) {
    assert.equal(anchor.named, true);
    assert.equal(anchor.positioned, true);
  }
  assert.equal(anchor.below, true);
  assert.equal(anchor.aligned, true);
  await click();
  await waitFor(`!(${shown}) && ${expanded} === 'false'`);
  await click();
  await waitFor(`${shown} && ${expanded} === 'true'`);
  await escape();
  // No caller hide() here: dismissal must reset state through on_open_change(false).
  await waitFor(`!(${shown}) && ${expanded} === 'false'`);
  await click();
  await waitFor(`${shown} && ${expanded} === 'true'`);
  await evaluate(`${button}.focus(); document.getElementById('tooltip-toggle-next').focus()`);
  await waitFor(`!(${shown}) && ${expanded} === 'false'`);
  assert.deepEqual(await contract(), initial);
  assert.deepEqual(exceptions, []);
  console.log('useTooltip closure: combined binding, description composition, render placement, toggle show/hide and dismissal reset passed');
});
