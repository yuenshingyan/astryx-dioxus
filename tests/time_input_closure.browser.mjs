import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral contract only: this suite makes no screenshot/device-picker claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const field = id => `document.getElementById('time-closure-${id}')`;
  const type = async (id, expected) => {
    await waitFor(`${field(id)}?.type === ${JSON.stringify(expected)}`);
    assert.equal(await evaluate(`${field(id)}.type`), expected, id);
  };
  const value = async (id, expected, native) => {
    const text = native
      ? `${field(id)}.parentElement.querySelector('.astryx-time-input__overlay').textContent`
      : `${field(id)}.value`;
    await waitFor(`${text} === ${JSON.stringify(expected)}`);
    assert.equal(await evaluate(text), expected, id);
  };
  const pointer = async coarse => {
    await send('Emulation.setTouchEmulationEnabled', {enabled: coarse, maxTouchPoints: 1});
    await send('Emulation.setDeviceMetricsOverride', {
      width: coarse ? 390 : 1200, height: coarse ? 844 : 1600,
      deviceScaleFactor: 1, mobile: coarse,
    });
    await waitFor(`matchMedia('(pointer: coarse)').matches === ${coarse}`);
  };
  await pointer(false);
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8326'});
  await waitFor(field('text'));
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  try {
    for (const coarse of [false, true, false]) {
      await pointer(coarse);
      for (const id of ['text', 'popover', 'never', 'override-text']) await type(id, 'text');
      for (const id of ['always', 'override-native']) {
        await type(id, 'time');
        assert.equal(await evaluate(`${field(id)}.value`), '14:30:45');
        assert.equal(await evaluate(`${field(id)}.step`), '1');
      }
      await type('touch', coarse ? 'time' : 'text');
      await waitFor(`document.getElementById('time-input-showcase').type === '${coarse ? 'time' : 'text'}'`);
      assert.equal(await evaluate("document.getElementById('time-input-increment').type"), 'text');
      // Seconds independently retain the default adaptive typed surface.
      assert.equal(await evaluate(`Array.from(document.querySelectorAll('#time-input-examples input')).find(input => input.labels?.[0]?.textContent === 'With seconds').type`), 'text');
      for (const [id, expected] of [
        ['prefer-12', '2:30 pm'], ['fixed-24', '14:30'],
        ['prefer-24', '14:30'], ['fixed-12', '2:30 PM'],
      ]) {
        await type(id, coarse ? 'time' : 'text');
        await value(id, expected, coarse);
        if (coarse) assert.equal(await evaluate(`${field(id)}.value`), '14:30');
      }
      await evaluate(`${field('popover')}.focus(); ${field('popover')}.click()`);
      assert.equal(await evaluate("document.querySelectorAll('#time-input-closure [role=dialog], #time-input-closure [aria-haspopup]').length"), 0);
    }
    await pointer(false);
    const press = async (id, key) => {
      await evaluate(`document.getElementById('${id}').dispatchEvent(new KeyboardEvent('keydown', {key: '${key}', bubbles:true, cancelable:true}))`);
    };
    const step = "document.getElementById('time-step-default')";
    await press('time-step-default', 'ArrowUp');
    await waitFor(`${step}.value === '09:01'`);
    await press('time-step-default', 'ArrowUp');
    assert.equal(await evaluate(`${step}.value`), '09:01', 'max rejects arrow step');
    await press('time-step-default', 'ArrowDown');
    await waitFor(`${step}.value === '09:00'`);
    await press('time-step-default', 'ArrowDown');
    assert.equal(await evaluate(`${step}.value`), '09:00', 'min rejects arrow step');
    for (const key of ['ArrowUp', 'ArrowDown']) {
      await press('time-step-fractional', key);
      assert.equal(await evaluate("document.getElementById('time-step-fractional').value"), '09:00');
    }
    // :17–:19 exercise the named recipes and their controlled ISO values.
    // These comparisons verify behavior, not pinned appearance.
    const recipe = id => `document.getElementById('time-input-${id}')`;
    const recipeOutput = id => `document.getElementById('time-input-${id}-value').textContent`;
    const recipeSettle = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const recipeEdit = async (id, text, expected) => {
      await evaluate(`${recipe(id)}.focus()`);
      await waitFor(`document.activeElement === ${recipe(id)}`);
      await recipeSettle();
      await evaluate(`${recipe(id)}.value = ${JSON.stringify(text)}; ${recipe(id)}.dispatchEvent(new Event('input', {bubbles:true}))`);
      await press(`time-input-${id}`, 'Enter');
      await waitFor(`${recipeOutput(id)} === ${JSON.stringify(expected)}`);
      assert.equal(await evaluate(recipeOutput(id)), expected, `${id}: committed ISO value`);
      await evaluate(`${recipe(id)}.blur()`);
      await recipeSettle();
    };
    assert.equal(await evaluate(`${recipe('12-hour')}.value`), '2:30 PM');
    assert.equal(await evaluate(`${recipe('24-hour')}.value`), '14:30');
    assert.ok(await evaluate(`${recipe('seconds')}.value.includes(':30:45')`));
    for (const [id, text, iso] of [
      ['12-hour', '12:05 AM', '00:05'], ['12-hour', '12:05 PM', '12:05'],
      ['24-hour', '23:59', '23:59'], ['seconds', '23:59:58', '23:59:58'],
    ]) await recipeEdit(id, text, iso);
    assert.equal(await evaluate(`${recipe('12-hour')}.value`), '12:05 PM');
    assert.equal(await evaluate(`${recipe('24-hour')}.value`), '23:59');
    assert.equal(await evaluate(recipeOutput('increment')), '09:00');
    for (const [key, expected] of [
      ['ArrowUp', '09:15'], ['ArrowUp', '09:30'],
      ['ArrowDown', '09:15'], ['ArrowDown', '09:00'],
    ]) {
      await press('time-input-increment', key);
      await waitFor(`${recipeOutput('increment')} === '${expected}'`);
      assert.equal(await evaluate(recipeOutput('increment')), expected, '15-minute arrow cadence');
    }
    await evaluate(`${recipe('increment')}.closest('.astryx-time-input__entry').querySelector('button[aria-label="Clear Appointment slot"]').click()`);
    await waitFor(`${recipeOutput('increment')} === '' && ${recipe('increment')}.value === ''`);
    const defaultEntry = `${recipe('default')}.closest('.astryx-time-input__entry')`;
    assert.equal(await evaluate(`${recipe('default')}.value`), '');
    assert.equal(await evaluate(`${recipe('default')}.getAttribute('aria-invalid')`), null);
    assert.equal(await evaluate(`${defaultEntry}.dataset.status ?? null`), null);
    await recipeEdit('default', '13:15', '13:15');
    for (const [id, initial, message] of [
      ['error', '22:00', 'Time must be during business hours'],
      ['warning', '07:00', 'Early morning — are you sure?'],
      ['success', '10:00', 'Time slot is available'],
    ]) {
      assert.equal(await evaluate(recipeOutput(id)), initial);
      for (const afterEdit of [false, true]) {
        if (afterEdit) await recipeEdit(id, '13:15', '13:15');
        assert.equal(await evaluate(`${recipe(id)}.dataset.status`), id, `${id}: caller severity retained`);
        assert.equal(await evaluate(`${recipe(id)}.getAttribute('aria-invalid')`), id === 'error' ? 'true' : null);
        assert.equal(await evaluate(`document.getElementById('time-input-${id}-status').textContent`), message);
        assert.ok(await evaluate(`${recipe(id)}.getAttribute('aria-describedby').split(' ').includes('time-input-${id}-status')`));
      }
    }
    const disabledBefore = await evaluate(`${recipe('disabled')}.value`);
    assert.equal(await evaluate(`${recipe('disabled')}.getAttribute('aria-disabled')`), 'true');
    assert.equal(await evaluate(`${recipe('disabled')}.readOnly`), true);
    for (const key of ['ArrowUp', 'ArrowDown']) {
      await press('time-input-disabled', key);
      await recipeSettle();
      assert.equal(await evaluate(`${recipe('disabled')}.value`), disabledBefore, 'disabled recipe does not step');
    }
    const transition = "document.getElementById('time-transition-input')";
    const events = "document.getElementById('time-transition-events').textContent";
    const controlled = "document.getElementById('time-transition-controlled').textContent";
    const spinner = "document.querySelector('#time-transition .astryx-spinner[aria-hidden=true]')";
    await press('time-transition-input', 'ArrowUp');
    await waitFor(`${events} === 'change:14:31:45,action:14:31:45' && ${transition}.getAttribute('aria-busy') === 'true'`);
    assert.equal(await evaluate(controlled), '14:30:45', 'caller has not committed yet');
    assert.equal(await evaluate(`${transition}.value`), '14:31:45', 'optimistic ISO seconds displayed');
    assert.ok(await evaluate(`!!${spinner}`));
    await press('time-transition-input', 'ArrowUp');
    assert.equal(await evaluate(events), 'change:14:31:45,action:14:31:45', 'pending action prevents duplicate mutation');
    await evaluate("document.getElementById('time-transition-release').click()");
    await waitFor(`${controlled} === '14:31:45' && !${transition}.hasAttribute('aria-busy') && !${spinner}`);
    await evaluate("document.querySelector('#time-transition button[aria-label=\"Clear Transition\"]').click()");
    await waitFor(`${events} === 'change:14:31:45,action:14:31:45,change:none,action:none'`);
    assert.equal(await evaluate(`${transition}.value`), '', 'clear is optimistic None');
    await evaluate("document.getElementById('time-transition-release').click()");
    await waitFor(`${controlled} === '' && !${transition}.hasAttribute('aria-busy')`);
    assert.equal(await evaluate("document.querySelectorAll('#time-transition .astryx-input-clear-button').length"), 0);
    // Entry rejection contract (:09–:12). These are DOM/live-region assertions,
    // not claims about pixels or spoken output.
    const entry = id => `document.getElementById('time-error-${id}')`;
    const reports = id => `document.getElementById('time-error-${id}-events').textContent`;
    const settle = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const edit = async (id, text, native = false) => {
      // Focus before editing, as a user would. Let focus-triggered renders finish
      // before changing the draft; focus/blur in one task is not a user commit.
      await evaluate(`${entry(id)}.focus()`);
      await waitFor(`document.activeElement === ${entry(id)}`);
      await settle();
      await evaluate(`${entry(id)}.value = ${JSON.stringify(text)}; ${entry(id)}.dispatchEvent(new Event('${native ? 'change' : 'input'}', {bubbles:true}))`);
      await settle();
    };
    const commit = async (id, blur = false) => {
      if (blur) {
        assert.equal(await evaluate(`document.activeElement === ${entry(id)}`), true, `${id} focused before blur commit`);
        await evaluate(`${entry(id)}.blur()`);
        await waitFor(`document.activeElement !== ${entry(id)}`);
      } else await press(`time-error-${id}`, 'Enter');
      await settle();
    };
    const click = async (id, action) => {
      await evaluate(`document.getElementById('time-error-${id}-${action}').click()`);
      await settle();
    };
    const state = async (id, invalid, expectedReports) => {
      await waitFor(`${reports(id)} === ${JSON.stringify(expectedReports.join('\n'))} && ${entry(id)}.getAttribute('aria-invalid') === ${invalid ? "'true'" : 'null'}`);
      assert.equal(await evaluate(`${entry(id)}.getAttribute('aria-invalid')`), invalid ? 'true' : null, id);
      assert.equal(await evaluate(`${entry(id)}.closest('.astryx-time-input__entry').dataset.status ?? null`), invalid ? 'error' : null, `${id} invalid styling selector`);
      assert.equal(await evaluate(`!!document.getElementById('time-error-${id}-status')`), invalid, `${id} message timing`);
    };
    await evaluate(`window.timeErrorAnnouncements = [];
      window.timeErrorObserver = new MutationObserver(records => {
        for (const record of records) {
          const element = record.target.nodeType === Node.ELEMENT_NODE ? record.target : record.target.parentElement;
          const live = element?.closest('[data-astryx-live-region], [data-astryx-modal-live-region]');
          if (live?.textContent.includes('Enter a valid time.')) window.timeErrorAnnouncements.push(live.textContent);
        }
      });
      window.timeErrorObserver.observe(document.body, {subtree:true, childList:true, characterData:true});`);
    try {
      await edit('announcement', '08:30');
      await state('announcement', false, []);
      // Allow the live-region queue to drain before asserting non-announcement.
      await evaluate('new Promise(resolve => setTimeout(resolve, 250))');
      assert.deepEqual(await evaluate('window.timeErrorAnnouncements'), [], 'deferred edit does not announce');
      await commit('announcement');
      await state('announcement', true, ['OutOfRange|08:30|08:30']);
      await waitFor('window.timeErrorAnnouncements.length > 0');
      assert.ok(await evaluate("window.timeErrorAnnouncements.every(text => text.includes('Enter a valid time.'))"));
      await edit('announcement', '');
      await state('announcement', false, ['OutOfRange|08:30|08:30', 'null']);
    } finally {
      await evaluate('window.timeErrorObserver.disconnect()');
    }
    for (const id of ['fallback', 'own-complete']) {
      await edit(id, '08:30');
      await state(id, true, ['OutOfRange|08:30|08:30']);
      assert.equal(await evaluate(`${entry(id)}.value`), '08:30', 'rejected text retained');
      await commit(id);
      await commit(id, true);
      await state(id, true, ['OutOfRange|08:30|08:30']); // no duplicate reports
      await edit(id, '10:15');
      await state(id, false, ['OutOfRange|08:30|08:30', 'null']);
      await edit(id, 'not a time');
      await state(id, false, ['OutOfRange|08:30|08:30', 'null']);
      await commit(id, true);
      await state(id, true, ['OutOfRange|08:30|08:30', 'null', 'Unreadable|not a time|none']);
      assert.equal(await evaluate(`${entry(id)}.value`), 'not a time');
      await edit(id, '');
      await state(id, false, ['OutOfRange|08:30|08:30', 'null', 'Unreadable|not a time|none', 'null']);
    }
    // Inner provider overrides outer; own BlurOrEnter overrides outer Complete.
    for (const id of ['inherited', 'deferred']) {
      await edit(id, '08:30');
      await state(id, false, []);
      await commit(id);
      await state(id, true, ['OutOfRange|08:30|08:30']);
      await edit(id, 'still wrong');
      await state(id, true, ['OutOfRange|08:30|08:30']);
      await commit(id, true);
      await state(id, true, ['OutOfRange|08:30|08:30', 'Unreadable|still wrong|none']);
      await commit(id);
      await state(id, true, ['OutOfRange|08:30|08:30', 'Unreadable|still wrong|none']);
      await edit(id, '10:30');
      await state(id, false, ['OutOfRange|08:30|08:30', 'Unreadable|still wrong|none', 'null']);
    }
    // In 12h fields, 1–12 requires a period, but 0 and 13–23 do not.
    let twelveReports = [];
    for (const [text, iso, complete] of [
      ['8:30', '08:30', false], ['8:30 AM', '08:30', true],
      ['00:30', '00:30', true], ['23:30', '23:30', true],
    ]) {
      await edit('twelve', text);
      if (!complete) {
        await state('twelve', false, twelveReports);
        await commit('twelve');
      }
      twelveReports.push(`OutOfRange|${text}|${iso}`);
      await state('twelve', true, twelveReports);
      await edit('twelve', '');
      twelveReports.push('null');
      await state('twelve', false, twelveReports);
    }
    // Constraint updates recompute committed drafts; value/disable/unmount clear.
    let dynamic = ['OutOfRange|08:30|08:30', 'Unreadable|still wrong|none', 'null'];
    await edit('deferred', '08:30');
    await commit('deferred');
    dynamic.push('OutOfRange|08:30|08:30');
    await state('deferred', true, dynamic);
    await click('deferred', 'bounds');
    dynamic.push('null');
    await state('deferred', false, dynamic);
    await click('deferred', 'bounds');
    dynamic.push('OutOfRange|08:30|08:30');
    await state('deferred', true, dynamic);
    await click('deferred', 'replace');
    dynamic.push('null');
    await state('deferred', false, dynamic);
    assert.equal(await evaluate(`${entry('deferred')}.value`), '11:00');
    await edit('deferred', 'garbage');
    await commit('deferred');
    dynamic.push('Unreadable|garbage|none');
    await state('deferred', true, dynamic);
    await click('deferred', 'disable');
    dynamic.push('null');
    await state('deferred', false, dynamic);
    assert.equal(await evaluate(`${entry('deferred')}.value`), '11:00');
    await click('deferred', 'disable');
    await edit('deferred', 'garbage');
    await commit('deferred');
    dynamic.push('Unreadable|garbage|none');
    await state('deferred', true, dynamic);
    await click('deferred', 'mount');
    dynamic.push('null');
    await waitFor(`${reports('deferred')} === ${JSON.stringify(dynamic.join('\n'))}`);
    assert.equal(await evaluate(entry('deferred')), null);
    await click('deferred', 'mount');
    await state('deferred', false, dynamic); // fresh mount does not duplicate null
    // Native rejection presents feedback at commit but never a typed callback.
    await edit('native', '08:30', true);
    await state('native', false, []);
    await commit('native');
    await state('native', true, []);
    assert.equal(await evaluate("document.getElementById('time-error-native-value').textContent"), '10:00');
    await edit('native', '10:30', true);
    await state('native', false, []);
    // :13 caller error replaces visible feedback, never the rejection announcement.
    await evaluate(`window.timeCallerAnnouncements = [];
      window.timeCallerObserver = new MutationObserver(records => {
        for (const record of records) {
          const node = record.target.nodeType === Node.ELEMENT_NODE ? record.target : record.target.parentElement;
          const live = node?.closest('[data-astryx-live-region], [data-astryx-modal-live-region]');
          if (live?.textContent.includes('Enter a valid time.')) window.timeCallerAnnouncements.push(live.textContent);
        }
      });
      window.timeCallerObserver.observe(document.body, {subtree:true, childList:true, characterData:true});`);
    try {
      for (const [id, severity, native] of ['error', 'warning', 'success'].flatMap(severity => [
        [`caller-${severity}`, severity, false], [`caller-native-${severity}`, severity, true],
      ])) {
        await evaluate('window.timeCallerAnnouncements = []');
        await edit(id, '08:30', native);
        await state(id, true, native ? [] : ['OutOfRange|08:30|08:30']);
        assert.equal(await evaluate(`document.getElementById('time-error-${id}-status').textContent`),
          severity === 'error' ? 'Caller feedback' : 'Enter a valid time.');
        await waitFor('window.timeCallerAnnouncements.length > 0');
        assert.ok(await evaluate("window.timeCallerAnnouncements.some(text => text.includes('Enter a valid time.'))"),
          `${severity}: rejection delivered to live region`);
        await edit(id, '10:30', native);
        await waitFor(`${entry(id)}.dataset.status === '${severity}' && document.getElementById('time-error-${id}-status').textContent === 'Caller feedback'`);
        assert.equal(await evaluate(reports(id)), native ? '' : 'OutOfRange|08:30|08:30\nnull');
        assert.equal(await evaluate(`document.getElementById('time-error-${id}-status').textContent`), 'Caller feedback');
        assert.equal(await evaluate(`${entry(id)}.dataset.status`), severity, 'caller status restored');
        await evaluate('new Promise(resolve => setTimeout(resolve, 250))');
      }
    } finally {
      await evaluate('window.timeCallerObserver.disconnect()');
    }
    // :14 the mounted handle, attributes and DOM callbacks all target the input.
    const base = "document.getElementById('time-base')";
    const baseEvents = "document.getElementById('time-base-events').textContent";
    assert.equal(await evaluate(`${base}.placeholder`), 'Select a time');
    assert.equal(await evaluate(`${base}.dataset.probe`), 'semantic-control');
    assert.equal(await evaluate(`${base}.labels[0].textContent.includes('Base contract')`), true);
    assert.equal(await evaluate(`${base}.getAttribute('aria-describedby')`), 'time-base-description time-base-extra');
    await evaluate("document.getElementById('time-base-focus').click()");
    await waitFor(`document.activeElement === ${base} && ${base}.placeholder === 'hh:mm'`);
    await evaluate(`${base}.click()`);
    await waitFor(`${baseEvents} === 'focus,click'`);
    await evaluate(`${base}.value = '10:00'; ${base}.dispatchEvent(new Event('input', {bubbles:true, cancelable:true}))`);
    await waitFor(`${baseEvents} === 'focus,click,change:10:00,input'`);
    await press('time-base', 'ArrowUp');
    await waitFor(`${baseEvents} === 'focus,click,change:10:00,input,change:10:01,key'`);
    assert.equal(await evaluate(`${base}.value`), '10:01', 'caller preventDefault cannot undo built-in arrow');
    await evaluate(`${base}.dispatchEvent(new Event('change', {bubbles:true, cancelable:true})); ${base}.blur()`);
    await waitFor(`${baseEvents}.endsWith('dom-change,blur')`);
    await evaluate(`${base}.focus()`);
    await settle();
    await evaluate(`${base}.value = ''; ${base}.dispatchEvent(new Event('input', {bubbles:true, cancelable:true}))`);
    await waitFor(`${base}.placeholder === 'hh:mm' && ${baseEvents}.endsWith('change:none,input')`);
    await evaluate(`${base}.blur()`);
    await waitFor(`${base}.placeholder === 'Select a time'`);
    await pointer(true);
    await waitFor(`${base}.type === 'time'`);
    await evaluate("document.getElementById('time-base-focus').click()");
    await waitFor(`document.activeElement === ${base}`);
    assert.equal(await evaluate(`${base}.dataset.probe`), 'semantic-control');
    await evaluate(`${base}.value = '10:00'; ${base}.dispatchEvent(new Event('change', {bubbles:true, cancelable:true}))`);
    await waitFor(`${baseEvents}.endsWith('change:10:00,dom-change')`);
    assert.equal(await evaluate(`${base}.value`), '10:00', 'native built-in change survives caller cancellation');
    await evaluate(`${base}.value = '10:01'; ${base}.dispatchEvent(new Event('input', {bubbles:true, cancelable:true}))`);
    await waitFor(`${baseEvents}.endsWith('change:10:01,input')`);
    await evaluate(`${base}.blur()`);
    // :15–:16 use a fresh recipe fixture for each initial pointer configuration.
    // Earlier probes mutate controlled values, focus and native surfaces. Keep
    // recipe commits independent of that state; live fine/coarse/fine switching
    // remains asserted above, rather than retried here after a failed switch.
    for (const coarse of [false, true]) {
      await pointer(coarse);
      await evaluate('window.timeRecipePreviousDocument = true');
      await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8326'});
      await waitFor("!window.timeRecipePreviousDocument && document.getElementById('time-input-showcase-value')?.textContent === ''");
      await send('Page.bringToFront');
      await waitFor('document.hasFocus()');
      for (const [id, values] of [
        ['showcase', ['11:30', '']], ['constrained', ['17:00', '22:00', '']],
      ]) {
        const input = `document.getElementById('time-input-${id}')`;
        const output = `document.getElementById('time-input-${id}-value').textContent`;
        await waitFor(`${input}.type === '${coarse ? 'time' : 'text'}'`);
        for (const text of values) {
          await evaluate(`${input}.focus()`);
          await waitFor(`document.activeElement === ${input}`);
          await settle();
          await evaluate(`${input}.value = '${text}'; ${input}.dispatchEvent(new Event('${coarse ? 'change' : 'input'}', {bubbles:true}))`);
          await settle();
          // The default locale can be 12h: a period-less 11:30 is an
          // incomplete edit until Enter, unlike the complete 17:00/22:00.
          if (!coarse) await press(`time-input-${id}`, 'Enter');
          await waitFor(`${output} === '${text}'`);
        }
        if (id === 'constrained') {
          for (const text of ['16:59', '22:01']) {
            await evaluate(`${input}.value = '${text}'; ${input}.dispatchEvent(new Event('${coarse ? 'change' : 'input'}', {bubbles:true}))`);
            await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
            assert.equal(await evaluate(output), '', 'outside reservation window withheld');
          }
          if (coarse) {
            assert.equal(await evaluate(`${input}.min`), '17:00');
            assert.equal(await evaluate(`${input}.max`), '22:00');
          }
        }
        await evaluate(`${input}.blur()`);
      }
    }
    assert.deepEqual(exceptions, []);
    console.log('TimeInput closure contracts passed (DOM behavior; no visual/device-picker claim)');
  } finally {
    await pointer(false);
  }
});
