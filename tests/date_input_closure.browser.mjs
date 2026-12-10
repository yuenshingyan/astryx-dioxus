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
    await edit(target, '2028-02-30');
    // Drain rendering even for negative assertions: a wrongly immediate report
    // must have time to become visible before we assert it is absent.
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.equal(await evaluate(`${target}.getAttribute('aria-invalid')`), isImmediate ? 'true' : null, id);
    assert.equal(await evaluate(report), isImmediate ? 'Nonexistent:2028-02-30' : 'none', id);
    assert.equal(await evaluate(`Boolean(${status})`), isImmediate, `${id}: error message timing`);
    assert.equal(await evaluate(committed), '', `${id}: rejected date never commits`);
    await enter(target);
    await waitFor(`${target}.getAttribute('aria-invalid') === 'true' && ${report} === 'Nonexistent:2028-02-30' && ${status}`);
    if (!isImmediate) {
      await edit(target, 'still wrong');
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      assert.equal(await evaluate(report), 'Nonexistent:2028-02-30', `${id}: keep shown rejection until next commit`);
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
  assert.deepEqual(exceptions, []);
  console.log('DateInput closure: committed-only formatting, named/ISO/custom recommit and unreadable custom rejection');
});
