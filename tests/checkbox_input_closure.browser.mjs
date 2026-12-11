import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Runtime contract checks require only the shared showcase/CDP prerequisites.
// Pinned visual parity is a separate fail-closed fixture/compare.mjs command.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8320'});
  await waitFor('document.getElementById("checkbox-showcase-mixed")?.indeterminate');
  for (const [id, checked, mixed] of [
    ['checkbox-showcase-off', false, false],
    ['checkbox-showcase-on', true, false],
    ['checkbox-showcase-mixed', false, true],
  ]) {
    const actual = await evaluate(`(() => {
      const input = document.getElementById(${JSON.stringify(id)});
      const row = input.closest('.astryx-checkbox-input__row');
      return {
        checked: input.checked, mixed: input.indeterminate,
        size: input.closest('.astryx-checkbox-input__control').dataset.size,
        labelHidden: row.hasAttribute('data-label-hidden'),
        flags: ['aria-busy', 'aria-disabled', 'aria-readonly', 'aria-required']
          .map(name => input.hasAttribute(name)),
        nativeFlags: [input.disabled, input.readOnly, input.required],
        labelLinked: input.labels.length === 1 && input.labels[0].htmlFor === input.id,
        optional: row.textContent.includes('Optional'),
      };
    })()`);
    assert.deepEqual(actual, {
      checked, mixed, size: 'md', labelHidden: false,
      flags: [false, false, false, false], nativeFlags: [false, false, false],
      labelLinked: true, optional: false,
    }, `${id}: controlled native state, default size/flags and linked visible label`);
  }
  // Assert the actual Basic recipe, not the separately adapted Showcase section.
  const states = await evaluate(`Array.from(document.querySelectorAll('#checkbox-preview-form input')).map(input => {
    const description = document.getElementById(input.id + '-desc');
    const label = input.labels[0].cloneNode(true);
    label.querySelector('.astryx-field-label__marker')?.remove();
    return {
      label: label.textContent.trim(), checked: input.checked,
      mixed: input.indeterminate, disabled: input.getAttribute('aria-disabled'),
      description: description?.textContent,
      linked: input.getAttribute('aria-describedby')?.split(' ').includes(description?.id),
    };
  })`);
  assert.deepEqual(states, [
    {label: 'Checked', checked: true, mixed: false, disabled: null,
      description: 'This checkbox is currently on.', linked: true},
    {label: 'Unchecked', checked: false, mixed: false, disabled: null,
      description: 'This checkbox is currently off.', linked: true},
    {label: 'Disabled', checked: false, mixed: false, disabled: 'true',
      description: 'This checkbox cannot be changed.', linked: true},
    {label: 'Indeterminate', checked: false, mixed: true, disabled: null,
      description: 'This checkbox represents a partial selection.', linked: true},
  ], 'CheckboxInputBasic: initial native states and associated descriptions');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [name, description] of [
    ['Checked', 'This checkbox is currently on.'],
    ['Unchecked', 'This checkbox is currently off.'],
    ['Disabled', 'This checkbox cannot be changed.'],
  ]) {
    assert.ok(nodes.some(node => node.role?.value === 'checkbox' &&
      (node.name?.value === name || (name === 'Disabled' && /^Disabled\s+Required$/.test(node.name?.value))) &&
      node.description?.value.includes(description)),
    `Basic recipe: accessible name and description for ${name}`);
  }
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const space = async id => {
    await evaluate(`document.getElementById(${JSON.stringify(id)}).focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
    }
  };
  const groupState = () => evaluate(`(() => {
    const inputs = [...document.querySelectorAll('#checkbox-notification-choices input')];
    const all = inputs[0];
    // Both marks stay mounted; the indicator's state selectors control their paint.
    const dash = all.nextElementSibling.querySelector('.astryx-checkbox-indicator-dash');
    const isDashVisible = !!dash && getComputedStyle(dash).display !== 'none' &&
      dash.getBoundingClientRect().width > 0 && dash.getBoundingClientRect().height > 0;
    return {
      checked: inputs.map(input => input.checked), mixed: all.indeterminate,
      dash: isDashVisible,
      description: document.getElementById(all.id + '-desc').textContent,
    };
  })()`);
  const expectGroup = async (choices, mixed) => {
    const count = choices.filter(Boolean).length;
    const expected = {checked: [count === 4, ...choices], mixed, dash: mixed,
      description: `${count} of 4 enabled`};
    await waitFor(`document.getElementById('checkbox-select-all-desc').textContent === '${count} of 4 enabled'`);
    assert.deepEqual(await groupState(), expected, 'select-all derives native state, dash and count from children');
  };
  await expectGroup([true, false, true, false], true);
  // Child changes must drive mixed -> checked -> mixed -> unchecked, not only select-all.
  for (const index of [2, 4]) {
    await evaluate(`document.querySelectorAll('#checkbox-notification-choices input')[${index}].labels[0].click()`);
    await expectGroup(index === 2 ? [true, true, true, false] : [true, true, true, true], index === 2);
  }
  for (const index of [1, 2, 3, 4]) {
    await evaluate(`document.querySelectorAll('#checkbox-notification-choices input')[${index}].click()`);
    await expectGroup([1, 2, 3, 4].map(i => i > index), index < 4);
  }
  await space('checkbox-select-all');
  await expectGroup([true, true, true, true], false);
  await space('checkbox-select-all');
  await expectGroup([false, false, false, false], false);
  await evaluate(`document.querySelectorAll('#checkbox-notification-choices input')[3].click()`);
  await expectGroup([false, false, true, false], true);
  await evaluate(`document.getElementById('checkbox-select-all').labels[0].click()`);
  await expectGroup([true, true, true, true], false);

  for (const [id, first] of [
    ['checkbox-showcase-on', false], ['checkbox-showcase-off', true], ['checkbox-showcase-mixed', true],
  ]) {
    await evaluate(`document.getElementById('${id}').labels[0].click()`);
    await waitFor(`document.getElementById('${id}').dataset.checked === '${first}' && !document.getElementById('${id}').indeterminate`);
    await space(id);
    await waitFor(`document.getElementById('${id}').dataset.checked === '${!first}' && !document.getElementById('${id}').indeterminate`);
  }
  for (const [severity, initial, description, message] of [
    ['error', false, 'Required field that has not been accepted.', 'You must accept the terms to continue.'],
    ['warning', true, 'Enabled setting with a side effect to be aware of.', 'This data may be shared with partners.'],
    ['success', true, 'Confirmed setting that has been verified.', 'Your email has been verified.'],
  ]) {
    const id = `checkbox-${severity}`;
    const statusState = () => evaluate(`(() => {
      const input = document.getElementById('${id}');
      const status = document.getElementById('${id}-status');
      return {checked: input.checked, mixed: input.indeterminate,
        invalid: input.getAttribute('aria-invalid'), type: status.dataset.type,
        message: status.textContent.trim(), description: document.getElementById('${id}-desc').textContent,
        links: input.getAttribute('aria-describedby').split(' ')};
    })()`);
    const expected = {checked: initial, mixed: false, invalid: severity === 'error' ? 'true' : null,
      type: severity, message, description, links: [`${id}-desc`, `${id}-status`]};
    assert.deepEqual(await statusState(), expected, `${severity}: initial state and linked validation feedback`);
    await evaluate(`document.getElementById('${id}').labels[0].click()`);
    await waitFor(`document.getElementById('${id}').dataset.checked === '${!initial}'`);
    assert.deepEqual(await statusState(), {...expected, checked: !initial}, `${severity}: feedback persists after label toggle`);
    await space(id);
    await waitFor(`document.getElementById('${id}').dataset.checked === '${initial}'`);
    assert.deepEqual(await statusState(), expected, `${severity}: keyboard toggle restores value without losing status`);
  }
  assert.equal(await evaluate(`document.getElementById('checkbox-action')
    .closest('.astryx-checkbox-input__control').dataset.size`), 'sm');
  for (const [id, checked, ariaFlag] of [
    ['checkbox-read-only', true, 'aria-readonly'],
    ['checkbox-disabled', false, 'aria-disabled'],
  ]) {
    await evaluate(`(() => {
      const input = document.getElementById(${JSON.stringify(id)});
      input.focus(); input.click(); input.labels[0].click();
    })()`);
    assert.deepEqual(await evaluate(`(() => {
      const input = document.getElementById(${JSON.stringify(id)});
      return [input.checked, input.indeterminate, input.disabled,
        document.activeElement === input, input.getAttribute(${JSON.stringify(ariaFlag)})];
    })()`), [checked, false, false, true, 'true'], `${id}: focusable but click/label activation blocked`);
  }
  assert.deepEqual(exceptions, []);
  console.log('CheckboxInput closure: controlled values, default flags, sizes and activation guards passed (not visual parity)');
});
