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
