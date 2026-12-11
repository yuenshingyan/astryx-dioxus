import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8327'});
  await waitFor("document.querySelector('#policy-default input[type=time]')");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  for (const [id, isImmediate] of [
    ['policy-default', true],
    ['policy-complete', true],
    ['policy-deferred', false],
    ['policy-inherited-deferred', false],
    ['policy-override-complete', true],
    ['policy-nearest-complete', true],
    ['policy-inherited-complete', true],
    ['policy-override-deferred', false],
  ]) {
    const root = `document.getElementById(${JSON.stringify(id)})`;
    const time = `${root}.querySelector('input[type=time]')`;
    const date = `${root}.querySelector('input[type=date]')`;
    const status = `${root}.querySelector('.astryx-field-status')`;
    const output = `${root}.querySelector('output').textContent`;
    const edit = async (input, value, event = 'input') => {
      // Focus before editing: focusing a native date control after setting its
      // value can normalize its segments before the blur under test.
      await evaluate(`${input}.focus()`);
      await waitFor(`document.activeElement === ${input}`);
      await evaluate(`${input}.value = ${JSON.stringify(value)}; ${input}.dispatchEvent(new Event(${JSON.stringify(event)}, {bubbles:true}))`);
    };
    const enter = async input => evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true}))`);
    const blur = async input => {
      assert.ok(await evaluate(`document.hasFocus() && document.activeElement === ${input}`), `${id}: blur starts focused`);
      await evaluate(`${input}.blur()`);
      await waitFor(`document.activeElement !== ${input}`);
    };
    const assertTimeError = async shown => {
      await waitFor(`(${time}.getAttribute('aria-invalid') === 'true') === ${shown}`);
      assert.equal(await evaluate(`!!${status}`), shown, id);
      assert.equal(await evaluate(`${time}.closest('.astryx-date-time-input__segment').getAttribute('data-status')`), shown ? 'error' : null, id);
      assert.equal(await evaluate(output), '2026-03-10T14:30', id);
      if (shown) {
        assert.equal(await evaluate(`${status}.textContent.trim()`), 'Enter a time within the allowed range.', id);
        assert.ok(await evaluate(`${time}.getAttribute('aria-describedby').split(' ').includes(${status}.id)`), id);
        assert.equal(await evaluate(`${status}.dataset.variant`), 'detached', id);
      }
    };
    assert.deepEqual(await evaluate(`[${date}.min, ${date}.max, ${time}.min, ${time}.max]`),
      ['2026-03-10', '2026-03-10', '12:00', '18:00'], `${id}: native bound hints`);
    // Remove the OS hints to prove component validation, not browser validity,
    // refuses the edit. The controlled props remain bounded throughout.
    await evaluate(`for (const input of [${date}, ${time}]) { input.removeAttribute('min'); input.removeAttribute('max'); }`);
    await edit(time, '11:00');
    assert.ok(await evaluate(`${time}.validity.valid`), `${id}: time is natively valid without hints`);
    // Validation refuses the change even when presentation is deferred.
    await assertTimeError(isImmediate);
    await enter(time);
    await assertTimeError(true);
    await edit(time, '10:00');
    await assertTimeError(true); // Another invalid edit must not hide an already shown error.
    await edit(time, '14:30');
    await assertTimeError(false);
    await edit(time, '11:00');
    await blur(time);
    await assertTimeError(true);
    await edit(time, '14:30');
    await assertTimeError(false);

    // Native date refusals are deferred under BOTH policies.
    await edit(date, '2026-03-09');
    assert.ok(await evaluate(`${date}.validity.valid`), `${id}: date is natively valid without hints`);
    assert.equal(await evaluate(`${date}.hasAttribute('aria-invalid')`), false, id);
    assert.equal(await evaluate(`${date}.closest('.astryx-date-time-input__segment').hasAttribute('data-status')`), false, id);
    assert.equal(await evaluate(`!!${status}`), false, id);
    assert.equal(await evaluate(output), '2026-03-10T14:30', id);
    await enter(date);
    await waitFor(`${date}.getAttribute('aria-invalid') === 'true'`);
    assert.equal(await evaluate(`${status}.textContent.trim()`), 'Enter a date within the allowed range.', id);
    assert.equal(await evaluate(`${date}.closest('.astryx-date-time-input__segment').dataset.status`), 'error', id);
    assert.ok(await evaluate(`${date}.getAttribute('aria-describedby').split(' ').includes(${status}.id)`), id);
    await edit(date, '2026-03-08');
    await waitFor(`${date}.getAttribute('aria-invalid') === 'true' && ${status}`);
    assert.equal(await evaluate(output), '2026-03-10T14:30', `${id}: another rejected date keeps the shown error`);
    await edit(date, '2026-03-10');
    await waitFor(`!${date}.hasAttribute('aria-invalid') && !${status}`);
    await edit(date, '2026-03-09');
    await blur(date);
    await waitFor(`${date}.getAttribute('aria-invalid') === 'true'`);
    await edit(date, '2026-03-10');
    await waitFor(`!${date}.hasAttribute('aria-invalid') && !${status}`);

    await edit(time, '11:00');
    await enter(time);
    await assertTimeError(true);
    await edit(time, '', 'change');
    await waitFor(`${output} === '' && !${time}.hasAttribute('aria-invalid') && !${status}`);
  }
  // A caller-owned gate keeps the controlled prop stale while optimistic UI is checked.
  const transition = "document.getElementById('date-time-input-transition')";
  const transitionDate = `${transition}.querySelector('input[type=date]')`;
  const transitionTime = `${transition}.querySelector('input[type=time]')`;
  const hidden = `${transition}.querySelector('input[type=hidden]')`;
  const spinner = `${transition}.querySelector('.astryx-spinner')`;
  const clear = `${transition}.querySelector('button[aria-label="Clear Transition"]')`;
  const controlled = "document.getElementById('date-time-transition-controlled').textContent";
  const events = "document.getElementById('date-time-transition-events').textContent";
  const release = () => evaluate("document.getElementById('date-time-transition-release').click()");
  const editTransition = (input, value) => evaluate(`${input}.value = ${JSON.stringify(value)}; ${input}.dispatchEvent(new Event('change', {bubbles:true}))`);
  await editTransition(transitionTime, '15:31:46');
  await waitFor(`${transitionDate}.readOnly && ${transitionTime}.readOnly && ${spinner}`);
  assert.equal(await evaluate(events), 'change:2026-03-10T15:31:46,action:2026-03-10T15:31:46');
  assert.equal(await evaluate(controlled), '2026-03-10T14:30:45');
  assert.equal(await evaluate(`${hidden}.value`), '2026-03-10T15:31:46');
  assert.equal(await evaluate(`${transitionTime}.value`), '15:31:46');
  assert.ok(await evaluate(`!${clear} && [${transitionDate}, ${transitionTime}].every(input => input.getAttribute('aria-busy') === 'true')`));
  await editTransition(transitionDate, '2026-03-12');
  await editTransition(transitionTime, '17:00:00');
  assert.equal(await evaluate(events), 'change:2026-03-10T15:31:46,action:2026-03-10T15:31:46');
  assert.equal(await evaluate(`${hidden}.value`), '2026-03-10T15:31:46');
  await release();
  await waitFor(`${controlled} === '2026-03-10T15:31:46' && !${transitionTime}.readOnly && !${spinner} && ${clear}`);
  await evaluate(`${clear}.click()`);
  await waitFor(`${transitionTime}.readOnly && ${spinner} && ${hidden}.value === ''`);
  assert.equal(await evaluate(controlled), '2026-03-10T15:31:46');
  assert.equal(await evaluate(events), 'change:2026-03-10T15:31:46,action:2026-03-10T15:31:46,change:none,action:none');
  assert.deepEqual(await evaluate(`[${transitionDate}.value, ${transitionTime}.value]`), ['', '']);
  await release();
  await waitFor(`${controlled} === '' && !${transitionTime}.readOnly && !${spinner}`);

  const constraintRoot = "document.getElementById('date-time-input-constraints')";
  const constraintDate = `${constraintRoot}.querySelector('input[type=date]')`;
  await evaluate(`${constraintDate}.value = '2026-03-11'; ${constraintDate}.dispatchEvent(new Event('change', {bubbles:true}))`);
  await evaluate(`${constraintDate}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true}))`);
  await waitFor(`${constraintDate}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${constraintRoot}.querySelector('output').textContent`), '2026-03-10T14:30');
  assert.equal(await evaluate(`${constraintRoot}.querySelector('.astryx-field-status').textContent.trim()`), 'This date is unavailable.');
  await evaluate(`${constraintDate}.value = '2026-03-12'; ${constraintDate}.dispatchEvent(new Event('change', {bubbles:true}))`);
  await waitFor(`${constraintRoot}.querySelector('output').textContent === '2026-03-12T14:30' && !${constraintDate}.hasAttribute('aria-invalid')`);
  await evaluate(`${constraintDate}.value = '2026-03-11'; ${constraintDate}.dispatchEvent(new Event('change', {bubbles:true})); ${constraintDate}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true}))`);
  await waitFor(`${constraintDate}.getAttribute('aria-invalid') === 'true'`);
  await evaluate(`${constraintDate}.value = ''; ${constraintDate}.dispatchEvent(new Event('change', {bubbles:true}))`);
  await waitFor(`${constraintRoot}.querySelector('output').textContent === '' && !${constraintDate}.hasAttribute('aria-invalid') && !${constraintRoot}.querySelector('.astryx-field-status')`);
  // Native refusal precedence: caller errors need a message; other severities never mask rejection.
  for (const id of ['refusal-warning', 'refusal-success', 'refusal-error', 'refusal-empty-error', 'refusal-bare-error']) {
    const root = `document.getElementById('${id}')`;
    const date = `${root}.querySelector('input[type=date]')`;
    const time = `${root}.querySelector('input[type=time]')`;
    const status = `${root}.querySelector('.astryx-field-status')`;
    const callerWins = id === 'refusal-error';
    await evaluate(`${time}.value = '11:00'; ${time}.dispatchEvent(new Event('input', {bubbles:true}))`);
    await waitFor(`${status}?.textContent.trim() === ${JSON.stringify(callerWins ? 'Caller error' : 'Enter a time within the allowed range.')}`);
    assert.equal(await evaluate(`${time}.getAttribute('aria-invalid')`), 'true', id);
    assert.ok(await evaluate(`${time}.getAttribute('aria-describedby').split(' ').includes(${status}.id)`), id);
    await evaluate(`${date}.value = '2026-03-09'; ${date}.dispatchEvent(new Event('change', {bubbles:true})); ${date}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true}))`);
    await waitFor(`${status}?.textContent.trim() === ${JSON.stringify(callerWins ? 'Caller error' : 'Enter a date within the allowed range.')}`);
    // A date error replaces the visible time message, but must not discard its accessible description.
    assert.ok(await evaluate(`${time}.getAttribute('aria-describedby').split(' ').some(id => document.getElementById(id)?.textContent.trim() === ${JSON.stringify(callerWins ? 'Caller error' : 'Enter a time within the allowed range.')})`), id);
    await evaluate(`${date}.value = '2026-03-10'; ${date}.dispatchEvent(new Event('change', {bubbles:true}))`);
    await waitFor(`${status}?.textContent.trim() === ${JSON.stringify(callerWins ? 'Caller error' : 'Enter a time within the allowed range.')}`);
    assert.equal(await evaluate(`${time}.getAttribute('aria-invalid')`), 'true', `${id}: date recovery retains time rejection`);
  }

  const contract = "document.getElementById('date-time-input-dom-contract')";
  const contractDate = `${contract}.querySelector('input[type=date]')`;
  const contractTime = `${contract}.querySelector('input[type=time]')`;
  const contractEvents = `${contract}.querySelector('.events').textContent`;
  const reset = () => evaluate(`${contract}.querySelector('.reset').click()`);
  await evaluate(`${contract}.querySelector('.focus-ref').click()`);
  await waitFor(`document.activeElement === ${contractDate}`);
  assert.equal(await evaluate(`${contractDate}.id`), 'date-time-contract-date');
  assert.equal(await evaluate(`${contractDate}.getAttribute('aria-label')`), 'Contract date');
  assert.ok(await evaluate(`${contractDate}.getAttribute('aria-describedby').includes('date-time-contract-description')`));
  assert.ok(await evaluate(`!(${contractTime}.getAttribute('aria-describedby') ?? '').includes('date-time-contract-description')`));
  assert.ok(await evaluate(`${contract}.querySelector('.closure-row').style.columnGap === '13px' && !${contractDate}.style.columnGap && !${contractTime}.style.columnGap`));
  for (const [event, value, expected] of [['input', '2026-03-11', 'change,input'], ['change', '2026-03-12', 'change,dom-change']]) {
    await reset();
    await evaluate(`${contractDate}.value = '${value}'; ${contractDate}.dispatchEvent(new Event('${event}', {bubbles:true}))`);
    await waitFor(`${contractEvents} === '${expected}'`);
    assert.equal(await evaluate(`${contract}.querySelector('.value').textContent`), `${value}T14:30`);
  }
  await evaluate(`${contract}.querySelector('.lock').click()`);
  await waitFor(`${contractDate}.readOnly && ${contractTime}.readOnly`);
  for (const input of [contractDate, contractTime]) {
    await evaluate(`${input}.focus()`);
    await waitFor(`document.activeElement === ${input}`);
    assert.ok(await evaluate(`!${input}.disabled && ${input}.getAttribute('aria-disabled') === 'true'`));
    assert.ok(await evaluate(`${input}.getAttribute('aria-describedby').split(' ').some(id => document.getElementById(id)?.textContent === 'Contract is locked')`));
    assert.equal(await evaluate(`${input}.dispatchEvent(new MouseEvent('click', {bubbles:true, cancelable:true}))`), false, 'locked picker opening is canceled');
    assert.equal(await evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowUp', bubbles:true, cancelable:true}))`), false, 'locked typing/stepping is canceled');
    assert.equal(await evaluate(`${input}.dispatchEvent(new KeyboardEvent('keydown', {key:'Tab', bubbles:true, cancelable:true}))`), true, 'Tab is not canceled');
    await evaluate(`${input}.value = '${input === contractDate ? '2026-03-13' : '09:00'}'; ${input}.dispatchEvent(new Event('change', {bubbles:true}))`);
    assert.equal(await evaluate(`${contract}.querySelector('.value').textContent`), '2026-03-12T14:30');
  }
  await waitFor(`${contractDate}.value === '2026-03-12' && ${contractTime}.value === '14:30'`);
  assert.ok((await evaluate(contractEvents)).includes('click,key,key,dom-change'), 'caller handlers still run for blocked date events');
  assert.deepEqual(exceptions, []);
  console.log('DateTimeInput closure: native default, explicit, nearest FormLayout and override policies passed');
});
