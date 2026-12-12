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
  // The two pinned address templates have identical grouping, not six flat rows.
  // Geometry verifies arrangement only; these assertions are not visual parity.
  for (const width of [1200, 481, 480]) {
    await resize(width);
    for (const id of ['showcase', 'nested']) {
      assert.deepEqual(await evaluate(`(() => {
        const layout = document.getElementById('form-layout-${id}');
        const [names, email, address] = layout.children;
        const rows = [names, email, address].map(el => el.getBoundingClientRect());
        const equalTracks = row => {
          const boxes = [...row.children].map(el => el.getBoundingClientRect());
          return boxes.every((box, i) => Math.abs(box.width - boxes[0].width) < 1
            && (i === 0 || boxes[i - 1].right <= box.left));
        };
        return [getComputedStyle(layout).display, getComputedStyle(layout).flexDirection,
          getComputedStyle(layout).rowGap,
          rows[0].bottom <= rows[1].top && rows[1].bottom <= rows[2].top,
          names.children.length, address.children.length,
          equalTracks(names), equalTracks(address),
          [...layout.querySelectorAll('label')].map(label => label.textContent.trim()),
          [...layout.querySelectorAll('input')].map(input => input.value)];
      })()`), ['flex', 'column', '16px', true, 2, 3, true, true,
        ['First Name', 'Last Name', 'Email', 'City', 'State', 'ZIP'],
        ['Priya', 'Sharma', 'priya.sharma@example.com', 'San Francisco', 'CA', '94105']],
      `${id}: grouped address at ${width}px`);
    }
  }
  await resize(1200);
  const mixed = `document.getElementById('form-layout-mixed-controls')`;
  assert.deepEqual(await evaluate(`(() => {
    const layout = ${mixed};
    const controls = [...layout.children].map(el => el.getBoundingClientRect());
    return [getComputedStyle(layout).display, getComputedStyle(layout).flexDirection,
      controls.every((box, i) => i === 0 || controls[i - 1].bottom <= box.top),
      [...layout.querySelectorAll('input[type="checkbox"]')].map(input => input.checked),
      [...layout.querySelector('select').options].filter(option => option.value)
        .map(option => [option.value, option.textContent])];
  })()`), ['flex', 'column', true, [true, false, true],
    [['viewer', 'Viewer'], ['editor', 'Editor'], ['admin', 'Admin']]], 'mixed initial controls');
  // Force sibling rerenders after edits so native DOM mutation alone cannot pass.
  await evaluate(`(() => {
    const layout = ${mixed};
    const input = layout.querySelector('input:not([type="checkbox"])');
    input.value = 'Updated Name';
    input.dispatchEvent(new Event('input', {bubbles: true}));
    const select = layout.querySelector('select');
    select.value = 'admin';
    select.dispatchEvent(new Event('change', {bubbles: true}));
  })()`);
  await waitFor(`${mixed}.querySelector('select').dataset.astryxSelectorValue === 'admin'`);
  await evaluate(`${mixed}.querySelectorAll('input[type="checkbox"]')[1].click()`);
  await waitFor(`${mixed}.querySelectorAll('input[type="checkbox"]')[1].checked`);
  assert.deepEqual(await evaluate(`[${mixed}.querySelector('input:not([type="checkbox"])').value,
    ${mixed}.querySelector('select').value,
    [...${mixed}.querySelectorAll('input[type="checkbox"]')].map(input => input.checked)]`),
  ['Updated Name', 'admin', [true, true, true]], 'mixed caller-owned edits survive rerender');
  // Restore pinned defaults for subsequent diagnostics and coordinator captures.
  await evaluate(`(() => {
    const layout = ${mixed};
    const input = layout.querySelector('input:not([type="checkbox"])');
    input.value = 'Maya Torres';
    input.dispatchEvent(new Event('input', {bubbles: true}));
    const select = layout.querySelector('select');
    select.value = 'editor';
    select.dispatchEvent(new Event('change', {bubbles: true}));
    layout.querySelectorAll('input[type="checkbox"]')[1].click();
  })()`);
  await waitFor(`${mixed}.querySelector('select').dataset.astryxSelectorValue === 'editor'`);
  // Exercise scope resolution through a real input, not only the provider value.
  await send('Page.bringToFront');
  await evaluate(`document.getElementById('form-layout-policies').open = true`);
  const booking = name => `document.getElementById('booking-${name}')`;
  // Follow the control's accessible description. LayerContentBoundary currently
  // installs an InputGroup context, so Dialog's TimeInput takes the grouped path
  // and renders VisuallyHidden instead of FieldStatus (an owner-side blocker).
  const status = name => `document.getElementById('booking-${name}-status')`;
  const report = name => `document.getElementById('booking-${name}-report').textContent`;
  const invalid = name => `${booking(name)}.getAttribute('aria-invalid')`;
  const snapshot = async name => {
    assert.equal(await evaluate(`(${booking(name)}.getAttribute('aria-describedby') ?? '')
      .split(/\\s+/).includes('booking-${name}-status')`), true, `${name}: status association`);
    assert.equal(await evaluate(`!!${status(name)}`), true, `${name}: associated status exists`);
    if (name === 'dialog') {
      assert.deepEqual(await evaluate(`(() => {
        const message = ${status(name)};
        const css = getComputedStyle(message);
        return [message.tagName, css.position, css.width, css.height, css.overflow];
      })()`), ['SPAN', 'absolute', '1px', '1px', 'hidden'],
      'dialog: grouped description is visually hidden; visible feedback remains blocked');
    } else {
      assert.equal(await evaluate(`${status(name)}.classList.contains('astryx-field-status')`),
        true, `${name}: associated visible status exists`);
    }
    return evaluate(`[${invalid(name)}, ${booking(name)}.dataset.status,
      ${status(name)}.textContent.trim(), ${report(name)}]`);
  };
  const edit = (name, value) => evaluate(`(async () => {
    const input = ${booking(name)};
    input.focus();
    input.value = ${JSON.stringify(value)};
    input.dispatchEvent(new Event('input', {bubbles: true}));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  })()`);
  // Record actual live-region DOM deliveries, not inferred speech or visible status text.
  await evaluate(`(() => {
    window.formLayoutAnnouncements = [];
    window.formLayoutObserver = new MutationObserver(records => {
      for (const record of records) {
        const element = record.target.nodeType === Node.ELEMENT_NODE
          ? record.target : record.target.parentElement;
        const region = element?.closest('[data-astryx-live-region], [data-astryx-modal-live-region]');
        if (region?.textContent.includes('Enter a valid time.')) {
          window.formLayoutAnnouncements.push(region.textContent);
        }
      }
    });
    window.formLayoutObserver.observe(document.body, {subtree: true, childList: true, characterData: true});
  })()`);
  const border = name => evaluate(`getComputedStyle(${booking(name)}.closest('.astryx-time-input__entry')).borderTopColor`);
  const warningBorder = await border('inherited');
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
      assert.equal(await border(name), warningBorder, 'held rejection retains warning border');
      // Allow queued announcement frames to run before asserting the held state.
      await evaluate(`new Promise(resolve => setTimeout(resolve, 150))`);
      assert.deepEqual(await evaluate('window.formLayoutAnnouncements'), []);
      await evaluate(`${booking(name)}.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}))`);
    }
    await waitFor(`${report(name)} === 'Rejected'`);
    assert.deepEqual(await snapshot(name), rejected, name);
    assert.notEqual(await border(name), warningBorder, 'committed rejection changes painted border');
    await waitFor(`window.formLayoutAnnouncements.length > 0`);
    await evaluate('window.formLayoutAnnouncements.length = 0');
    await edit(name, '14:30');
    await waitFor(`${report(name)} === 'None'`);
    assert.deepEqual(await snapshot(name), warning, name);
    assert.equal(await border(name), warningBorder, 'valid edit restores warning border');
  }
  await edit('inherited', '13:30');
  assert.deepEqual(await snapshot('inherited'), warning);
  await evaluate(`${booking('inherited')}.blur()`);
  await waitFor(`${report('inherited')} === 'Rejected'`);
  assert.deepEqual(await snapshot('inherited'), rejected);
  await edit('inherited', '');
  await waitFor(`${report('inherited')} === 'None'`);
  assert.deepEqual(await snapshot('inherited'), warning);
  // NumberInput deliberately commits only at Enter/blur under either default.
  for (const mode of ['complete', 'deferred']) {
    const root = `document.getElementById('booking-number-${mode}')`;
    const input = `${root}.querySelector('[role="spinbutton"]')`;
    const output = `${root}.querySelector('output').textContent`;
    const editNumber = value => evaluate(`(() => {
      const input = ${input};
      input.focus(); input.value = ${JSON.stringify(value)};
      input.dispatchEvent(new Event('input', {bubbles: true}));
    })()`);
    const numberState = () => evaluate(`[${input}.getAttribute('aria-invalid'),
      ${root}.querySelector('.astryx-number-input__entry').dataset.status ?? null,
      ${root}.querySelector('.astryx-field-status')?.textContent.trim() ?? null,
      ${output}]`);
    for (const commit of ['enter', 'blur']) {
      await editNumber('not a number');
      assert.deepEqual(await numberState(), [null, null, null, 'Some(2.0)'], `${mode}: held`);
      await evaluate(commit === 'enter'
        ? `${input}.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}))`
        : `${input}.blur()`);
      await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
      assert.deepEqual(await numberState(), ['true', 'error', 'Enter a valid number.', 'Some(2.0)'], `${mode}: ${commit}`);
      const clearingDraft = commit === 'enter' ? '3' : '';
      await editNumber(clearingDraft);
      await waitFor(`!${input}.hasAttribute('aria-invalid')`);
      assert.deepEqual(await numberState(), [null, null, null, 'Some(2.0)'], `${mode}: valid/empty draft clears without committing`);
      // Restore the initial value as a draft; only the explicit commit publishes it.
      await editNumber('2');
      await evaluate(`${input}.blur()`);
    }
    await editNumber('3');
    assert.equal(await evaluate(output), 'Some(2.0)');
    await evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}))`);
    await waitFor(`${output} === 'Some(3.0)'`);
    await evaluate(`${input}.blur()`);
  }
  await evaluate('window.formLayoutObserver.disconnect()');
  assert.deepEqual(exceptions, []);
  console.log('FormLayout: computed geometry, root/label DOM, Chrome AX names, and input policy scoping passed');
});
