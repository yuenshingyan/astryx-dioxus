import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8140'});
  await send('Page.bringToFront');
  await waitFor(`!!document.getElementById('avatar-overflow-action')`);
  assert.deepEqual(await evaluate(`['zero','large','action'].map(id => {
    const node = document.getElementById('avatar-overflow-' + id);
    return [node.tagName, node.textContent.trim(), node.getAttribute('aria-label'), node.offsetHeight,
      id === 'large' ? node.offsetWidth > 40 : node.offsetWidth === 40];
  })`), [
    ['SPAN', '+0', '0 more', 40, true],
    ['SPAN', '+4912', '4,912 more', 40, true],
    ['BUTTON', '+3', '3 more', 40, true],
  ]);
  const groups = `document.querySelectorAll('#avatar-group-overflow-examples [role="group"]')`;
  const three = ['Alex Daniels', 'Ann Smith', 'Carol Davis'];
  assert.deepEqual(await evaluate(`Array.from(${groups}, group => {
    const overflow = group.lastElementChild;
    const avatars = [...group.querySelectorAll('.astryx-avatar')];
    return [group.previousElementSibling.textContent.trim(), avatars.map(avatar => avatar.getAttribute('aria-label')),
      overflow.textContent.trim(), overflow.getAttribute('aria-label'), overflow.getAttribute('role'),
      overflow.tabIndex, overflow.offsetHeight, avatars.at(-1).offsetHeight,
      avatars.at(-1).getBoundingClientRect().right - overflow.getBoundingClientRect().left];
  })`), [
    ['Default overflow count', three, '+2', '2 more', 'img', -1, 52, 52, 12],
    ['Custom count text', three, '12+', '12 more', 'img', -1, 52, 52, 12],
    ['Reviewers', three, '+2', '2 more', 'img', -1, 52, 52, 12],
    ['Team members', three, '12+', '12 more', 'img', -1, 52, 52, 12],
    ['Default overflow', three, '+5', '5 more', 'img', -1, 52, 52, 12],
    ['Custom count text', three.slice(0, 2), '12+', '12 more', 'img', -1, 52, 52, 12],
  ]);

  const zero = `document.getElementById('avatar-overflow-zero')`;
  const action = `document.getElementById('avatar-overflow-action')`;
  const activations = `document.getElementById('avatar-overflow-activations').textContent`;
  const pressKey = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  await waitFor('document.hasFocus()');
  // Start just before the wide static indicator: Tab should skip it and reach the action.
  await evaluate(`(() => { ${zero}.tabIndex = -1; ${zero}.focus(); })()`);
  await pressKey('Tab', 'Tab', 9);
  await waitFor(`document.activeElement === ${action} && ${action}.matches(':focus-visible')`);
  assert.equal(await evaluate(`(() => {
    const style = getComputedStyle(${action});
    return style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
  })()`), true);
  await pressKey('Enter', 'Enter', 13, '\r');
  await waitFor(`${activations} === '1'`);
  await pressKey(' ', 'Space', 32, ' ');
  await waitFor(`${activations} === '2'`);

  const background = node => evaluate(`getComputedStyle(${node}).backgroundImage`);
  const hover = async node => {
    const [x, y] = await evaluate(`(() => {
      ${node}.scrollIntoView({block: 'center'});
      const rect = ${node}.getBoundingClientRect();
      return [rect.left + rect.width / 2, rect.top + rect.height / 2];
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await waitFor(`${node}.matches(':hover')`);
  };
  const staticBackground = await background(zero);
  await hover(zero);
  assert.equal(await background(zero), staticBackground);
  const buttonBackground = await background(action);
  await hover(action);
  assert.notEqual(await background(action), buttonBackground);

  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const [role, name] of [['image', '12 more'], ['button', '3 more']]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name));
  }
  assert.deepEqual(exceptions, []);
  console.log('AvatarGroupOverflow: pinned examples, geometry, count names, and interaction states passed');
});
