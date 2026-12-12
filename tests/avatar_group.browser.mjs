import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8141'});
  await send('Page.bringToFront');
  const group = `document.getElementById('avatar-group-reviewers')`;
  const members = `${group}.querySelectorAll('[data-avatar-item]')`;
  const hint = `${group}.querySelector('[data-astryx-avatar-group-hint]')`;
  const description = `${group}.getAttribute('aria-describedby')`;
  await waitFor(`${group}?.getAttribute('aria-describedby')?.includes('astryx-avatar-group-hint')`);
  const hintId = await evaluate(`${hint}.id`);
  const callerId = 'avatar-group-description';
  const combinedDescription = `${callerId} ${hintId}`;
  assert.equal(await evaluate(`${hint}.textContent`), 'Use arrow keys to move between avatars');
  assert.equal(await evaluate(description), combinedDescription);
  assert.deepEqual(await evaluate(`[...${members}].map(node => [node.offsetWidth, node.tabIndex])`), [[52, 0], [52, -1], [52, -1], [52, -1]]);
  assert.deepEqual(await evaluate(`(() => {
    const [first, second] = ${members};
    const attendees = document.getElementById('avatar-group-attendees');
    return [first.offsetLeft - ${group}.offsetLeft, second.offsetLeft - first.offsetLeft,
      attendees.querySelector('.astryx-avatar').offsetWidth, attendees.querySelectorAll('[tabindex]').length,
      attendees.hasAttribute('aria-describedby'), !!attendees.querySelector('[data-astryx-avatar-group-hint]')];
  })()`), [0, 40, 28, 0, false, false]);
  const key = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode});
  };
  const checkFocus = async index => assert.equal(await evaluate(`document.activeElement === ${members}[${index}] && document.activeElement.tabIndex === 0`), true);
  await waitFor('document.hasFocus()');
  await evaluate(`${members}[0].focus()`);
  await key('Tab', 9);
  assert.equal(await evaluate(`${group}.contains(document.activeElement)`), false,
    'Tab must leave the group, not visit each interactive avatar');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8});
  await checkFocus(0);
  await key('ArrowRight', 39);
  await checkFocus(1);
  await key('End', 35);
  await checkFocus(3);
  await key('Enter', 13, '\r');
  await waitFor(`!!document.getElementById('avatar-group-result')`);
  await key('ArrowRight', 39);
  await checkFocus(0);
  await evaluate(`${group}.dir = 'rtl'`);
  await key('ArrowLeft', 37);
  await checkFocus(1);
  await evaluate(`document.getElementById('avatar-group-toggle-keys').click()`);
  await key('ArrowRight', 39);
  await checkFocus(1);

  await evaluate(`${members}.forEach(member => { member.hidden = true; })`);
  await waitFor(`${hint} === null && ${description} === '${callerId}'`);
  await evaluate(`${members}.forEach(member => { member.hidden = false; })`);
  await waitFor(`${hint}?.id === '${hintId}' && ${description} === ${JSON.stringify(combinedDescription)}`);
  const previewGroup = `document.getElementById('avatar-group-previews')`;
  const previewMembers = `${previewGroup}.querySelectorAll('a[data-avatar-item]')`;
  const alexCard = `document.querySelector('[role="dialog"][aria-label="Alex Daniels preview"]')`;
  const annCard = `document.querySelector('[role="dialog"][aria-label="Ann Smith preview"]')`;
  const tooltip = `${previewGroup}.querySelector('[role="tooltip"][data-tooltip-wraps-element]')`;
  await waitFor(`${alexCard} && ${annCard} && ${tooltip} && ${previewMembers}[2]?.tabIndex === -1`);
  const previewTabs = `[...${previewMembers}].map(node => node.tabIndex)`;
  assert.deepEqual(await evaluate(previewTabs), [0, -1, -1]);
  const previewGeometry = `(() => {
    const [first, second, third] = [...${previewMembers}].map(node => node.getBoundingClientRect());
    return [first.left - ${previewGroup}.getBoundingClientRect().left,
      first.right - second.left, second.right - third.left,
      first.width, second.width, third.width];
  })()`;
  // FR3: the first member starts flush, and each pair overlaps by a quarter of 48px.
  const expectedGeometry = [0, 12, 12, 52, 52, 52];
  assert.deepEqual(await evaluate(previewGeometry), expectedGeometry);
  const tooltips = `[...${previewGroup}.querySelectorAll('[role="tooltip"]')]
    .map(node => [node === ${tooltip}, node.textContent, node.matches(':popover-open')])`;
  assert.deepEqual(await evaluate(tooltips), [[true, 'Research lead', false]]);

  await waitFor('document.hasFocus()');
  await evaluate(`${previewGroup}.scrollIntoView({block: 'center'})`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  const [x, y] = await evaluate(`(() => {
    const rect = ${previewMembers}[0].getBoundingClientRect();
    return [rect.left + rect.width / 2, rect.top + rect.height / 2];
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
  await waitFor(`${alexCard}.matches(':popover-open')`);
  assert.deepEqual(await evaluate(previewGeometry), expectedGeometry);
  assert.deepEqual(await evaluate(tooltips), [[true, 'Research lead', false]]);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  await waitFor(`!${alexCard}.matches(':popover-open')`);

  await evaluate(`${previewMembers}[0].focus()`);
  await key('ArrowRight', 39);
  await waitFor(`${annCard}.matches(':popover-open') && !${alexCard}.matches(':popover-open')`);
  assert.deepEqual(await evaluate(previewTabs), [-1, 0, -1]);
  assert.equal(await evaluate(`document.activeElement === ${previewMembers}[1]`), true);

  await key('ArrowRight', 39);
  await waitFor(`${tooltip}.matches(':popover-open') && !${annCard}.matches(':popover-open')`);
  assert.equal(await evaluate(`document.activeElement === ${previewMembers}[2]`), true);
  assert.equal(
    await evaluate(`${previewMembers}[2].getAttribute('aria-describedby')`),
    await evaluate(`${tooltip}.id`),
  );
  assert.deepEqual(await evaluate(tooltips), [[true, 'Research lead', true]]);
  assert.deepEqual(await evaluate(previewTabs), [-1, -1, 0]);
  assert.deepEqual(await evaluate(previewGeometry), expectedGeometry);
  assert.deepEqual(exceptions, []);
  console.log('AvatarGroup: geometry and roving focus through HoverCard and Tooltip without built-in tooltips passed');
});
