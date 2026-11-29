import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8119'});
  await waitFor('!!document.getElementById("vh-actions")');
  assert.deepEqual(await evaluate(`['vh-heading','vh-live','vh-actions'].map(id => {
    const el = document.getElementById(id), css = getComputedStyle(el), rect = el.getBoundingClientRect();
    return [el.tagName, css.position, css.clip, rect.width, rect.height, css.pointerEvents, css.userSelect, el.getAttribute('aria-hidden')];
  })`), ['H2','DIV','DIV'].map(tag => [tag,'absolute','rect(0px, 0px, 0px, 0px)',1,1,'none','none',null]));
  await send('Accessibility.enable');
  const {nodes} = await send('Accessibility.getFullAXTree');
  const has = (role, name) => nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name);
  assert.ok(has('heading', 'Build status'));
  for (const name of ['Download','Share','Delete']) assert.ok(has('button', name), name);
  for (const name of ['increase from last month','decrease from last month']) {
    assert.ok(nodes.some(node => !node.ignored && node.name?.value?.includes(name)), name);
  }
  assert.deepEqual(await evaluate(`(() => {
    const control = window.moveControl = document.getElementById('vh-move');
    const region = window.originalLive = document.getElementById('vh-live');
    control.focus();
    return [region.getAttribute('aria-live'), region.textContent, document.activeElement === control];
  })()`), ['polite', 'Task moved to Backlog', true]);
  for (const column of ['In progress', 'Done', 'Backlog']) {
    const message = `Task moved to ${column}`;
    await press('Enter', 'Enter', 13, '\r');
    await waitFor(`originalLive.textContent === ${JSON.stringify(message)}`);
    assert.deepEqual(await evaluate(`[
      originalLive === document.getElementById('vh-live'),
      originalLive.getAttribute('aria-live'),
      document.activeElement === moveControl,
      moveControl.parentElement.textContent.includes(${JSON.stringify(`Task is in ${column}`)})
    ]`), [true, 'polite', true, true], message);
    const {nodes: updatedNodes} = await send('Accessibility.getFullAXTree');
    assert.ok(updatedNodes.some(node => !node.ignored && node.name?.value === message), message);
  }
  assert.ok(has('button', 'Show passing builds only'));
  assert.deepEqual(await evaluate(`(() => {
    const control = document.getElementById('vh-filter');
    const region = window.originalResults = document.getElementById('vh-results');
    return [control.hasAttribute('aria-label'), control.hasAttribute('aria-labelledby'),
      region.tagName, region.getAttribute('aria-live'), region.textContent];
  })()`), [false, false, 'DIV', 'polite', '2 build results']);
  await waitFor('originalResults.dataset.mounts === "1"');
  assert.equal(await evaluate('originalResults.dataset.clicks'), '0');
  await evaluate(`document.getElementById('vh-filter').focus()`);
  await press(' ', 'Space', 32, ' ');
  await waitFor('originalResults.textContent === "1 build result"');
  assert.equal(await evaluate(`originalResults === document.getElementById('vh-results')
    && originalResults.getAttribute('aria-live') === 'polite'
    && document.activeElement === document.getElementById('vh-filter')
    && document.activeElement.getAttribute('aria-pressed') === 'true'`), true);
  assert.equal(await evaluate('originalResults.dataset.clicks'), '0');
  // Test delivery without hit-testing: the clipped root deliberately ignores pointer hits.
  await evaluate('originalResults.click()');
  await waitFor('originalResults.dataset.clicks === "1"');
  await evaluate('originalResults.click()');
  await waitFor('originalResults.dataset.clicks === "2"');
  assert.equal(await evaluate(`originalResults === document.getElementById('vh-results')
    && originalResults.dataset.mounts === '1'
    && originalResults.textContent === '1 build result'`), true);
  await press(' ', 'Space', 32, ' ');
  await waitFor('originalResults.textContent === "2 build results"');
  assert.equal(await evaluate(`originalResults === document.getElementById('vh-results')
    && originalResults.getAttribute('aria-live') === 'polite'
    && document.activeElement === document.getElementById('vh-filter')
    && document.activeElement.getAttribute('aria-pressed') === 'false'`), true);
  assert.equal(exceptions.length, 0);
  console.log('VisuallyHidden: clipping, AX content and names, keyboard updates and focus, persistent regions, and custom-root event delivery passed');
});
