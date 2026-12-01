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

  const reviews = landmark('Review pages');
  const review = number => `${reviews}.querySelector('[role="radio"][aria-label="Page ${number}"]')`;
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

  const people = landmark('People pages');
  assert.equal(await evaluate(`${people}.dataset.size`), 'sm');
  await evaluate(`${button(people, 'Next page')}.click()`);
  await waitFor(`${people}.textContent.includes('5–8 of 12')`);
  const table = `${people}.closest('section').querySelector('table')`;
  assert.match(await evaluate(`${table}.textContent`), /Sofia Nguyen/);
  assert.doesNotMatch(await evaluate(`${table}.textContent`), /Olivia Chen/);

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
