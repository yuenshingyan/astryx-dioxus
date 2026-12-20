import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Public ListItem adapter checks, not swipe/coarse-hit-band or pinned paint evidence.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8203'});
  await waitFor(`!!document.getElementById('list-item-action-probes')`);
  const readCount = name => evaluate(`Number(document.getElementById('list-item-${name}-count').textContent)`);
  const expectCount = (name, count) => waitFor(`document.getElementById('list-item-${name}-count').textContent === '${count}'`);
  const key = async (key, code, windowsVirtualKeyCode) => {
    // Include the character payload for native button/anchor Enter activation.
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode,
      text: key === 'Enter' ? '\r' : key === ' ' ? ' ' : undefined});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const click = async (selector, {padding = false, modifiers = 0} = {}) => {
    const point = await evaluate(`(() => {
      const node = document.querySelector(${JSON.stringify(selector)});
      node.scrollIntoView({block: 'center'});
      const rect = node.getBoundingClientRect();
      return {x: rect.left + ${padding ? '2' : 'rect.width / 2'}, y: rect.top + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point, modifiers});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...point, modifiers});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point, modifiers});
    return point;
  };

  // The ordinary selected li is current, never an aria-selected option.
  assert.deepEqual(await evaluate(`['showcase', 'media', 'metadata'].map(name =>
    [...document.querySelectorAll('#list-item-' + name + ' > li')].map(row =>
      [row.querySelector('.astryx-item__content').tagName, row.hasAttribute('tabindex')]))`), [
    [['BUTTON', false], ['BUTTON', false], ['BUTTON', false], ['BUTTON', false]],
    [['BUTTON', false], ['BUTTON', false], ['BUTTON', false]],
    [['BUTTON', false], ['BUTTON', false], ['SPAN', false]],
  ]);
  assert.equal(await evaluate(`document.querySelectorAll('#list-item-metadata li[aria-selected]').length`), 0);
  assert.equal(await evaluate(`document.querySelector('#list-item-metadata li').getAttribute('aria-current')`), 'true');

  await evaluate(`document.getElementById('list-item-before-disabled').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate(`document.activeElement === document.querySelector('#list-item-disabled-action > button')`), true);
  await key('Enter', 'Enter', 13);
  await key(' ', 'Space', 32);
  assert.equal(await evaluate(`document.activeElement.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true}))`), false);
  await click('#list-item-disabled-action > button');
  assert.equal(await readCount('action'), 0, 'disabled action cancels native keys, pointer, and synthetic activation');
  await evaluate(`document.querySelector('#list-item-disabled-action > button').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'list-item-disabled-slot');
  await key('Enter', 'Enter', 13);
  await expectCount('slot', 1);
  assert.equal(await readCount('action'), 0, 'caller-owned controls remain independent even in a disabled row');
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate(`document.activeElement === document.querySelector('#list-item-disabled-link a')`), true);
  assert.deepEqual(await evaluate(`(() => {
    const a = document.activeElement;
    return [a.getAttribute('role'), a.getAttribute('tabindex'), a.getAttribute('aria-disabled'),
      a.hasAttribute('href'), a.hasAttribute('target'), a.hasAttribute('rel')];
  })()`), ['link', '0', 'true', false, false, false]);
  const initialHash = await evaluate('location.hash');
  await key('Enter', 'Enter', 13);
  await key(' ', 'Space', 32);
  await click('#list-item-disabled-link a');
  assert.equal(await evaluate(`document.querySelector('#list-item-disabled-link a').dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true}))`), false);
  assert.equal(await evaluate('location.hash'), initialHash);
  await evaluate(`document.querySelector('#list-item-disabled-link a').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'list-item-after-disabled');

  await click('#list-item-toggle-disabled');
  await waitFor(`!document.querySelector('#list-item-disabled-action button').hasAttribute('aria-disabled')`);
  assert.deepEqual(await evaluate(`(() => {
    const a = document.querySelector('#list-item-disabled-link a');
    return [a.getAttribute('href'), a.getAttribute('target'), a.getAttribute('rel'), a.hasAttribute('aria-disabled')];
  })()`), ['#list-item-link-destination', '_self', 'author', false]);
  await evaluate(`document.querySelector('#list-item-disabled-action > button').focus()`);
  await key('Enter', 'Enter', 13);
  await expectCount('action', 1);
  await key(' ', 'Space', 32);
  await expectCount('action', 2);
  await click('#list-item-disabled-action', {padding: true});
  await expectCount('action', 3);

  // Native action callback scope: neither leading nor trailing controls call it.
  await click('#list-item-action-slot');
  await expectCount('slot', 2);
  await click('#list-item-action-end');
  await expectCount('slot', 3);
  assert.equal(await readCount('action'), 3);
  assert.equal(await evaluate(`document.getElementById('list-item-action-slot').checked`), true);
  const bubbleBefore = await readCount('bubble');
  const point = await click('#list-item-enabled-action', {padding: true, modifiers: 8});
  await expectCount('action', 4);
  await expectCount('bubble', bubbleBefore + 1);
  const payload = await evaluate(`document.getElementById('list-item-payload').textContent`);
  assert.match(payload, /button:Some\(Primary\)/);
  assert.match(payload, /SHIFT/);
  const coordinates = payload.match(/point:([^,]+),([^;]+)/).slice(1).map(Number);
  assert.ok(Math.abs(coordinates[0] - point.x) <= 1 && Math.abs(coordinates[1] - point.y) <= 1,
    'native mouse coordinates reach the callback unchanged');

  await click('#list-item-toggle-selected');
  await waitFor(`document.getElementById('list-item-enabled-action').getAttribute('aria-current') === 'true'`);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('list-item-enabled-action');
    return [row.dataset.selected, row.hasAttribute('aria-selected'), row.hasAttribute('aria-disabled')];
  })()`), ['selected', false, false]);
  await click('#list-item-toggle-selected');
  await waitFor(`!document.getElementById('list-item-enabled-action').hasAttribute('aria-current')`);
  assert.equal(await evaluate(`document.getElementById('list-item-enabled-action').hasAttribute('data-selected')`), false);

  await click('#list-item-toggle-cancel');
  const bubblesAtCancel = await readCount('bubble');
  assert.equal(await evaluate(`document.querySelector('#list-item-enabled-action > button').dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true}))`), false,
    'callback prevent_default cancels the original native click');
  await expectCount('action', 5);
  assert.equal(await readCount('bubble'), bubblesAtCancel, 'callback stop_propagation prevents virtual parent delivery');
  await evaluate(`document.querySelector('#list-item-enabled-action > button').focus()`);
  await key('Enter', 'Enter', 13);
  await expectCount('action', 6);
  await key(' ', 'Space', 32);
  await expectCount('action', 7);
  await click('#list-item-enabled-action', {padding: true});
  await expectCount('action', 8);
  assert.equal(await readCount('bubble'), bubblesAtCancel, 'cancellation also applies to trusted native keyboard and pointer clicks');

  assert.deepEqual(await evaluate(`(() => {
    const a = document.querySelector('#list-item-blank-link a');
    return [a.getAttribute('target'), a.getAttribute('rel').split(/\\s+/)];
  })()`), ['_blank', ['nofollow', 'NOOPENER', 'noreferrer', 'nofollow', 'noopener']]);
  assert.equal(await evaluate(`document.querySelector('#list-item-invalid-target a').hasAttribute('target')`), false);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('list-item-link-precedence');
    return [row.querySelectorAll('a[href]').length, row.querySelectorAll('button').length, row.hasAttribute('tabindex')];
  })()`), [1, 0, false]);
  await click('#list-item-link-precedence', {padding: true});
  await waitFor(`location.hash === '#list-item-link-destination'`);
  assert.equal(await readCount('ignored'), 0, 'href takes precedence over onclick');
  await evaluate(`history.replaceState(null, '', location.pathname + location.search); document.querySelector('#list-item-link-precedence a').focus()`);
  await key('Enter', 'Enter', 13);
  await waitFor(`location.hash === '#list-item-link-destination'`);
  assert.equal(await readCount('ignored'), 0);
  assert.deepEqual(await evaluate(`(() => {
    const a = document.querySelector('#list-item-unsafe-link a');
    return [a.getAttribute('role'), a.getAttribute('tabindex'), a.getAttribute('aria-disabled'),
      a.hasAttribute('href'), a.hasAttribute('target'), a.hasAttribute('rel')];
  })()`), ['link', '0', 'true', false, false, false]);
  await click('#list-item-unsafe-link a');
  await evaluate(`document.querySelector('#list-item-unsafe-link a').focus()`);
  await key('Enter', 'Enter', 13);
  assert.equal(await evaluate('location.hash'), '#list-item-link-destination');
  assert.equal(await readCount('ignored'), 0);

  // Delegation has one primary control and one independent slot, no duplicate action.
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('list-item-delegate');
    return [row.querySelectorAll('input').length, row.querySelectorAll('button').length,
      row.querySelectorAll('a').length, row.querySelector('.astryx-item__content').tagName,
      row.hasAttribute('tabindex'), row.getAttribute('data-pressable-container')];
  })()`), [1, 1, 0, 'SPAN', false, 'true']);
  await evaluate(`document.getElementById('list-item-before-delegate').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'list-item-delegate-control');
  await key(' ', 'Space', 32);
  await expectCount('delegate', 1);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'list-item-delegate-independent');
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'list-item-after-delegate');
  const hashBeforeDelegate = await evaluate('location.hash');
  await click('#list-item-delegate', {padding: true});
  await expectCount('delegate', 2);
  await click('#list-item-delegate-control');
  await expectCount('delegate', 3);
  await click('#list-item-delegate-independent');
  await expectCount('independent', 1);
  assert.equal(await readCount('delegate'), 3, 'direct control activates once; independent control is never delegated');
  assert.equal(await readCount('ignored'), 0, 'conflicting onclick remains ignored');
  assert.equal(await evaluate('location.hash'), hashBeforeDelegate, 'conflicting href remains ignored');
  assert.equal(await readCount('mount'), 1, 'caller mount listener is composed with the delegation mount');
  assert.ok(await readCount('pointer') >= 3, 'caller pointer listener is retained');
  assert.ok(await readCount('root') > 0, 'caller raw root click listener is retained');
  await click('#list-item-toggle-delegate');
  await waitFor(`document.getElementById('list-item-delegate').getAttribute('aria-disabled') === 'true'`);
  const rootBeforeDisabledSurface = await readCount('root');
  await click('#list-item-delegate', {padding: true});
  assert.equal(await readCount('delegate'), 3, 'disabled delegated surface is inert');
  await expectCount('root', rootBeforeDisabledSurface + 1);
  await click('#list-item-delegate-independent');
  await expectCount('independent', 2);
  await click('#list-item-delegate-control');
  await expectCount('delegate', 4);
  assert.equal(await readCount('ignored'), 0, 'nested controls retain caller-owned disabled policy');
  await click('#list-item-toggle-delegate');
  await waitFor(`!document.getElementById('list-item-delegate').hasAttribute('aria-disabled')`);
  await click('#list-item-delegate', {padding: true});
  await expectCount('delegate', 5);

  await click('#list-item-toggle-disabled');
  await waitFor(`document.getElementById('list-item-disabled-action').getAttribute('aria-disabled') === 'true'`);
  await click('#list-item-disabled-action', {padding: true});
  assert.equal(await readCount('action'), 8, 'disabled transition reinstalls activation guards');
  assert.equal(await evaluate(`document.querySelector('#list-item-disabled-link a').hasAttribute('href')`), false);
  assert.deepEqual(exceptions, []);
  console.log('ListItem actions: native callbacks/cancellation, state transitions, safe links, disabled reachability and independent delegated controls passed');
});
