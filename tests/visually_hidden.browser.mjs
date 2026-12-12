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
  const clipped = tag => [tag, 'absolute', 'rect(0px, 0px, 0px, 0px)', 1, 1, 'none', 'none', null];
  const clipMetrics = `el => {
    const css = getComputedStyle(el), rect = el.getBoundingClientRect();
    return [el.tagName, css.position, css.clip, rect.width, rect.height, css.pointerEvents, css.userSelect, el.getAttribute('aria-hidden')];
  }`;
  assert.deepEqual(await evaluate(`['#vh-heading', '#vh-live', '#vh-actions', '#vh-results', '#vh-filter > span:not([aria-hidden])']
    .map(selector => document.querySelector(selector)).map(${clipMetrics})`),
  ['H2', 'DIV', 'DIV', 'DIV', 'SPAN'].map(clipped));

  await send('Accessibility.enable');
  const {root} = await send('DOM.getDocument');
  const axFor = async selector => {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    assert.ok(nodeId, selector);
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.ok(node && !node.ignored, `${selector} is exposed in AX`);
    return node;
  };
  const heading = await axFor('#vh-heading');
  assert.equal(heading.role.value, 'heading');
  assert.equal(heading.name.value, 'Build status');
  assert.equal(heading.properties.find(property => property.name === 'level')?.value.value, 2);
  assert.equal(await evaluate(`(() => {
    const cards = document.getElementById('vh-heading').nextElementSibling;
    return ['astryx-core', 'astryx-charts', 'astryx-cli'].every(name => cards.textContent.includes(name));
  })()`), true, 'hidden heading precedes the build cards');
  const filter = await axFor('#vh-filter');
  assert.equal(filter.role.value, 'button');
  assert.equal(filter.name.value, 'Show passing builds only');

  const axTree = async () => (await send('Accessibility.getFullAXTree')).nodes;
  const nodes = await axTree();
  const has = (role, name) => nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name);
  for (const name of ['Download','Share','Delete']) assert.ok(has('button', name), name);
  for (const [delta, context] of [['+12%', 'increase from last month'], ['-4%', 'decrease from last month']]) {
    assert.deepEqual(await evaluate(`(() => {
      const suffix = [...document.querySelectorAll('#visually-hidden-examples span')]
        .find(span => span.textContent.trim() === ${JSON.stringify(context)});
      return [suffix.parentElement.textContent, (${clipMetrics})(suffix)];
    })()`), [`${delta} ${context}`, clipped('SPAN')], context);
    assert.ok(nodes.some(node => !node.ignored && node.name?.value?.includes(context)), context);
  }
  const assertAxText = async message => {
    assert.ok((await axTree()).some(node => !node.ignored && node.name?.value === message), message);
  };
  const assertTaskLiveRegion = async column => {
    const message = `Task moved to ${column}`;
    const region = await axFor('#vh-live');
    assert.equal(region.properties?.find(property => property.name === 'live')?.value.value,
      'polite', `${message}: AX live setting`);
    const text = (await axTree()).filter(node => !node.ignored
      && region.childIds?.includes(node.nodeId) && node.role?.value === 'StaticText');
    assert.deepEqual(text.map(node => node.name?.value), [message], 'text in the task live region');
  };
  assert.deepEqual(await evaluate(`(() => {
    const control = window.moveControl = document.getElementById('vh-move');
    const region = window.originalLive = document.getElementById('vh-live');
    control.focus();
    return [region.getAttribute('aria-live'), region.textContent, document.activeElement === control];
  })()`), ['polite', 'Task moved to Backlog', true]);
  await assertTaskLiveRegion('Backlog');
  for (const column of ['In progress', 'Done', 'Backlog']) {
    const message = `Task moved to ${column}`;
    await press('Enter', 'Enter', 13, '\r');
    await waitFor(`originalLive.textContent === ${JSON.stringify(message)}`);
    assert.deepEqual(await evaluate(`[
      originalLive === document.getElementById('vh-live'),
      originalLive.getAttribute('aria-live'),
      document.activeElement === moveControl,
      moveControl.parentElement.textContent.includes(${JSON.stringify(`Task is in ${column}`)}),
      (${clipMetrics})(originalLive)
    ]`), [true, 'polite', true, true, clipped('DIV')], message);
    await assertTaskLiveRegion(column);
  }
  assert.deepEqual(await evaluate(`(() => {
    const control = document.getElementById('vh-filter');
    const region = window.originalResults = document.getElementById('vh-results');
    return [control.hasAttribute('aria-label'), control.hasAttribute('aria-labelledby'),
      control.querySelector('span[aria-hidden="true"]').textContent,
      control.querySelector('span:not([aria-hidden])').textContent,
      region.tagName, region.getAttribute('aria-live'), region.getAttribute('aria-atomic'), region.textContent];
  })()`), [false, false, '✓', 'Show passing builds only', 'DIV', 'polite', 'true', '2 build results']);
  await waitFor('originalResults.dataset.mounts === "1"');
  assert.equal(await evaluate('originalResults.dataset.clicks'), '0');
  const assertFilterState = async (message, isFiltered, builds) => {
    await waitFor(`originalResults.textContent === ${JSON.stringify(message)}`);
    assert.deepEqual(await evaluate(`(() => {
      const control = document.getElementById('vh-filter');
      return [originalResults === document.getElementById('vh-results'),
        originalResults.getAttribute('aria-live'), document.activeElement === control,
        control.getAttribute('aria-pressed'),
        [...control.nextElementSibling.querySelectorAll('li')].map(item => item.textContent)];
    })()`), [true, 'polite', true, String(isFiltered), builds], message);
    await assertAxText(message);
  };
  await evaluate(`document.getElementById('vh-filter').focus()`);
  await press(' ', 'Space', 32, ' ');
  await assertFilterState('1 build result', true, ['astryx-core — Passing']);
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
  await assertFilterState('2 build results', false, ['astryx-core — Passing', 'astryx-charts — Failing']);
  assert.equal(exceptions.length, 0);
  console.log('VisuallyHidden: clipping, AX content and names, keyboard updates and focus, persistent regions, and custom-root event delivery passed');
});
