import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8145'});
  const labels = `document.getElementById('form-layout-horizontal-labels')`;
  const horizontal = `document.getElementById('form-layout-horizontal')`;
  await waitFor(`!!${labels}?.querySelector('textarea')`);
  const resize = width => send('Emulation.setDeviceMetricsOverride', {width, height: 900, deviceScaleFactor: 1, mobile: false});

  // Computed layout and bounding boxes, not a raster comparison.
  await resize(481);
  assert.deepEqual(await evaluate(`(() => {
    const el = ${labels};
    const css = getComputedStyle(el);
    const pairs = () => [...el.querySelectorAll('label')].map(label => [label.getBoundingClientRect(), label.control.getBoundingClientRect()]);
    const ltr = pairs();
    el.dir = 'rtl';
    const rtl = pairs();
    el.removeAttribute('dir');
    return [css.display, css.rowGap, css.columnGap, css.alignItems,
      ltr.every(([label, control]) => label.right <= control.left),
      rtl.every(([label, control]) => label.left >= control.right)];
  })()`), ['grid', '12px', '16px', 'start', true, true]);
  await resize(480);
  assert.deepEqual(await evaluate(`(() => {
    const el = ${labels};
    const css = getComputedStyle(el);
    const stacked = [...el.querySelectorAll('label')].every(label =>
      label.getBoundingClientRect().bottom <= label.control.getBoundingClientRect().top);
    return [css.display, css.rowGap, css.alignItems, stacked];
  })()`), ['flex', '16px', 'stretch', true]);
  assert.deepEqual(await evaluate(`(() => {
    const el = ${horizontal};
    const [first, last] = el.children;
    const forward = first.offsetLeft < last.offsetLeft;
    el.dir = 'rtl';
    const result = [getComputedStyle(el).display, forward, first.offsetLeft > last.offsetLeft, first.offsetWidth === last.offsetWidth];
    el.removeAttribute('dir');
    return result;
  })()`), ['grid', true, true, true]);
  assert.deepEqual(await evaluate(`(() => {
    const nested = document.getElementById('form-layout-nested');
    const css = getComputedStyle(nested);
    return [css.display, css.flexDirection, css.rowGap, ...[...nested.children].map(child => child.dataset.direction ?? 'field')];
  })()`), ['flex', 'column', '16px', 'horizontal', 'field', 'horizontal']);

  // DOM and Chrome AX, not screen-reader speech.
  assert.deepEqual(await evaluate(`(() => {
    const el = ${labels};
    const label = el.querySelector('label');
    label.click();
    return [el.tagName, el.hasAttribute('role'), el.closest('form'), label.control === document.activeElement, label.control.value];
  })()`), ['DIV', false, null, true, 'Jane Doe']);
  await send('Accessibility.enable');
  const {root} = await send('DOM.getDocument');
  for (const [selector, role, name] of [
    ['#form-layout-horizontal-labels input', 'textbox', 'Display Name'],
    ['#form-layout-horizontal-labels select', 'combobox', 'Timezone'],
    ['#form-layout-horizontal-labels textarea', 'textbox', 'Bio'],
    ['#form-layout-mixed-controls [role="group"]', 'group', 'Notifications'],
  ]) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes: [ax]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(ax.role.value, role, selector);
    assert.equal(ax.name.value, name, selector);
  }
  // Exercise scope resolution through a real input, not only the provider value.
  await send('Page.bringToFront');
  await evaluate(`document.getElementById('form-layout-policies').open = true`);
  const booking = name => `document.getElementById('booking-${name}')`;
  const status = name => `${booking(name)}.closest('.astryx-time-input').querySelector('.astryx-field-status')`;
  const report = name => `document.getElementById('booking-${name}-report').textContent`;
  const invalid = name => `${booking(name)}.getAttribute('aria-invalid')`;
  const snapshot = name => evaluate(`[${invalid(name)}, ${booking(name)}.dataset.status,
    ${status(name)}?.textContent.trim(), ${report(name)}]`);
  const edit = (name, value) => evaluate(`(async () => {
    const input = ${booking(name)};
    input.focus();
    input.value = ${JSON.stringify(value)};
    input.dispatchEvent(new Event('input', {bubbles: true}));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  })()`);
  const warning = [null, 'warning', 'Bookings open at 14:00.', 'None'];
  const rejected = ['true', 'error', 'Enter a valid time.', 'Rejected'];
  for (const [name, inheritsRequired] of [
    ['inherited', true], ['override', true], ['nested', false], ['dialog', false],
  ]) {
    assert.deepEqual(await evaluate(`[${booking(name)}.getAttribute('aria-required'),
      ${booking(name)}.required, ${booking(name)}.checkValidity()]`),
    [inheritsRequired ? 'true' : null, false, true], name);
    await edit(name, '13:30');
    if (name === 'inherited') {
      assert.deepEqual(await snapshot(name), warning);
      await evaluate(`${booking(name)}.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}))`);
    }
    await waitFor(`${report(name)} === 'Rejected'`);
    assert.deepEqual(await snapshot(name), rejected, name);
    await edit(name, '14:30');
    await waitFor(`${report(name)} === 'None'`);
    assert.deepEqual(await snapshot(name), warning, name);
  }
  await edit('inherited', '13:30');
  assert.deepEqual(await snapshot('inherited'), warning);
  await evaluate(`${booking('inherited')}.blur()`);
  await waitFor(`${report('inherited')} === 'Rejected'`);
  assert.deepEqual(await snapshot('inherited'), rejected);
  await edit('inherited', '');
  await waitFor(`${report('inherited')} === 'None'`);
  assert.deepEqual(await snapshot('inherited'), warning);
  assert.deepEqual(exceptions, []);
  console.log('FormLayout: computed geometry, root/label DOM, Chrome AX names, and input policy scoping passed');
});
