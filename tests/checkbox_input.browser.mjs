import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8320'});
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const all = byId('checkbox-select-all');
  const blocked = byId('checkbox-disabled');
  const reason = `document.getElementById(${blocked}.dataset.astryxCheckboxOwner + '-tooltip')`;
  const preview = byId('checkbox-preview-form');
  await waitFor(`${all}?.indeterminate`);
  assert.ok(await evaluate(`${blocked}.form === null && !${blocked}.hasAttribute('name') && ${preview}.checkValidity()`));
  assert.deepEqual(await evaluate(`Array.from(new FormData(${preview}))`), [['checked-choice', 'on']]);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const space = async () => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
  };
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  assert.ok(await evaluate('matchMedia("(hover: hover)").matches'));
  const moveMouse = (x, y) => send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
  const checkLabelHover = async (input, shouldTint) => {
    const label = `${input}.labels[0]`;
    const row = `${input}.closest('.astryx-checkbox-input__row')`;
    const fill = () => evaluate(`getComputedStyle(${input}.nextElementSibling).backgroundColor`);
    await evaluate(`${label}.scrollIntoView({block: 'center'})`);
    await moveMouse(0, 0);
    await waitFor(`!${row}.matches(':hover')`);
    const baseline = await fill();
    const {x, y} = await evaluate(`(() => {
      const r = ${label}.getBoundingClientRect();
      return {x: r.x + r.width / 2, y: r.y + r.height / 2};
    })()`);
    await moveMouse(x, y);
    // Chromium also matches :hover on the associated input when its label is hit.
    await waitFor(`${label}.matches(':hover') && ${label}.contains(document.elementFromPoint(${x}, ${y}))`);
    assert.equal((await fill()) !== baseline, shouldTint, input);
  };
  const unchecked = byId('checkbox-unchecked');
  await checkLabelHover(unchecked, true);
  await checkLabelHover(blocked, false);
  await waitFor(`${reason}?.matches(':popover-open')`);
  await moveMouse(0, 0);
  await waitFor(`!${reason}.matches(':popover-open')`);
  await evaluate(`${blocked}.focus()`);
  await waitFor(`${reason}.matches(':popover-open')`);
  assert.equal(await evaluate(`${reason}.textContent`), 'This option is managed by your administrator.');
  await evaluate(`${blocked}.click(); ${blocked}.labels[0].click()`);
  await space();
  assert.ok(await evaluate(`document.activeElement === ${blocked} && !${blocked}.checked`));
  await evaluate(`${all}.focus()`);
  await space();
  await waitFor(`${all}.checked && !${all}.indeterminate`);
  assert.equal(await evaluate(`document.querySelectorAll('#checkbox-notification-choices input:checked').length`), 5);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => node.role?.value === 'checkbox' && node.name?.value === 'Select all notifications'));
  await space();
  await waitFor(`!${all}.checked && !${all}.indeterminate && !document.querySelector('#checkbox-notification-choices input:checked')`);
  await evaluate("document.querySelectorAll('#checkbox-notification-choices input')[1].click()");
  await waitFor(`${all}.indeterminate && ${all}.nextElementSibling.querySelector('.astryx-checkbox-indicator-dash')`);
  await evaluate(`${unchecked}.labels[0].click()`);
  await waitFor(`${unchecked}.checked && ${unchecked}.dataset.checked === 'true'`);
  for (const [id, initiallyChecked, initiallyMixed] of [
    ['checkbox-showcase-on', true, false],
    ['checkbox-showcase-off', false, false],
    ['checkbox-showcase-mixed', false, true],
  ]) {
    const input = byId(id);
    assert.deepEqual(await evaluate(`[${input}.checked, ${input}.indeterminate]`), [initiallyChecked, initiallyMixed]);
    await evaluate(`${input}.labels[0].click()`);
    await waitFor(`${input}.dataset.checked === '${!initiallyChecked}' && !${input}.indeterminate`);
  }
  for (const [severity, message, checked] of [
    ['error', 'You must accept the terms to continue.', false],
    ['warning', 'This data may be shared with partners.', true],
    ['success', 'Your email has been verified.', true],
  ]) {
    const id = `checkbox-${severity}`;
    const input = byId(id);
    assert.deepEqual(await evaluate(`[
      ${input}.checked, ${input}.getAttribute('aria-invalid'),
      ${input}.getAttribute('aria-describedby').split(' ').includes('${id}-status'),
      ${byId(`${id}-status`)}.textContent.includes(${JSON.stringify(message)}),
      ${byId(`${id}-status`)}.dataset.type
    ]`), [checked, severity === 'error' ? 'true' : null, true, true, severity]);
  }
  const loading = "document.getElementById('checkbox-loading')";
  const toggle = "document.getElementById('checkbox-toggle-loading')";
  await evaluate(`${toggle}.click()`);
  await waitFor(`${loading}.getAttribute('aria-busy') === 'true'`);
  assert.ok(await evaluate(`${loading}.nextElementSibling.querySelector('.astryx-spinner[aria-hidden=true]') !== null`));
  await checkLabelHover(loading, true);
  await evaluate(`${loading}.focus(); ${loading}.click(); ${loading}.labels[0].click()`);
  await space();
  assert.ok(await evaluate(`!${loading}.checked && ${loading}.dataset.checked === 'false' && document.activeElement === ${loading}`));
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${loading}.hasAttribute('aria-busy') && !${loading}.nextElementSibling.querySelector('.astryx-spinner')`);
  await space();
  await waitFor(`${loading}.checked && ${loading}.dataset.checked === 'true'`);
  const action = byId('checkbox-action');
  const readonly = byId('checkbox-read-only');
  const form = byId('checkbox-action-form');
  const accept = byId('checkbox-accept-action');
  const decline = byId('checkbox-decline-action');
  const veto = byId('checkbox-veto-action');
  const formData = () => evaluate(`Array.from(new FormData(${form}))`);
  const pending = `${action}.getAttribute('aria-busy') === 'true' && !${accept}.disabled`;
  await evaluate(`${readonly}.focus(); ${readonly}.click(); ${readonly}.labels[0].click()`);
  await space();
  assert.ok(await evaluate(`${readonly}.checked && document.activeElement === ${readonly}`));
  const opacity = input => evaluate(`Number(getComputedStyle(${input}.nextElementSibling).opacity)`);
  assert.equal(await opacity(readonly), 1);
  assert.ok(await opacity(blocked) < 1);
  assert.deepEqual(await formData(), [['local', 'on']]);
  await evaluate(`${byId('checkbox-focus-action')}.click()`);
  await waitFor(`document.activeElement === ${action} && ${form}.dataset.hasFocus === 'true' && ${action}.indeterminate`);
  await evaluate(`${veto}.click()`);
  await waitFor(`${veto}.getAttribute('aria-pressed') === 'true'`);
  await space();
  await waitFor(`${form}.dataset.request === 'true:true' && ${action}.indeterminate`);
  assert.ok(await evaluate(`${accept}.disabled && !${action}.hasAttribute('aria-busy') && !${action}.checked`));
  await evaluate(`${veto}.click()`);
  await waitFor(`${veto}.getAttribute('aria-pressed') === 'false'`);
  await space();
  await waitFor(pending);
  assert.ok(await evaluate(`${action}.checked && !${action}.indeterminate && ${action}.nextElementSibling.querySelector('.astryx-spinner')`));
  await waitFor("document.querySelector('[data-astryx-live-region=polite]')?.textContent === 'Loading'");
  await space();
  await evaluate(`${action}.click(); ${action}.labels[0].click()`);
  assert.ok(await evaluate(`${action}.checked && ${form}.dataset.requestCount === '2' && ${pending}`),
    'pending action blocks native click, label click and Space without dispatching another change');
  await evaluate(`${decline}.click()`);
  await waitFor(`!${action}.hasAttribute('aria-busy') && ${action}.indeterminate && !${action}.checked`);
  await space();
  await waitFor(pending);
  await evaluate(`${accept}.click()`);
  await waitFor(`!${action}.hasAttribute('aria-busy') && ${action}.checked`);
  assert.ok(await evaluate(`!${action}.nextElementSibling.querySelector('.astryx-spinner')`),
    'settled action removes its Spinner; accepted state proves action observed the preceding on_change_event');
  assert.deepEqual(await formData(), [['sync', 'on'], ['local', 'on']]);
  await evaluate(`${action}.blur()`);
  await waitFor(`${form}.dataset.hasFocus === 'false'`);

  const row = `${action}.closest('.astryx-checkbox-input__row')`;
  const wrapper = byId('checkbox-action-target');
  const visualSize = () => evaluate(`[${row}.offsetHeight, ${action}.parentElement.offsetWidth, ${action}.parentElement.offsetHeight]`);
  const beforeTouch = await visualSize();
  // Give md the same isolated space as the padded sm example, then add a closer neighbor.
  await evaluate(`(() => {
    const field = ${loading}.closest('.astryx-checkbox-input');
    const frame = document.createElement('div');
    frame.style.cssText = 'padding:32px;position:relative';
    field.before(frame); frame.append(field);
  })()`);
  const mediumBeforeTouch = await evaluate(`[${loading}.closest('.astryx-checkbox-input__row').offsetHeight, ${loading}.parentElement.offsetWidth, ${loading}.parentElement.offsetHeight]`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor('matchMedia("(pointer: coarse)").matches');
  await evaluate(`${row}.scrollIntoView({block: 'center'})`);
  const inset = side => `parseFloat(${row}.style.getPropertyValue('--astryx-hit-inset-${side}'))`;
  const fullInset = `(44 - ${row}.offsetHeight) / 2`;
  const fullBand = `${inset('top')} > 4 && Math.abs(${inset('top')} - ${fullInset}) < 0.5 && Math.abs(${inset('bottom')} - ${fullInset}) < 0.5`;
  await waitFor(fullBand);
  assert.deepEqual(await visualSize(), beforeTouch);
  assert.deepEqual(beforeTouch.slice(1), [20, 20]);
  await evaluate(`(() => {
    const neighbor = document.createElement('button');
    neighbor.id = 'checkbox-test-neighbor';
    neighbor.type = 'button';
    neighbor.textContent = 'Nearby control';
    const top = ${row}.getBoundingClientRect().bottom - ${wrapper}.getBoundingClientRect().top + 8;
    neighbor.style.cssText = 'position:absolute;left:16px;top:' + top + 'px';
    ${wrapper}.append(neighbor);
  })()`);
  await waitFor(`Math.abs(${inset('bottom')} - 4) < 0.5 && Math.abs(${inset('top')} - ${fullInset}) < 0.5`);
  await evaluate(`${byId('checkbox-test-neighbor')}.remove()`);
  await waitFor(fullBand);
  const point = await evaluate(`(() => {
    const box = ${row}.getBoundingClientRect();
    return {x: Math.round(box.left + box.width / 2), y: Math.round(box.top - ${inset('top')} / 2)};
  })()`);
  assert.ok(await evaluate(`document.elementFromPoint(${point.x}, ${point.y}) === ${row}`));
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [point]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitFor(`${pending} && !${action}.checked && ${form}.dataset.request === 'false:false'`);
  await evaluate(`${decline}.click()`);
  await waitFor(`!${action}.hasAttribute('aria-busy') && ${action}.checked`);
  // The async example above is sm. Verify the same geometry for default md.
  const mediumRow = `${loading}.closest('.astryx-checkbox-input__row')`;
  await evaluate(`${mediumRow}.scrollIntoView({block: 'center'})`);
  const mediumInset = side => `parseFloat(${mediumRow}.style.getPropertyValue('--astryx-hit-inset-${side}'))`;
  const mediumFull = `(44 - ${mediumRow}.offsetHeight) / 2`;
  assert.deepEqual(await evaluate(`[${mediumRow}.offsetHeight, ${loading}.parentElement.offsetWidth, ${loading}.parentElement.offsetHeight]`), mediumBeforeTouch);
  await waitFor(`Math.abs(${mediumInset('top')} - ${mediumFull}) < 0.5 && ${mediumInset('top')} > 0`);
  assert.deepEqual(await evaluate(`[${loading}.parentElement.offsetWidth, ${loading}.parentElement.offsetHeight]`), [24, 24]);
  await evaluate(`(() => {
    const rect = ${mediumRow}.getBoundingClientRect();
    const neighbor = document.createElement('button');
    neighbor.id = 'checkbox-medium-neighbor';
    neighbor.style.cssText = 'position:fixed;left:' + rect.left + 'px;top:' + (rect.bottom + 8) + 'px';
    neighbor.textContent = 'Nearby control';
    document.body.append(neighbor);
  })()`);
  await waitFor(`Math.abs(${mediumInset('bottom')} - 4) < 0.5`);
  assert.deepEqual(await evaluate(`[${loading}.parentElement.offsetWidth, ${loading}.parentElement.offsetHeight]`), [24, 24]);
  await evaluate(`document.getElementById('checkbox-medium-neighbor').remove()`);
  await waitFor(`Math.abs(${mediumInset('bottom')} - ${mediumFull}) < 0.5`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  assert.deepEqual(exceptions, []);
  console.log('CheckboxInput: states, native callbacks, forms, action, tooltip and touch band passed');
});
