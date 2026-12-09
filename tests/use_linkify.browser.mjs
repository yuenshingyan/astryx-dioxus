// UseLinkify regressions. --scanner-only does not connect to a browser.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/link/use_linkify/regex.js', import.meta.url));
const {compileLinkifyRegex, scanLinkifyRegex} = await import(`data:text/javascript;base64,${source.toString('base64')}`);
assert.throws(() => compileLinkifyRegex('(', 'g'), SyntaxError);
for (const flags of ['', 'i', 'u', 'y']) {
  assert.throws(() => scanLinkifyRegex('T1 T1', compileLinkifyRegex('T1', flags)), TypeError,
    `non-global ${flags || '(no flags)'} must reject instead of stalling`);
}
assert.deepEqual(scanLinkifyRegex('<b>T1</b> T22', compileLinkifyRegex(String.raw`T(\d+)`, 'g')), [
  {start: 3, end: 5, groups: ['1']},
  {start: 10, end: 13, groups: ['22']},
], 'scan the literal plain string, including markup-like delimiters, without pre-parsing');
assert.deepEqual(scanLinkifyRegex('T1 T2', compileLinkifyRegex('(?:)', 'g')), [],
  'an exclusively zero-width global pattern terminates without producing links');
assert.deepEqual(scanLinkifyRegex('', compileLinkifyRegex('(?:)', 'g')), [],
  'an empty-input zero-width match terminates');
const regex = compileLinkifyRegex(String.raw`(?=(🦀))|T(\d+)(x)?`, 'gu');
const expected = [
  {start: 7, end: 9, groups: [undefined, '1', undefined]},
  {start: 10, end: 14, groups: [undefined, '22', 'x']},
];
assert.deepEqual(scanLinkifyRegex('前🦀T1 T22x', regex), expected);
assert.deepEqual(scanLinkifyRegex('前🦀T1 T22x', regex), expected, 'a new scan starts at the beginning');
assert.deepEqual(scanLinkifyRegex('🦀é', compileLinkifyRegex('.', 'g')), [
  {start: 4, end: 6, groups: []},
], 'matches must not split a Unicode scalar');
assert.deepEqual(scanLinkifyRegex('T123', compileLinkifyRegex(String.raw`(?<=(T))\d+`, 'g')), [
  {start: 1, end: 4, groups: ['T']},
], 'captures can come from a lookbehind outside the consumed span');
console.log('useLinkify scanner: global search, captures, repeat scans, Unicode and empty matches');

if (!process.argv.includes('--scanner-only')) {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Page.bringToFront');
    await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
    const tickets = 'document.getElementById("ln-ticket-activity")';
    const ticketLinks = `${tickets}.querySelectorAll('a')`;
    await waitFor(`${tickets}?.querySelectorAll('a').length === 2`);
    assert.equal(await evaluate(`${tickets}.textContent`),
      'Update: Ticket 1234 and Ticket 5678. See https://example.com/spec or support@example.com.');
    const attributes = links => [...links].map(link => [
      link.querySelector('.astryx-text').textContent, link.getAttribute('href'), link.target, link.dataset.adapter,
    ]);
    assert.deepEqual(await evaluate(`(${attributes})(${ticketLinks})`), [
      ['Ticket 1234', '/tickets/1234', '', 'router'],
      ['Ticket 5678', '/tickets/5678', '', 'router'],
    ]);
    assert.deepEqual(await evaluate(`(${attributes})(document.querySelectorAll('#ln-comments a'))`), [
      ['https://example.com/spec', 'https://example.com/spec', '_blank', 'router'],
      ['support@example.com', 'mailto:support@example.com', '', 'router'],
      ['#123', 'https://example.com/issues/123', '', 'router'],
      ['#456', 'https://example.com/issues/456', '', 'router'],
    ]);
    assert.equal(await evaluate('document.querySelector("#ln-comments > :last-child").textContent'),
      'No links here, just a plain note.');

    const initialUrl = await evaluate('location.href');
    await evaluate(`${ticketLinks}[0].focus()`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
    await waitFor('document.getElementById("ln-route").textContent === "Router location: /tickets/1234"');
    assert.equal(await evaluate('location.href'), initialUrl);
    assert.deepEqual(exceptions, []);
    console.log('useLinkify DOM: inline comments, custom-only tickets, and provider routing');
  });
}
