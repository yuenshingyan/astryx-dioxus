import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8129'});
  const channel = priority => `document.querySelector('[data-astryx-live-region="${priority}"]')`;
  const current = `document.getElementById('field-status-current')`;
  const click = () => evaluate(`document.getElementById('field-status-change').click()`);
  await waitFor(`${channel('assertive')}?.textContent.includes('This field is required')`);
  await waitFor(`${channel('polite')}?.textContent.includes('Your changes have been saved')`);
  await evaluate(`window.fieldStatusChannels = [${channel('assertive')}, ${channel('polite')}]`);
  assert.deepEqual(await evaluate(`[${channel('assertive')}, ${channel('polite')}].map(region =>
    [region.getAttribute('role'), region.getAttribute('aria-live')])`),
  [['alert', 'assertive'], ['status', 'polite']]);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#field-status-examples h2')].map(heading => heading.textContent)`),
    ['FieldStatus — Basic', 'FieldStatus']);
  assert.deepEqual(await evaluate(`(() => {
    const nodes = [...document.querySelectorAll('#field-status-examples .astryx-field-status[data-variant="detached"]')];
    return nodes.map(node => [node.dataset.type, node.querySelector('.astryx-field-status-icon').getAttribute('aria-hidden'),
      [...node.querySelectorAll('svg')].filter(svg => getComputedStyle(svg).display !== 'none').length,
      node.hasAttribute('aria-live')]);
  })()`), ['error','success','error','warning','success'].map(type => [type, 'true', 1, false]));
  // Compare each named recipe independently: a flattened severity list can miss
  // feedback accidentally moved from Basic into the general Showcase.
  assert.deepEqual(await evaluate(`(() => {
    const headings = [...document.querySelectorAll('#field-status-examples h2')];
    return headings.map(heading => {
      const statuses = [];
      let explanation = '';
      for (let node = heading.nextElementSibling; node && !/^H[23]$/.test(node.tagName); node = node.nextElementSibling) {
        if (node.tagName === 'P') explanation += node.textContent;
        for (const status of node.querySelectorAll('.astryx-field-status')) {
          statuses.push([status.dataset.type, status.dataset.variant,
            status.querySelector('.astryx-field-status__content > span:last-child').textContent]);
        }
      }
      return [heading.textContent, explanation, statuses];
    });
  })()`), [
    ['FieldStatus — Basic', 'Use detached feedback below a checkbox, switch, or custom control when overlap would be awkward.', [
      ['error', 'detached', 'This field is required'],
      ['success', 'detached', 'Your changes have been saved'],
    ]],
    ['FieldStatus', '', [
      ['error', 'detached', 'This field is required'],
      ['warning', 'detached', 'This username is already taken by another team'],
      ['success', 'detached', 'Your changes have been saved'],
    ]],
  ]);
  const assertAttached = async (type, message, invalid, describedBy = 'field-status-current') => {
    assert.deepEqual(await evaluate(`(() => {
      const status = ${current};
      const input = document.getElementById('field-status-input');
      return [status.dataset.type, status.dataset.variant, status.textContent,
        status.querySelector('svg'), input.getAttribute('aria-invalid'),
        input.getAttribute('aria-describedby')];
    })()`), [type, 'attached', message, null, invalid, describedBy]);
  };
  assert.equal(await evaluate(current), null);
  await click();
  await waitFor(`${channel('polite')}.textContent.includes('Review your postal code')`);
  await assertAttached('warning', 'Review your postal code', null);
  assert.deepEqual(await evaluate(`(() => {
    const css = getComputedStyle(${current});
    const input = document.getElementById('field-status-input');
    return [css.pointerEvents, ${current}.getBoundingClientRect().top < input.getBoundingClientRect().bottom,
      !!${current}.querySelector('svg'), input.getAttribute('aria-describedby')];
  })()`), ['none', true, false, 'field-status-current']);
  await click();
  await waitFor(`${channel('assertive')}.textContent === 'Review your postal code'`);
  await assertAttached('error', 'Review your postal code', 'true');
  assert.equal(await evaluate(`${channel('assertive')}.getAttribute('role')`), 'alert');
  await click();
  await waitFor(`${channel('assertive')}.textContent === 'Enter a valid postal code'`);
  await assertAttached('error', 'Enter a valid postal code', 'true');
  await click();
  await waitFor(`${current}.textContent.trim() === ''`);
  await assertAttached('success', '', null, null);
  await click();
  await waitFor(`${channel('polite')}.textContent === 'Postal code verified'`);
  await assertAttached('success', 'Postal code verified', null);
  await click();
  await waitFor(`${current} === null`);
  assert.deepEqual(await evaluate(`(() => {
    const input = document.getElementById('field-status-input');
    return [input.getAttribute('aria-describedby'), input.getAttribute('aria-invalid')];
  })()`), [null, null]);

  // Mount and update the same visible description inside an existing polite log.
  await waitFor(`!${channel('polite')}.textContent && !${channel('assertive')}.textContent`);
  const controlGroup = `document.getElementById('field-status-input').parentElement`;
  await evaluate(`${controlGroup}.setAttribute('role', 'log')`);
  const assertOnlyLogOwnsMessage = async () => {
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.deepEqual(await evaluate(`[${current}.getAttribute('role'), ${current}.getAttribute('aria-live'),
      ${channel('polite')}.textContent, ${channel('assertive')}.textContent]`), [null, null, '', '']);
  };
  await click(); // conditional warning mount
  await waitFor(`${current}?.textContent === 'Review your postal code'`);
  await assertOnlyLogOwnsMessage();
  await click(); // same text, now an error
  await waitFor(`${current}.dataset.type === 'error'`);
  await assertOnlyLogOwnsMessage();
  await evaluate(`${controlGroup}.removeAttribute('role')`);
  await click();
  await waitFor(`${channel('assertive')}.textContent === 'Enter a valid postal code'`);

  // Observe all nonempty live writes, not just the last message left in a region.
  const form = `document.getElementById('field-status-validation-form')`;
  const name = 'field-status-validation-name';
  const city = 'field-status-validation-city';
  const submit = () => evaluate(`(() => {
    const button = document.getElementById('field-status-validation-submit');
    button.focus();
    ${form}.requestSubmit(button);
  })()`);
  const assertive = channel('assertive');
  const polite = channel('polite');
  const waitForClear = () => waitFor(`!${assertive}.textContent && !${polite}.textContent`);
  await waitForClear();
  await evaluate(`(() => {
    window.fieldStatusWrites = [];
    window.fieldStatusObservers = [${assertive}, ${polite}].map(region => {
      const observer = new MutationObserver(() => {
        if (region.textContent) window.fieldStatusWrites.push([region.getAttribute('aria-live'), region.textContent]);
      });
      observer.observe(region, {childList: true, subtree: true, characterData: true});
      return observer;
    });
  })()`);
  const takeWrites = () => evaluate('window.fieldStatusWrites.splice(0)');

  await submit();
  await waitFor(`['Enter your name', 'Enter your city'].every(error => window.fieldStatusWrites.some(([, text]) => text.includes(error)))`);
  await waitForClear();
  const initialWrites = await takeWrites();
  assert(initialWrites.every(([priority]) => priority === 'assertive'));
  assert.deepEqual(initialWrites.flatMap(([, text]) => text.match(/Enter your (name|city)|\S+/g)).sort(),
    ['Enter your city', 'Enter your name']);
  assert.deepEqual(await evaluate(`[${JSON.stringify(name)}, ${JSON.stringify(city)}].map(id => {
    const field = document.getElementById(id);
    return [field.getAttribute('aria-invalid'), document.getElementById(field.getAttribute('aria-describedby'))?.textContent];
  })`), [['true', 'Enter your name'], ['true', 'Enter your city']]);
  assert.equal(await evaluate('document.activeElement.id'), 'field-status-validation-submit');
  await evaluate(`window.fieldStatusDescriptions = ['${name}-error', '${city}-error'].map(id => document.getElementById(id))`);

  for (let repeat = 0; repeat < 2; repeat++) {
    await submit();
    await waitFor(`${polite}.textContent === '2 errors. Enter your name' && document.activeElement.id === '${name}'`);
    await waitForClear();
    assert.deepEqual(await takeWrites(), [['polite', '2 errors. Enter your name']]);
    assert.equal(await evaluate(`window.fieldStatusDescriptions.every(node => node.isConnected && document.getElementById(node.id) === node)`), true);
  }

  await evaluate(`document.getElementById('${name}').value = 'Ada'`);
  await submit();
  await waitFor(`!document.getElementById('${name}-error') && document.getElementById('${city}-error')`);
  assert.deepEqual(await evaluate(`[${JSON.stringify(name)}, ${JSON.stringify(city)}].map(id => {
    const field = document.getElementById(id);
    return [field.getAttribute('aria-invalid'), field.getAttribute('aria-describedby')];
  })`), [[null, null], ['true', `${city}-error`]]);
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.deepEqual(await takeWrites(), []);
  await submit();
  await waitFor(`${polite}.textContent === '1 error. Enter your city' && document.activeElement.id === '${city}'`);
  await waitForClear();
  assert.deepEqual(await takeWrites(), [['polite', '1 error. Enter your city']]);
  await evaluate('window.fieldStatusObservers.forEach(observer => observer.disconnect())');
  assert.equal(await evaluate(`window.fieldStatusChannels.every((node, index) =>
    node.isConnected && node === [${assertive}, ${polite}][index])`), true);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'forced-colors', value: 'active'}]});
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('.astryx-field-status')).outlineStyle`), 'solid');
  assert.deepEqual(exceptions, []);
  console.log('FieldStatus: placement, decorative glyph, live-region ownership, repeated submits and focus, and forced colors passed');
});
