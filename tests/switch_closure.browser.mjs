import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral evidence only: this suite does not assert pinned appearance.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8318'});
  await waitFor(`Array.from(document.querySelectorAll('#switch-examples h3'))
    .some(node => node.textContent === 'Switch — With Status')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const cases = [
    {label: 'Accept terms and conditions', severity: 'error', checked: false, required: true,
      message: 'You must accept the terms to continue', description: ''},
    {label: 'Share usage data', severity: 'warning', checked: true, required: false,
      message: 'This data may be shared with partners',
      description: 'Help us improve by sharing anonymous usage statistics'},
    {label: 'Two-factor authentication', severity: 'success', checked: true, required: false,
      message: 'Your account is now more secure', description: ''},
  ];
  for (const entry of cases) {
    const field = `Array.from(document.querySelectorAll('#switch-examples .astryx-switch-field'))
      .find(node => node.querySelector('.astryx-switch-label')?.textContent.includes(${JSON.stringify(entry.label)}))`;
    const input = `(${field}).querySelector('input[role="switch"]')`;
    const inspect = () => evaluate(`(() => {
      const input = ${input};
      const field = ${field};
      const ids = (input.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean);
      const status = field.querySelector('[data-variant="detached"]');
      return {
        checked: input.checked, required: input.required,
        invalid: input.getAttribute('aria-invalid'),
        status: status?.dataset.type, message: status?.textContent,
        descriptions: ids.map(id => document.getElementById(id)?.textContent),
        ownsStatus: ids.includes(status?.id),
        labelTargetsInput: Array.from(field.querySelectorAll('label'))
          .some(label => label.htmlFor === input.id && label.textContent.includes(${JSON.stringify(entry.label)})),
      };
    })()`);
    const before = await inspect();
    assert.deepEqual(before, {
      checked: entry.checked, required: entry.required,
      invalid: entry.severity === 'error' ? 'true' : null,
      status: entry.severity, message: entry.message,
      descriptions: [entry.description, entry.message].filter(Boolean),
      ownsStatus: true, labelTargetsInput: true,
    }, `${entry.severity}: initial recipe and description associations`);
    await evaluate(`${input}.scrollIntoView({block: 'center'}); ${input}.focus()`);
    for (let activation = 0; activation < 2; activation++) {
      await send('Input.dispatchKeyEvent', {type: 'keyDown', key: ' ', code: 'Space', windowsVirtualKeyCode: 32, text: ' '});
      await send('Input.dispatchKeyEvent', {type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
      const checked = activation === 0 ? !entry.checked : entry.checked;
      await waitFor(`${input}.checked === ${checked} && ${input}.dataset.checked === '${checked}'`);
      assert.deepEqual(await inspect(), {...before, checked},
        `${entry.severity}: controlled toggle preserves caller-owned status and associations`);
      assert.ok(await evaluate(`document.activeElement === ${input}`));
    }
  }
  assert.deepEqual(exceptions, []);
});
console.log('Switch With Status: recipe states, associations, and keyboard toggles passed');
