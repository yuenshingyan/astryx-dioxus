import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8225'});
  const nav = `document.querySelector('#pagination-examples nav[aria-label="Pagination"]')`;
  const compact = `document.querySelector('#pagination-examples nav[aria-label="Compact pagination"]')`;
  const current = `${nav}.querySelector('[aria-current=page]')`;
  const announcement = `document.querySelector('[data-astryx-live-region="polite"]')?.textContent ?? ''`;
  const initialPagesAnnounced = `/Page (7 of 12|1 of 3)\\b/.test(${announcement})`;
  await waitFor(`${nav}?.querySelector('[aria-current=page]')?.textContent.trim() === '7'`);
  assert.ok(!await evaluate(initialPagesAnnounced));
  await evaluate(`${current}.click(); ${compact}.querySelector('button').click()`);
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`);
  assert.ok(!await evaluate(initialPagesAnnounced));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === 'Pagination'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Go to page 7'));
  await evaluate(`${nav}.querySelector('[aria-label="Go to page 8"]').focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Enter', code:'Enter', windowsVirtualKeyCode:13, text:'\r'});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
  await waitFor(`${current}.textContent.trim() === '8'`);
  assert.ok(await evaluate(`document.activeElement === ${current}`));
  await waitFor(`(${announcement}).includes('Page 8 of 12')`);
  const [previous, next] = await evaluate(`Array.from(${compact}.querySelectorAll('button'), button => button.getAttribute('aria-disabled'))`);
  assert.equal(previous, 'true');
  assert.notEqual(next, 'true');
  assert.match(await evaluate(`${compact}.textContent`), /Page 1 of 3/);
  await evaluate(`${compact}.querySelector('button:last-child').click()`);
  await waitFor(`${compact}.textContent.includes('Page 2 of 3')`);
  await waitFor(`(${announcement}).includes('Page 2 of 3')`);
  const landmark = label => `document.querySelector('#pagination-examples nav[aria-label="${label}"]')`;
  const button = (nav, label) => `${nav}.querySelector('button[aria-label="${label}"]')`;
  const press = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode});
  };

  // Pagination:12: the four upstream variants retain independent initial state.
  const variantCases = [
    ['Dots pagination', '[role="radio"][aria-checked="true"]', 'Page 3'],
    ['Compact variant', '.astryx-pagination__readout', 'Page 5 of 10'],
    ['Count pagination', '.astryx-pagination__readout', '21–40 of 200'],
    ['Pages pagination', '[aria-current="page"]', '3'],
  ];
  for (const [label, selector, expected] of variantCases) {
    const indicator = `${landmark(label)}.querySelector('${selector}')`;
    const value = label === 'Dots pagination'
      ? `${indicator}.getAttribute('aria-label')`
      : `${indicator}.textContent.trim()`;
    assert.equal(await evaluate(value), expected);
  }
  await evaluate(`${button(landmark('Compact variant'), 'Next page')}.click()`);
  await waitFor(`${landmark('Compact variant')}.textContent.includes('Page 6 of 10')`);
  assert.match(await evaluate(`${landmark('Count pagination')}.textContent`), /21–40 of 200/);
  assert.equal(await evaluate(`${landmark('Pages pagination')}.querySelector('[aria-current="page"]').textContent.trim()`), '3');

  const reviews = landmark('Review pages');
  const review = number => `${reviews}.querySelector('[role="radio"][aria-label="Page ${number}"]')`;
  assert.ok(await evaluate(`Boolean(${reviews}.closest('section').querySelector('.astryx-card').compareDocumentPosition(${reviews}) & Node.DOCUMENT_POSITION_FOLLOWING)`));
  const reviewCases = [
    ['Jeannie Grant', 'June 01, 2025', '5 out of 5 stars', 'A thorough report was done'],
    ['Derval Russell', 'November 09, 2025', '5 out of 5 stars', 'I have been a client for 8 years'],
    ['Claire Dawson', 'October 15, 2025', '5 out of 5 stars', 'Constantly professional and concise'],
    ['Marcus Webb', 'September 22, 2025', '4 out of 5 stars', 'Great service overall'],
  ];
  for (const [index, [name, date, rating, quote]] of reviewCases.entries()) {
    await evaluate(`${review(index + 1)}.click()`);
    await waitFor(`${review(index + 1)}.getAttribute('aria-checked') === 'true'`);
    const card = `${reviews}.closest('section').querySelector('.astryx-card')`;
    const text = await evaluate(`${card}.textContent`);
    for (const expected of [name, date, quote]) assert.ok(text.includes(expected), expected);
    assert.equal(await evaluate(`${card}.querySelector('[role="img"]').getAttribute('aria-label')`), rating);
  }
  await evaluate(`${review(1)}.click()`);
  await waitFor(`${review(1)}.getAttribute('aria-checked') === 'true'`);
  await evaluate(`${review(1)}.focus()`);
  await press('ArrowRight', 39);
  await waitFor(`${review(2)}.getAttribute('aria-checked') === 'true'`);
  assert.ok(await evaluate(`document.activeElement === ${review(2)} && ${review(2)}.tabIndex === 0`));
  assert.match(await evaluate(`${reviews}.closest('section').textContent`), /Derval Russell/);
  await press('End', 35);
  await waitFor(`${review(4)}.getAttribute('aria-checked') === 'true'`);
  await press('ArrowRight', 39);
  await waitFor(`${review(1)}.getAttribute('aria-checked') === 'true'`);

  const transactions = landmark('Transaction pages');
  const transactionTable = `${transactions}.closest('section').querySelector('table')`;
  assert.ok(await evaluate(`Boolean(${transactionTable}.compareDocumentPosition(${transactions}) & Node.DOCUMENT_POSITION_FOLLOWING)`));
  const transactionText = await evaluate(`${transactionTable}.textContent`);
  for (const expected of ['Date', 'Description', 'Amount', 'Payment received', '$2,450.00', 'Subscription renewal', '$99.00', 'Refund issued', '-$180.00', 'Invoice paid', '$1,200.00']) {
    assert.ok(transactionText.includes(expected), expected);
  }
  // The native Selector retains a disabled placeholder even when a choice is selected.
  assert.deepEqual(await evaluate(`Array.from(${transactions}.querySelector('select').options, option => ({
    value: option.value, text: option.textContent, disabled: option.disabled, selected: option.selected,
  }))`), [
    {value: '', text: '10', disabled: true, selected: false},
    {value: '10', text: '10', disabled: false, selected: true},
    {value: '25', text: '25', disabled: false, selected: false},
    {value: '50', text: '50', disabled: false, selected: false},
    {value: '100', text: '100', disabled: false, selected: false},
  ]);
  await evaluate(`${button(transactions, 'Next page')}.click()`);
  await waitFor(`${transactions}.textContent.includes('11–20 of 350')`);
  await waitFor(`(${announcement}).includes('Page 2 of 35')`);
  await evaluate(`(() => {
    const select = ${transactions}.querySelector('select');
    select.value = '25';
    select.dispatchEvent(new Event('change', {bubbles: true}));
  })()`);
  await waitFor(`${transactions}.textContent.includes('1–25 of 350')`);
  await waitFor(`(${announcement}).includes('Page 1 of 14')`);
  assert.equal(await evaluate(`${transactions}.querySelector('select').value`), '25');
  assert.equal(await evaluate(`${button(transactions, 'Previous page')}.getAttribute('aria-disabled')`), 'true');

  // Pagination:13: exact pinned rows prove slicing, not just a changed count label.
  const people = landmark('People pages');
  const table = `${people}.closest('section').querySelector('table')`;
  assert.equal(await evaluate(`${people}.closest('section').querySelector('h3').textContent`), 'Pagination — With Table');
  assert.ok(await evaluate(`Boolean(${table}.compareDocumentPosition(${people}) & Node.DOCUMENT_POSITION_FOLLOWING)`));
  assert.deepEqual(await evaluate(`Array.from(${table}.querySelectorAll('thead th'), cell => cell.textContent.trim())`), ['Name', 'Role', 'Status']);
  const peoplePages = [
    [
      ['Olivia Chen', 'Engineer', 'Active'],
      ['Marcus Rivera', 'Designer', 'Active'],
      ['Aisha Patel', 'Marketing', 'Invited'],
      ['James Okafor', 'Engineer', 'Active'],
    ],
    [
      ['Sofia Nguyen', 'Sales', 'Active'],
      ['Liam Johansson', 'Engineer', 'Inactive'],
      ['Elena Kowalski', 'Designer', 'Active'],
      ['David Kim', 'Marketing', 'Active'],
    ],
    [
      ['Priya Sharma', 'Sales', 'Invited'],
      ['Noah Tanaka', 'Engineer', 'Active'],
      ['Fatima Al-Rashid', 'Designer', 'Active'],
      ['Carlos Mendez', 'Marketing', 'Inactive'],
    ],
  ];
  const assertPeoplePage = async page => {
    const count = `${(page - 1) * 4 + 1}–${page * 4} of 12`;
    await waitFor(`${people}.querySelector('.astryx-pagination__readout').textContent === ${JSON.stringify(count)}`);
    assert.equal(await evaluate(`${people}.dataset.size`), 'sm');
    assert.deepEqual(await evaluate(`Array.from(${people}.querySelectorAll('button'), control => control.dataset.size)`), ['sm', 'sm']);
    assert.equal(await evaluate(`${people}.querySelectorAll('select, input, [role="radio"], [aria-current="page"]').length`), 0);
    assert.deepEqual(await evaluate(`Array.from(${table}.querySelectorAll('tbody tr'), row => Array.from(row.querySelectorAll('td'), cell => cell.textContent.trim()))`), peoplePages[page - 1]);
    assert.equal(await evaluate(`${button(people, 'Previous page')}.getAttribute('aria-disabled')`), page === 1 ? 'true' : null);
    assert.equal(await evaluate(`${button(people, 'Next page')}.getAttribute('aria-disabled')`), page === 3 ? 'true' : null);
  };
  await assertPeoplePage(1);
  await evaluate(`${button(people, 'Previous page')}.click()`);
  await assertPeoplePage(1);
  for (const page of [2, 3]) {
    await evaluate(`${button(people, 'Next page')}.click()`);
    await assertPeoplePage(page);
  }
  await evaluate(`${button(people, 'Next page')}.click()`);
  await assertPeoplePage(3);
  for (const page of [2, 1]) {
    await evaluate(`${button(people, 'Previous page')}.click()`);
    await assertPeoplePage(page);
  }

  const inputNav = landmark('Input pagination');
  const box = `${inputNav}.querySelector('input')`;
  await evaluate(`(() => {
    const input = ${box};
    input.focus();
    input.value = '99';
    input.dispatchEvent(new Event('input', {bubbles: true}));
  })()`);
  assert.match(await evaluate(`${inputNav}.textContent`), /\/ 10/);
  await press('Enter', 13, '\r');
  await waitFor(`${box}.value === '10'`);
  await waitFor(`(${announcement}).includes('Page 10 of 10')`);
  assert.equal(await evaluate(`${button(inputNav, 'Last page')}.getAttribute('aria-disabled')`), 'true');

  const cursor = landmark('Cursor pagination');
  const cursorNext = button(cursor, 'Next page');
  await evaluate(`${cursorNext}.click()`);
  await waitFor(`/(?:^| )Page 2(?! of)(?: |$)/.test(${announcement})`);
  await evaluate(`${cursorNext}.click()`);
  await waitFor(`${cursorNext}.getAttribute('aria-disabled') === 'true'`);
  await waitFor(`/(?:^| )Page 3(?! of)(?: |$)/.test(${announcement})`);
  assert.deepEqual(exceptions, []);
  console.log('Pagination: landmarks, keyboard and dot navigation, bounds, page-size reset, table slicing, page input and announcements passed');
});
