import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8226'});
  const item = value => `document.querySelector('#tab-examples [data-tab-value="${value}"]')`;
  await waitFor(`${item('inbox')}?.getAttribute('aria-current') === 'true'`);
  await evaluate(`${item('archive')}.focus()`);
  const enter = async () => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  };
  await enter();
  await waitFor(`${item('archive')}.getAttribute('aria-current') === 'true'`);
  assert.ok(await evaluate(`document.activeElement === ${item('archive')}`));
  await evaluate(`${item('drafts')}.click()`);
  assert.equal(await evaluate(`${item('archive')}.getAttribute('aria-current')`), 'true');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Drafts' && node.properties.some(p => p.name === 'disabled' && p.value.value)));

  const starFill = `${item('favorites')}.querySelector('svg').getAttribute('fill')`;
  assert.equal(await evaluate(starFill), 'currentColor');
  await evaluate(`${item('recent')}.click()`);
  await waitFor(`${item('recent')}.getAttribute('aria-current') === 'true'`);
  assert.equal(await evaluate(starFill), 'none');
  await evaluate(`${item('favorites')}.click()`);
  await waitFor(`${starFill} === 'currentColor'`);

  const editor = item('app');
  assert.equal(await evaluate(`${editor}.closest('nav').getAttribute('aria-label')`), 'Open files');
  assert.ok(await evaluate(`(() => {
    const edge = tab => {
      const box = tab.getBoundingClientRect();
      const indicator = tab.querySelector('.astryx-tab-indicator').getBoundingClientRect();
      return [indicator.left - box.left, box.right - indicator.right];
    };
    return edge(${editor}).every(gap => Math.abs(gap) < 0.5) &&
      edge(${item('archive')}).every(gap => gap > 0.5);
  })()`), 'only the editor underline reaches both tab edges');
  assert.deepEqual(await evaluate(`(() => {
    const example = document.getElementById('tab-editor-example');
    try {
      return ['light', 'dark'].map(mode => {
        example.style.colorScheme = mode;
        return getComputedStyle(${editor}).colorScheme;
      });
    } finally { example.style.removeProperty('color-scheme'); }
  })()`), ['light', 'dark']);

  const general = item('general');
  const advanced = item('advanced');
  const tip = `document.querySelector('#tab-help-example [role="tooltip"]')`;
  await waitFor(`${tip}?.id && ${general}.getAttribute('aria-describedby')?.split(' ').includes(${tip}.id)`);
  assert.ok(await evaluate(`(() => {
    const tab = ${general};
    const list = tab.closest('[role="tablist"]');
    return !list.contains(${tip}) &&
      !tab.querySelector('button, a[href], input, select, textarea, [tabindex], [contenteditable="true"]') &&
      !!tab.querySelector('svg')?.closest('[aria-hidden="true"]');
  })()`), 'help stays outside the strip and the info glyph is decorative');
  await evaluate(`${general}.focus()`);
  await waitFor(`${tip}.matches(':popover-open')`);
  const helpTree = await send('Accessibility.getFullAXTree');
  assert.ok(helpTree.nodes.some(node => !node.ignored && node.role?.value === 'tab' &&
    node.name?.value === 'General' && node.description?.value === 'Name, language, and time zone for this workspace.'));
  assert.deepEqual(await evaluate(`[${general}.getAttribute('aria-controls'), ${advanced}.getAttribute('aria-controls')]`),
    ['panel-general', 'panel-advanced']);
  await evaluate(`${advanced}.focus()`);
  await enter();
  await waitFor(`${advanced}.getAttribute('aria-selected') === 'true' &&
    document.getElementById('panel-general').hidden && !document.getElementById('panel-advanced').hidden`);
  assert.deepEqual(exceptions, []);
  console.log('Tab: selection, icon swapping, scoped underline geometry, and external help passed');
});
