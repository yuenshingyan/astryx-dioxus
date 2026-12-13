import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8159'});
  await waitFor(`!!document.getElementById('field-email')`);
  assert.deepEqual(await evaluate(`(() => {
    const input = document.getElementById('field-email');
    const aligned = document.getElementById('field-contact').closest('.astryx-field');
    const desc = document.getElementById('field-contact-desc');
    return [input.labels[0].textContent.startsWith('Email'), input.closest('.astryx-field').offsetWidth,
      getComputedStyle(aligned).display, desc.parentElement.contains(document.getElementById('field-contact')),
      desc.dataset.type, getComputedStyle(desc).display];
  })()`), [true, 320, 'contents', true, 'supporting', 'block']);
  assert.deepEqual(await evaluate(`['field-work-email', 'field-handle', 'field-key'].map(id => {
    const input = document.getElementById(id);
    const status = document.getElementById(id + '-status');
    const field = input.closest('.astryx-field');
    return [status.dataset.type, status.dataset.variant, input.getAttribute('aria-describedby'),
      field.contains(status) && !field.parentElement.closest('.astryx-field')];
  })`), [
    ['error', 'attached', 'field-work-email-desc field-work-email-status', true],
    ['warning', 'attached', 'field-handle-desc field-handle-status', true],
    ['success', 'attached', 'field-key-desc field-key-status', true],
  ]);
  // Recipe contracts: exact feedback and caller-visible values, not paint parity.
  assert.deepEqual(await evaluate(`['field-work-email', 'field-handle', 'field-key'].map(id => {
    const input = document.getElementById(id);
    return [input.value, input.getAttribute('aria-invalid'),
      document.getElementById(id + '-status').textContent.trim(),
      document.getElementById(id + '-desc').textContent.trim()];
  })`), [
    ['bad-email', 'true', 'Please enter a valid email address', 'Enter your work email'],
    ['admin', null, 'This username is reserved for administrators', 'Choose a unique username'],
    ['example-key', null, 'API key is valid and active', 'Paste your API key'],
  ]);
  assert.deepEqual(await evaluate(`['field-contact', 'field-password'].map(id => {
    const input = document.getElementById(id);
    const description = document.getElementById(id + '-desc');
    return [input.labels[0].textContent, input.type, input.placeholder,
      input.getAttribute('aria-describedby'), description.textContent,
      input.labels[0].contains(description)];
  })`), [
    ['Email', 'email', 'you@example.com', 'field-contact-desc',
      "We'll send a confirmation link to this address", false],
    ['Password', 'password', 'Create a password', 'field-password-desc',
      'At least 8 characters with one uppercase letter', false],
  ]);
  const recipeAX = (await send('Accessibility.getFullAXTree')).nodes.filter(node => !node.ignored);
  for (const [name, description] of [
    ['Email', 'Enter your work email Please enter a valid email address'],
    ['Username', 'Choose a unique username This username is reserved for administrators'],
    ['API Key', 'Paste your API key API key is valid and active'],
    ['Email', "We'll send a confirmation link to this address"],
  ]) {
    assert.ok(recipeAX.some(node => node.role?.value === 'textbox'
      && node.name?.value === name && node.description?.value === description),
    `recipe AX name/description: ${name} / ${description}`);
  }
  assert.deepEqual(await evaluate(`['field-username', 'field-backup'].map(id => {
    const input = document.getElementById(id);
    return [input.labels[0].querySelector('.astryx-field-label__marker').textContent.trim(),
      input.getAttribute('aria-required')];
  })`), [['∙ Required', 'true'], ['∙ Optional', null]]);
  await evaluate(`document.getElementById('field-email-desc').click()`);
  assert.equal(await evaluate(`document.activeElement.id`), 'field-email');
  await send('Input.insertText', {text: 'invalid'});
  await waitFor(`document.getElementById('field-email-status')?.textContent.includes('Enter a valid email address.')`);
  assert.deepEqual(await evaluate(`(() => {
    const status = document.getElementById('field-email-status');
    const control = document.getElementById('field-email');
    return [getComputedStyle(status).zIndex, status.offsetWidth, control.offsetWidth];
  })()`), ['-1', 320, 320]);
  // Whole-field sizing is a geometry contract, not a raster-parity claim.
  for (const direction of ['ltr', 'rtl']) {
    for (const width of [320, 160, 96]) {
      assert.ok(await evaluate(`(() => {
        const input = document.getElementById('field-email');
        const field = input.closest('.astryx-field');
        field.style.width = '${width}px';
        field.dir = '${direction}';
        const parts = [field.querySelector('.astryx-field-label__group'),
          field.querySelector('.astryx-field__control-status'), input,
          document.getElementById('field-email-status')];
        const bounds = field.getBoundingClientRect();
        return Math.abs(bounds.width - ${width}) < 1
          && getComputedStyle(field).minWidth === '0px'
          && parts.every(part => {
            const box = part.getBoundingClientRect();
            return Math.abs(box.left - bounds.left) < 1
              && Math.abs(box.right - bounds.right) < 1;
          });
      })()`), `label/control/status edges align at ${width}px ${direction}`);
    }
  }
  await evaluate(`(() => {
    const field = document.getElementById('field-email').closest('.astryx-field');
    field.style.width = '320px';
    field.removeAttribute('dir');
  })()`);
  assert.deepEqual(await evaluate(`['field-filter-query', 'field-contact', 'field-password',
    'field-username', 'field-backup', 'field-work-email', 'field-handle', 'field-key'].map(id => {
      const input = document.getElementById(id);
      const field = input.closest('.astryx-field');
      return [input.labels.length, !!field, !!field.parentElement.closest('.astryx-field'),
        field.querySelectorAll('.astryx-field').length];
    })`), Array.from({length: 8}, () => [1, true, false, 0]));
  const axNodes = async () => (await send('Accessibility.getFullAXTree')).nodes.filter(node => !node.ignored);
  const email = (await axNodes()).find(node => node.role?.value === 'textbox' &&
    node.description?.value === 'We will never share your email. Enter a valid email address.');
  assert.equal(email?.name?.value, 'Email Required');
  assert.equal(email?.properties.find(({name}) => name === 'required')?.value.value, true);
  assert.equal(email?.properties.find(({name}) => name === 'invalid')?.value.value, 'true');
  await waitFor(`document.querySelector('[data-astryx-live-region="assertive"]')?.textContent.includes('Enter a valid email address.')`);
  await send('Input.insertText', {text: '@example.com'});
  await waitFor(`!document.getElementById('field-email-status')`);
  assert.equal(await evaluate(`document.activeElement.id`), 'field-email');
  const help = `document.querySelector('label[for="field-password"] + button')`;
  await waitFor(`!!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${help})`);
  assert.equal(await evaluate(`${help}.getAttribute('aria-label')`), 'About Password');
  assert.equal(await evaluate(`document.getElementById('field-password').getAttribute('aria-describedby')`), 'field-password-desc');
  await evaluate(`${help}.click()`);
  await waitFor(`${help}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`document.activeElement.id`), 'field-email');
  const confidence = `document.getElementById('confidence-slider')`;
  const feedback = `document.getElementById('confidence-feedback')`;
  const slider = async () => (await axNodes()).find(node => node.role?.value === 'slider' &&
    node.description?.value === 'Choose how strict the review should be. Recommended default');
  assert.deepEqual(await evaluate(`[${confidence}.labels[0].textContent, ${confidence}.value,
    ${confidence}.getAttribute('aria-describedby'), ${feedback}.dataset.type, ${feedback}.dataset.variant,
    ${feedback}.hasAttribute('aria-live'), ${confidence}.hasAttribute('aria-invalid')]`),
  ['Confidence', '60', 'confidence-help confidence-feedback', 'success', 'detached', false, false]);
  assert.equal((await slider())?.name?.value, 'Confidence');
  // Emulate caller overrides on the native child; Field must not fold help or
  // status into its name. CDP reports the computed tree, not spoken output.
  await evaluate(`(() => {
    ${confidence}.setAttribute('aria-label', 'Caller name');
    ${confidence}.setAttribute('aria-description', 'Caller fallback');
  })()`);
  assert.equal((await slider())?.name?.value, 'Caller name');
  await evaluate(`${confidence}.setAttribute('aria-labelledby', 'confidence-help')`);
  assert.equal((await slider())?.name?.value, 'Choose how strict the review should be.');

  for (const direction of ['ltr', 'rtl']) {
    const measure = width => evaluate(`(() => {
      const row = document.getElementById('field-filter-bar');
      row.style.inlineSize = '${width}px';
      row.dir = '${direction}';
      const bounds = row.getBoundingClientRect();
      const search = row.querySelector('#field-filter-query').closest('.astryx-text-input').getBoundingClientRect();
      const selectors = Array.from(row.querySelectorAll('select'), select => select.getBoundingClientRect());
      return {
        selectorCount: selectors.length,
        fillsRow: Math.abs(search.width - bounds.width) < 1,
        sharesLine: selectors.every(rect => Math.abs((rect.top + rect.bottom) - (search.top + search.bottom)) < 2),
        wraps: selectors.every(rect => rect.top >= search.bottom),
        firstSelectorWidth: selectors[0]?.width,
        fits: row.scrollWidth <= row.clientWidth && [search, ...selectors].every(rect =>
          rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1),
      };
    })()`);
    const wide = await measure(900);
    assert.equal(wide.selectorCount, 3);
    assert.ok(wide.sharesLine && wide.fits && !wide.fillsRow, `${direction}: ${JSON.stringify(wide)}`);
    const narrow = await measure(320);
    assert.ok(narrow.wraps && narrow.fillsRow && narrow.fits, `${direction}: ${JSON.stringify(narrow)}`);
    const constrained = await measure(120);
    assert.ok(constrained.fits && constrained.firstSelectorWidth < wide.firstSelectorWidth,
      `${direction}: ${JSON.stringify(constrained)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('Field: DOM/AX associations, validation, retained focus and LTR/RTL filter sizing passed');
});
