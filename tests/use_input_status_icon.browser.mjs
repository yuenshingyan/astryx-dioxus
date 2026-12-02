import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8196'});
  const section = `document.getElementById('use-input-status-icon-examples')`;
  const input = `document.getElementById('coupon-code-input')`;
  const frame = `${input}.parentElement`;
  const glyph = `${frame}.querySelector('.astryx-input-status-icon')`;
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
  const invalid = 'This code is not valid.';
  const assertMessageBox = async variant => {
    await waitFor(`${message}?.dataset.variant === '${variant}' && !${tip} && !${button}`);
    assert.ok(await evaluate(`(() => {
      const box = ${message};
      return box.matches('.astryx-field-status') && !${frame}.contains(box)
        && box.getBoundingClientRect().height > 0 && getComputedStyle(box).visibility === 'visible';
    })()`), `${variant} needs a visible FieldStatus box outside the input border`);
    assert.equal(await evaluate(`${message}.textContent`), invalid);
    assert.equal(await evaluate(`!!${message}.querySelector('svg')`), variant === 'detached');
    if (variant === 'attached') {
      assert.equal(await evaluate(`${glyph}?.getAttribute('aria-hidden')`), 'true');
    } else {
      assert.ok(await evaluate(`!${glyph}`), 'detached moves the glyph out of the input');
    }
    assert.deepEqual(await descriptions(), [['coupon-code-status', invalid], hint]);
  };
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
  await assertMessageBox('attached');
  await select('detached');
  await assertMessageBox('detached');

  await select('tooltip');
  await ready();
  await closed();
  const id = await evaluate(`${tip}.id`);
  assert.ok(await evaluate(`(() => {
    const frame = ${frame};
    const style = getComputedStyle(frame);
    const border = frame.getBoundingClientRect();
    const control = ${button};
    const bounds = control.getBoundingClientRect();
    return frame.matches('.astryx-text-input') && style.borderInlineEndStyle === 'solid'
      && parseFloat(style.borderInlineEndWidth) > 0 && control.parentElement === frame
      && control.contains(${glyph}) && bounds.width > 0 && bounds.height > 0
      && bounds.left >= border.left && bounds.right <= border.right
      && bounds.top >= border.top && bounds.bottom <= border.bottom && !${message};
  })()`), 'the status button and its glyph belong inside the painted input border');
  const assertTooltipDescription = async text => {
    assert.deepEqual(await evaluate(`[${tip}.id, ${button}.getAttribute('aria-describedby')]`), [id, id]);
    assert.deepEqual(await descriptions(), [[id, text], hint]);
  };
  await assertTooltipDescription(invalid);

  // Check the browser accessibility tree while the tooltip is visually closed.
  const {root} = await send('DOM.getDocument');
  for (const [selector, role, name, text] of [
    ['#coupon-code-input', 'textbox', 'Coupon code', `${invalid} ${hint[1]}`],
    ['.astryx-input-status-button', 'button', 'Error details', invalid],
  ]) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(node.role.value, role);
    assert.equal(node.name.value, name);
    assert.equal(node.description.value, text);
  }

  await evaluate(`${input}.focus()`);
  await press('Tab', 9);
  await waitFor(`${isOpen} && document.activeElement === ${button}`);
  await assertTooltipDescription(invalid);
  await press('Escape', 27);
  await closed();
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  await assertTooltipDescription(invalid);
  await evaluate(`${input}.focus()`);
  await evaluate(`${button}.scrollIntoView({block:'center'})`);
  await move(await center(button));
  await waitFor(isOpen);
  await move({x: 2, y: 2});
  await closed();

  // A virtual click exercises the activation path without hover or a device/AT session.
  await evaluate(`${button}.click()`);
  await waitFor(isOpen);
  await waitFor(`[...document.querySelectorAll('body > [role="status"][aria-live="polite"][aria-atomic="true"]')]
    .some(region => region.textContent.includes(${JSON.stringify(invalid)}))`);
  await setCode('save20');
  await waitFor(`${button}.getAttribute('aria-label') === 'Success details' && ${isOpen}`);
  await assertTooltipDescription('Code applied: 20% off.');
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
  assert.equal(await evaluate(`document.getElementById(${JSON.stringify(id)}) === null`), true);
  await setCode('invalid');
  await ready();
  await closed();
  await assertTooltipDescription(invalid);
  await select('attached');
  await assertMessageBox('attached');
  assert.equal(await evaluate(`document.getElementById(${JSON.stringify(id)}) === null`), true);

  await select('tooltip');
  await ready();
  await assertTooltipDescription(invalid);
  await select('detached');
  await assertMessageBox('detached');
  assert.equal(await evaluate(`document.getElementById(${JSON.stringify(id)}) === null`), true);
  assert.deepEqual(exceptions, []);
  console.log('useInputStatusIcon: coupon variants, description lifetimes, accessibility tree, focus, hover, and tap');
});
