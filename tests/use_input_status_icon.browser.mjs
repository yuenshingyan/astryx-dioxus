import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8196'});
  const section = `document.getElementById('use-input-status-icon-examples')`;
  const input = `document.getElementById('coupon-code-input')`;
  const button = `${section}.querySelector('.astryx-input-status-button')`;
  const tip = `${section}.querySelector('[role="tooltip"]')`;
  const message = `document.getElementById('coupon-code-status')`;
  const select = variant => evaluate(`${section}.querySelector('[data-value=${variant}]').click()`);
  const setCode = code => evaluate(`(() => {
    ${input}.value = ${JSON.stringify(code)};
    ${input}.dispatchEvent(new Event('input', {bubbles:true}));
  })()`);
  const descriptions = () => evaluate(`(() => {
    const ids = ${input}.getAttribute('aria-describedby').split(/\\s+/);
    return ids.map(id => [id, document.getElementById(id)?.textContent ?? null]);
  })()`);
  const hint = ['coupon-code-hint', 'Type SAVE20 to see the success status.'];
  const isOpen = `${tip}?.matches(':popover-open') === true`;
  const closed = () => waitFor(`!(${isOpen})`);
  const ready = () => waitFor(`!!${button} && !!${tip} && document[Symbol.for('astryx.dioxus.button.runtime')]?.records.has(${button})`);
  const press = async (key, code) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, windowsVirtualKeyCode: code});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, windowsVirtualKeyCode: code});
  };
  const center = selector => evaluate(`(() => {
    const rect = ${selector}.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  const move = point => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  const tap = async point => {
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...point, id: 1}]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  };

  await waitFor(`!!${input} && !!${message}`);
  assert.equal(await evaluate(`${section}.querySelector('h3').textContent`), 'useInputStatusIcon — Coupon Code Status');
  assert.deepEqual(await descriptions(), [['coupon-code-status', 'This code is not valid.'], hint]);
  assert.ok(await evaluate(`${input}.parentElement.querySelector('.astryx-input-status-icon[aria-hidden="true"]') !== null`));
  assert.equal(await evaluate(`${message}.dataset.variant`), 'attached');
  await select('detached');
  await waitFor(`${message}?.dataset.variant === 'detached'`);
  assert.ok(await evaluate(`!${input}.parentElement.querySelector('.astryx-input-status-icon') && !!${message}.querySelector('svg')`));
  assert.deepEqual(await descriptions(), [['coupon-code-status', 'This code is not valid.'], hint]);

  await select('tooltip');
  await ready();
  await closed();
  const id = await evaluate(`${tip}.id`);
  assert.ok(await evaluate(`${button}.parentElement === ${input}.parentElement && !${message}`));
  assert.equal(await evaluate(`${button}.getAttribute('aria-describedby')`), id);
  assert.deepEqual(await descriptions(), [[id, 'This code is not valid.'], hint]);

  // Check the browser accessibility tree while the tooltip is visually closed.
  const {root} = await send('DOM.getDocument');
  for (const [selector, name, text] of [
    ['#coupon-code-input', 'Coupon code', 'This code is not valid. Type SAVE20 to see the success status.'],
    ['.astryx-input-status-button', 'Error details', 'This code is not valid.'],
  ]) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(node.name.value, name);
    assert.equal(node.description.value, text);
  }

  await evaluate(`${input}.focus()`);
  await press('Tab', 9);
  await waitFor(`${isOpen} && document.activeElement === ${button}`);
  await press('Escape', 27);
  await closed();
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  assert.deepEqual(await descriptions(), [[id, 'This code is not valid.'], hint]);
  await evaluate(`${input}.focus()`);
  await evaluate(`${button}.scrollIntoView({block:'center'})`);
  await move(await center(button));
  await waitFor(isOpen);
  await move({x: 2, y: 2});
  await closed();

  // A virtual/AT click also reveals the tooltip without requiring hover.
  await evaluate(`${button}.click()`);
  await waitFor(isOpen);
  await setCode('save20');
  await waitFor(`${button}.getAttribute('aria-label') === 'Success details' && ${isOpen}`);
  assert.deepEqual(await descriptions(), [[id, 'Code applied: 20% off.'], hint]);
  assert.ok(await evaluate(`!${input}.hasAttribute('aria-invalid')`));
  await press('Escape', 27);
  await closed();

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  const point = await center(button);
  await tap(point);
  await waitFor(isOpen);
  await tap(point);
  await closed();
  await tap(point);
  await waitFor(isOpen);
  await tap(await center(`document.getElementById('coupon-code-hint')`));
  await closed();

  await tap(point);
  await waitFor(isOpen);
  await evaluate(`window.removedStatusButton = ${button}`);
  await setCode('');
  await waitFor(`!${button} && !${tip} && !document[Symbol.for('astryx.dioxus.button.runtime')]?.records.has(window.removedStatusButton)`);
  assert.deepEqual(await descriptions(), [hint]);
  await setCode('invalid');
  await ready();
  await closed();
  assert.deepEqual(await descriptions(), [[id, 'This code is not valid.'], hint]);
  await select('attached');
  await waitFor(`!${tip} && ${message}?.dataset.variant === 'attached'`);
  assert.deepEqual(await descriptions(), [['coupon-code-status', 'This code is not valid.'], hint]);
  assert.deepEqual(exceptions, []);
  console.log('useInputStatusIcon: coupon variants, description lifetimes, accessibility tree, focus, hover, and tap');
});
