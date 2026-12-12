import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8187'});
  await waitFor(`!!document.getElementById('chat-scroll-probe')`);
  const pill = `document.querySelector('#chat-scroll-probe .astryx-chat-layout-scroll-button')`;
  const button = `${pill}.querySelector('button')`;
  const states = `document.querySelectorAll('#chat-scroll-states .astryx-chat-layout-scroll-button')`;
  // DOM presence alone does not mean the showcase styles and visibility transition have settled.
  await waitFor(`(() => {
    const [hidden] = ${states};
    return !!hidden && getComputedStyle(hidden).visibility === 'hidden';
  })()`);
  assert.deepEqual(await evaluate(`Array.from(
    ${states},
    pill => [pill.inert, getComputedStyle(pill).visibility, pill.querySelector('button').textContent.trim()]
  )`), [[true, 'hidden', ''], [false, 'visible', ''], [false, 'visible', 'New messages']]);
  assert.deepEqual(await evaluate(`Array.from(
    ${states},
    pill => pill.parentElement.parentElement.querySelector('.astryx-text').textContent.trim()
  )`), ['Hidden (user is at bottom)', 'Visible (user scrolled up)', 'Expanded with label (new messages arrived)']);
  assert.equal(await evaluate(`document.getElementById('chat-scroll-labels').textContent.includes('Labels expand the button to give context')`), true);
  assert.deepEqual(await evaluate(`Array.from(
    document.querySelectorAll('#chat-scroll-labels button'),
    button => [button.textContent.trim(), button.getAttribute('aria-label')]
  )`), [['', 'Scroll to bottom'], ['New messages', null], ['3 unread replies', null]]);
  assert.deepEqual(await evaluate(`(() => {
    const collapsed = ${pill};
    const expanded = document.querySelector('#chat-scroll-states [data-expanded]');
    const a = collapsed.getBoundingClientRect();
    const b = expanded.getBoundingClientRect();
    return [a.width, a.height, b.width > a.width, b.height === a.height];
  })()`), [32, 32, true, true]);
  // This checks the fade/expansion mechanism, not pinned rendered appearance.
  assert.deepEqual(await evaluate(`(() => {
    const style = getComputedStyle(${pill});
    const properties = style.transitionProperty.split(',').map(value => value.trim());
    return [style.opacity, properties.includes('opacity'), properties.includes('max-width')];
  })()`), ['1', true, true]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Scroll to bottom', 'New messages', '3 unread replies']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === name), name);
  }
  await evaluate(`${button}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${pill}.inert && !${pill}.hasAttribute('data-visible')`);
  await evaluate(`${button}.focus()`);
  await waitFor(`document.activeElement !== ${button}`);
  await waitFor(`getComputedStyle(${pill}).visibility === 'hidden' && getComputedStyle(${pill}).opacity === '0'`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor(`getComputedStyle(${pill}).transitionDuration.split(',').every(value => value.trim() === '0s')`);
  await evaluate(`document.getElementById('chat-scroll-show').click()`);
  await waitFor(`!${pill}.inert && getComputedStyle(${pill}).visibility === 'visible'`);
  assert.deepEqual(exceptions, []);
  console.log('ChatLayoutScrollButton: named examples, pill sizes, names, keyboard activation, inert exit, and reduced motion passed');
});
