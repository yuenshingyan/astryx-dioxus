import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

// Exercise the actual browser adapter without needing a WASM module URL.
const localeSource = await readFile(new URL('../src/date_input/locale.js', import.meta.url), 'utf8');
const {canonicalDateEntry} = await import(`data:text/javascript;base64,${Buffer.from(localeSource).toString('base64')}`);
for (const locale of ['en-US', 'en-GB', 'fr-FR']) {
  for (const text of ['2028/02/29', '2028-02-29', '2028.02.29', '2028 02 29']) {
    assert.equal(canonicalDateEntry(text, locale), '2028-02-29', `Year-first custom output: ${locale}, ${text}`);
  }
  assert.equal(canonicalDateEntry('2028/02/2', locale), '2028-02-2', 'Keep a partial final day unpadded');
}
assert.equal(canonicalDateEntry('02/29/2028', 'en-US'), '2028-02-29', 'Keep month-first locale entry');
assert.equal(canonicalDateEntry('29/02/2028', 'en-GB'), '2028-02-29', 'Keep day-first locale entry');

// Behavioral checks only. These do not establish pinned visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8325'});
  const root = "document.getElementById('date-input-examples')";
  await waitFor(`${root}?.querySelector('#date-input-readable-custom')`);
  const field = label => `${root}.querySelector('input[id="' + Array.from(${root}.querySelectorAll('label')).find(label => label.textContent.trim() === ${JSON.stringify(label)}).htmlFor + '"]')`;
  const edit = (target, text) => evaluate(`${target}.value = ${JSON.stringify(text)}; ${target}.dispatchEvent(new Event('input', {bubbles:true}))`);
  const enter = target => evaluate(`${target}.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', bubbles:true, cancelable:true}))`);
  const expected = [
    ['Short month (date)', 'Feb 29, 2028'],
    ['Long month (date_long, default)', 'February 29, 2028'],
    ['With weekday (date_weekday)', 'Tue, Feb 29, 2028'],
    ['ISO 8601 (system_date)', '2028-02-29'],
    ['Readable custom date', '2028/02/29'],
  ];
  const short = field(expected[0][0]);
  await evaluate(`${short}.focus()`);
  await edit(short, '2028-02-');
  assert.equal(await evaluate(`${short}.value`), '2028-02-', 'A partial draft is not formatted');
  assert.equal(await evaluate(`${field(expected[1][0])}.value`), 'March 21, 2026', 'A partial draft does not change the committed value');
  await edit(short, '2028-02-29');
  await waitFor(`${field(expected[1][0])}.value === 'February 29, 2028'`);
  assert.equal(await evaluate(`${short}.value`), '2028-02-29', 'A controlled acknowledgement retains the draft until commitment');
  await enter(short);
  await waitFor(`${short}.value === 'Feb 29, 2028'`);
  for (const [label, text] of expected) {
    const target = field(label);
    assert.equal(await evaluate(`${target}.value`), text, label);
    // Re-enter the formatter's exact output: every readable output recommits.
    await edit(target, text);
    await enter(target);
    await waitFor(`${target}.value === ${JSON.stringify(text)} && !${target}.hasAttribute('aria-invalid')`);
  }
  const unreadable = field('Custom function');
  assert.equal(await evaluate(`${unreadable}.value`), 'Ship by 2028-02-29');
  await edit(unreadable, 'Ship by 2028-02-29');
  await enter(unreadable);
  await waitFor(`${unreadable}.getAttribute('aria-invalid') === 'true'`);
  assert.equal(await evaluate(`${field('ISO 8601 (system_date)')}.value`), '2028-02-29', 'Unreadable custom output cannot silently change the committed value');
  await edit(unreadable, '2028-02-29');
  await enter(unreadable);
  await waitFor(`!${unreadable}.hasAttribute('aria-invalid')`);
  await evaluate(`window.dateClosureAnnouncements = [];
    new MutationObserver(records => {
      for (const record of records) {
        const element = record.target.nodeType === Node.ELEMENT_NODE ? record.target : record.target.parentElement;
        const region = element?.closest('[data-astryx-live-region="assertive"]');
        if (region?.textContent) window.dateClosureAnnouncements.push(region.textContent);
      }
    }).observe(document.body, {subtree:true, childList:true, characterData:true});`);
  // Seven independent fixtures distinguish field defaults, explicit values,
  // nearest FormLayout inheritance, and overrides in both directions.
  for (const [id, isImmediate] of [
    ['date-policy-default', true],
    ['date-policy-complete', true],
    ['date-policy-deferred', false],
    ['date-policy-inherited', false],
    ['date-policy-override', true],
    ['date-policy-nearest', true],
    ['date-policy-override-deferred', false],
  ]) {
    const target = `document.getElementById(${JSON.stringify(id)})`;
    const report = `document.getElementById(${JSON.stringify(id + '-report')}).textContent`;
    const committed = `document.getElementById(${JSON.stringify(id + '-value')}).textContent`;
    const status = `document.getElementById(${JSON.stringify(id + '-status')})`;
    await waitFor(target);
    await evaluate('window.dateClosureAnnouncements = []');
    await edit(target, '2028-02-30');
    // Drain rendering even for negative assertions: a wrongly immediate report
    // must have time to become visible before we assert it is absent.
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), isImmediate ? 'true' : null, id);
    assert.equal(await evaluate(report), isImmediate ? 'Nonexistent:2028-02-30' : 'none', id);
    assert.equal(await evaluate(`Boolean(${status})`), isImmediate, `${id}: error message timing`);
    assert.equal(await evaluate(committed), '', `${id}: rejected date never commits`);
    assert.equal(await evaluate(`${target}.closest('.astryx-date-input__entry').getAttribute('data-status')`), isImmediate ? 'error' : null, `${id}: invalid styling timing`);
    if (!isImmediate) assert.deepEqual(await evaluate('window.dateClosureAnnouncements'), [], `${id}: no premature live-region update`);
    await enter(target);
    await waitFor(`${target}.getAttribute('aria-invalid') === 'true' && ${report} === 'Nonexistent:2028-02-30' && ${status}`);
    await waitFor(`window.dateClosureAnnouncements.some(message => message.includes(${status}.textContent.trim()))`);
    if (!isImmediate) {
      const keptMessage = await evaluate(`${status}.textContent`);
      const keptStyle = await evaluate(`getComputedStyle(${target}.closest('.astryx-date-input__entry')).borderColor`);
      await edit(target, 'still wrong');
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      assert.equal(await evaluate(report), 'Nonexistent:2028-02-30', `${id}: keep shown rejection until next commit`);
      assert.equal(await evaluate(`${status}.textContent`), keptMessage, `${id}: retained message`);
      assert.equal(await evaluate(`getComputedStyle(${target}.closest('.astryx-date-input__entry')).borderColor`), keptStyle, `${id}: retained error style`);
      assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), 'true', `${id}: retained ARIA error`);
      await enter(target);
      await waitFor(`${report} === 'Unreadable:still wrong'`);
    }
    await edit(target, '2028-02-29');
    await waitFor(`!${target}.hasAttribute('aria-invalid') && ${report} === 'none' && !${status} && ${committed} === '2028-02-29'`);
    // Unfinished text waits under BOTH policies; blur commits the rejection.
    await edit(target, '2028-02-');
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.equal(await evaluate(report), 'none', `${id}: partial draft waits`);
    await evaluate(`${target}.dispatchEvent(new FocusEvent('blur', {bubbles:false})); ${target}.dispatchEvent(new FocusEvent('focusout', {bubbles:true}))`);
    await waitFor(`${target}.getAttribute('aria-invalid') === 'true' && ${report}.startsWith('Incomplete:')`);
    await edit(target, '');
    await waitFor(`!${target}.hasAttribute('aria-invalid') && ${report} === 'none' && !${status}`);
    assert.equal(await evaluate(committed), '2028-02-29', `${id}: empty draft clears error before value commitment`);
  }
  // :09 — hold the caller's controlled value back until its real future ends.
  const action = "document.getElementById('date-closure-action')";
  const actionEntry = `${action}.closest('.astryx-date-input__entry')`;
  const events = "document.getElementById('date-closure-events').textContent";
  const controlled = "document.getElementById('date-closure-controlled').textContent";
  const settle = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  await evaluate(`${action}.focus()`);
  await edit(action, '2028-02-13');
  await waitFor(`${action}.getAttribute('aria-busy') === 'true'`);
  assert.equal(await evaluate(events), 'change:2028-02-13,action:2028-02-13', 'onChange precedes changeAction with identical Gregorian ISO');
  assert.equal(await evaluate(controlled), '2028-02-12', 'Caller has not acknowledged the optimistic date');
  assert.equal(await evaluate(`${action}.value`), 'February 13, 2028', 'Pending transition paints its optimistic date');
  assert.ok(await evaluate(`${action}.readOnly && !${action}.disabled && document.activeElement === ${action}`), 'Pending preserves semantic input focus');
  assert.ok(await evaluate(`!!${actionEntry}.querySelector('.astryx-spinner[aria-hidden=true]') && !${actionEntry}.querySelector('.astryx-input-clear-button') && !${actionEntry}.querySelector('.astryx-date-input__picker')`), 'Busy replaces picking/clearing with spinner');
  await edit(action, '2028-02-14');
  await enter(action);
  await evaluate(`${action}.click(); ${action}.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowDown', bubbles:true, cancelable:true}))`);
  await settle();
  assert.equal(await evaluate(events), 'change:2028-02-13,action:2028-02-13', 'Busy guards reject edits and commitment');
  assert.equal(await evaluate(`${action}.getAttribute('aria-expanded')`), 'false', 'Busy input cannot open picker');
  await evaluate("document.getElementById('date-closure-release').click()");
  await waitFor(`!${action}.hasAttribute('aria-busy') && ${controlled} === '2028-02-13'`);
  await evaluate(`${actionEntry}.querySelector('.astryx-input-clear-button').click()`);
  await waitFor(`${action}.getAttribute('aria-busy') === 'true' && ${action}.value === '' && document.activeElement === ${action}`);
  assert.equal(await evaluate(events), 'change:2028-02-13,action:2028-02-13,change:none,action:none', 'Clear emits None to both callbacks and restores focus');
  await evaluate("document.getElementById('date-closure-release').click()");
  await waitFor(`!${action}.hasAttribute('aria-busy') && ${controlled} === ''`);

  // :10 — exercise actual CSS tooltip visibility, not just its DOM presence.
  const locked = "document.getElementById('date-closure-disabled')";
  const lockedEntry = `${locked}.closest('.astryx-date-input__entry')`;
  const tip = `${lockedEntry}.querySelector('[role=tooltip]')`;
  await evaluate("document.getElementById('date-closure-lock').click()");
  await waitFor(`${locked}.getAttribute('aria-disabled') === 'true'`);
  await evaluate(`${locked}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${locked} && !${locked}.disabled && ${locked}.readOnly`));
  assert.ok(await evaluate(`${locked}.getAttribute('aria-describedby').split(' ').includes(${tip}.id)`));
  await waitFor(`getComputedStyle(${tip}).visibility === 'visible'`);
  assert.equal(await evaluate(`${tip}.textContent`), 'Date changes are locked for this example.');
  await edit(locked, '2028-02-15');
  await enter(locked);
  await evaluate(`${locked}.click(); ${locked}.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowDown', bubbles:true, cancelable:true}))`);
  await settle();
  assert.equal(await evaluate(`${locked}.getAttribute('aria-expanded')`), 'false', 'Disabled typing/opening stays blocked');
  await evaluate(`${locked}.blur(); ${locked}.value = 'February 12, 2028'`);
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:0, y:0});
  await waitFor(`getComputedStyle(${tip}).visibility === 'hidden'`);
  const point = await evaluate(`(() => { ${locked}.scrollIntoView({block:'center'}); const r = ${locked}.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...point});
  await waitFor(`getComputedStyle(${tip}).visibility === 'visible'`);

  // :11 — all five callback categories, payloads, deduplication and teardown.
  const constrained = "document.getElementById('date-closure-errors')";
  const rejection = "document.getElementById('date-closure-rejection').textContent";
  const reports = "document.getElementById('date-closure-reports').textContent";
  for (const [text, expectedReport, immediate] of [
    ['nonsense', 'Unreadable|nonsense|', false],
    ['2028-02-', 'Incomplete|2028-02-|', false],
    ['2028-02-30', 'Nonexistent|2028-02-30|', true],
    ['2028-02-09', 'OutOfRange|2028-02-09|2028-02-09', true],
    ['2028-02-26', 'OutOfRange|2028-02-26|2028-02-26', true],
    ['2028-02-20', 'Unavailable|2028-02-20|2028-02-20', true],
  ]) {
    await edit(constrained, '');
    await waitFor(`${rejection} === 'none'`);
    await edit(constrained, text);
    await settle();
    assert.equal(await evaluate(rejection), immediate ? expectedReport : 'none', `Complete timing: ${text}`);
    await enter(constrained);
    await waitFor(`${rejection} === ${JSON.stringify(expectedReport)}`);
    const count = await evaluate(reports);
    await enter(constrained);
    await edit(constrained, text);
    await enter(constrained);
    await settle();
    assert.equal(await evaluate(reports), count, 'Same rejection never repeats callback');
  }
  for (const text of ['2028-02-10', '2028-02-25']) {
    await edit(constrained, text);
    await waitFor(`${rejection} === 'none' && !${constrained}.hasAttribute('aria-invalid')`);
  }
  await edit(constrained, '2028-02-20');
  await waitFor(`${rejection}.startsWith('Unavailable|')`);
  await evaluate("document.getElementById('date-closure-surface').click()");
  await waitFor(`${constrained}.readOnly && ${rejection} === 'none'`);

  // :12 — native rejection defers under both policies and both commit paths.
  for (const id of ['date-native-complete', 'date-native-deferred']) {
    const target = `document.getElementById(${JSON.stringify(id)})`;
    for (const commitByBlur of [false, true]) {
      await evaluate(`${target}.focus()`);
      assert.ok(await evaluate(`document.activeElement === ${target}`), `${id}: focus before native commitment`);
      await edit(target, '2028-02-12');
      await waitFor(`!${target}.hasAttribute('aria-invalid')`);
      await edit(target, '2028-02-09');
      await settle();
      assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), null, 'Native range error waits under both policies');
      // A focusout-only synthetic event does not exercise Dioxus's onblur
      // listener. Real blur emits the browser's blur/focusout pair.
      if (commitByBlur) {
        await evaluate(`${target}.blur()`);
        assert.ok(await evaluate(`document.activeElement !== ${target}`), `${id}: native blur moved focus`);
      } else await enter(target);
      await waitFor(`${target}.getAttribute('aria-invalid') === 'true' && ${target}.value === '2028-02-12'`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('DateInput closure: committed-only formatting, named/ISO/custom recommit and unreadable custom rejection');
});
