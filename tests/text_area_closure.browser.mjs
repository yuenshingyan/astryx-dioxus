import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only. No raster reference or spoken-output claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  // Names are shared with other showcase components; identify AX nodes by DOM identity.
  const accessibleControl = async expression => {
    const {result} = await send('Runtime.evaluate', {expression});
    assert.ok(result.objectId, `Native control exists: ${expression}`);
    try {
      const {node: {backendNodeId}} = await send('DOM.describeNode', {objectId: result.objectId});
      const {nodes} = await send('Accessibility.getPartialAXTree', {backendNodeId, fetchRelatives: false});
      const control = nodes.find(node => !node.ignored && node.backendDOMNodeId === backendNodeId);
      assert.equal(control?.role?.value, 'textbox');
      return control;
    } finally {
      await send('Runtime.releaseObject', {objectId: result.objectId});
    }
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8322'});
  await waitFor(`document.getElementById('description-area')?.value === 'Initial description'`);
  const showcase = `Array.from(document.querySelectorAll('#text-area-examples h3')).find(node => node.textContent === 'Text Area').nextElementSibling.querySelector('textarea')`;
  assert.deepEqual(await evaluate(`(() => {
    const control = ${showcase};
    return [control.value, control.placeholder, control.labels[0].textContent.trim(),
      control.rows, control.hasAttribute('maxlength')];
  })()`), ['', 'Enter a description...', 'Description', 3, false]);
  await evaluate(`(${showcase}).focus()`);
  await send('Input.insertText', {text: 'A description 😀🇺🇸'});
  await waitFor(`(${showcase}).value === 'A description 😀🇺🇸'`);
  // A placeholder is not the accessible name and disappears independently of it.
  assert.equal(await evaluate(`(${showcase}).matches(':placeholder-shown')`), false);
  const description = await accessibleControl(showcase);
  assert.equal(description.name?.value, 'Description');
  assert.equal(description.value?.value, 'A description 😀🇺🇸');
  // Select each named upstream recipe, not the separate event/form demo above it.
  const recipe = title => `Array.from(document.querySelectorAll('#text-area-examples h3')).find(node => node.textContent === ${JSON.stringify(title)}).nextElementSibling`;
  const states = recipe('TextArea — States');
  assert.deepEqual(await evaluate(`Array.from((${states}).querySelectorAll('textarea'), control => [
    control.labels[0].textContent.trim(), control.value, control.placeholder,
    control.getAttribute('aria-required'), control.getAttribute('aria-disabled'),
    control.getAttribute('aria-busy'), control.readOnly, control.disabled,
    !!control.parentElement.querySelector('.astryx-text-area__loading .astryx-spinner')
  ])`), [
    ['Required field ∙ Required', '', 'Describe the issue...', 'true', null, null, false, false, false],
    ['Disabled field', 'This field is disabled and cannot be edited.', '', null, 'true', null, true, false, false],
    ['Loading field', '', 'Generating summary...', null, null, 'true', false, false, true],
  ]);
  const required = `(${states}).querySelectorAll('textarea')[0]`;
  await evaluate(`${required}.focus()`);
  await send('Input.insertText', {text: 'Describe the problem 😀'});
  await waitFor(`${required}.value === 'Describe the problem 😀'`);
  const disabled = `(${states}).querySelectorAll('textarea')[1]`;
  await evaluate(`${disabled}.focus(); ${disabled}.select()`);
  await send('Input.insertText', {text: 'must not replace disabled text'});
  assert.deepEqual(await evaluate(`[${disabled}.value, document.activeElement === ${disabled}, ${disabled}.tabIndex]`),
    ['This field is disabled and cannot be edited.', true, 0]);
  const loading = `(${states}).querySelectorAll('textarea')[2]`;
  // This pinned recipe intentionally declines edits; the event demo tests a caller that accepts them.
  await evaluate(`${loading}.focus()`);
  await send('Input.insertText', {text: 'declined edit'});
  await waitFor(`${loading}.value === ''`);
  assert.deepEqual(await evaluate(`[document.activeElement === ${loading}, ${loading}.getAttribute('aria-busy'), ${loading}.readOnly]`), [true, 'true', false]);

  const validation = recipe('TextArea — Validation');
  assert.deepEqual(await evaluate(`Array.from((${validation}).querySelectorAll('textarea'), control => {
    const messageId = control.getAttribute('aria-describedby');
    const message = messageId ? document.getElementById(messageId) : null;
    return [control.labels[0].textContent.trim(), control.value,
      control.parentElement.getAttribute('data-status'), control.getAttribute('aria-invalid'),
      message?.textContent ?? null, message?.getAttribute('data-variant') ?? null,
      !!control.parentElement.querySelector('.astryx-text-area__status-icon')];
  })`), [
    ['Error message', 'Fix the', 'error', 'true', 'Description must be at least 20 characters.', 'attached', true],
    ['Warning message', 'Summarize the Q2 results', 'warning', null, 'Consider adding more detail for clarity.', 'attached', true],
    ['Success message', 'Redesign the onboarding flow to reduce drop-off by 15% in Q3. Focus on simplifying the account creation step and adding a progress indicator.', 'success', null, 'Looks good — clear and actionable.', 'attached', true],
    ['Error without message', 'Invalid content', 'error', 'true', null, null, true],
  ]);
  for (const [index, label, message] of [
    [0, 'Error message', 'Description must be at least 20 characters.'],
    [1, 'Warning message', 'Consider adding more detail for clarity.'],
    [2, 'Success message', 'Looks good — clear and actionable.'],
    [3, 'Error without message', ''],
  ]) {
    const control = `(${validation}).querySelectorAll('textarea')[${index}]`;
    await evaluate(`${control}.focus(); ${control}.select()`);
    await send('Input.insertText', {text: `Edited ${label}`});
    await waitFor(`${control}.value === ${JSON.stringify(`Edited ${label}`)}`);
    const textbox = await accessibleControl(control);
    assert.equal(textbox.name?.value, label);
    assert.equal(textbox.value?.value, `Edited ${label}`);
    assert.equal(textbox.description?.value ?? '', message);
  }

  const iconField = `(${recipe('TextArea — Icon')}).querySelector('textarea')`;
  assert.deepEqual(await evaluate(`(() => {
    const control = ${iconField};
    const description = document.getElementById(control.getAttribute('aria-describedby'));
    const icon = control.parentElement.querySelector('.astryx-text-area__icon');
    return [control.placeholder, description.textContent, icon.getAttribute('aria-hidden'),
      !!icon.querySelector('svg'), control.contains(icon)];
  })()`), ['What was discussed?', 'Capture key decisions and action items.', 'true', true, false]);
  assert.equal(await evaluate(`(${iconField}).value`), '');
  await evaluate(`(${iconField}).focus()`);
  await send('Input.insertText', {text: 'Decision: ship\nAction: review'});
  await waitFor(`(${iconField}).value === 'Decision: ship\\nAction: review'`);
  const notes = await accessibleControl(iconField);
  assert.equal(notes.name?.value, 'Meeting notes');
  assert.equal(notes?.description?.value, 'Capture key decisions and action items.');
  assert.equal(notes?.value?.value, 'Decision: ship\nAction: review');
  assert.deepEqual(exceptions, []);
  console.log('TextArea closure: placeholder, required/disabled/loading, validation messages, and compose-icon recipe assertions passed');
});
