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

  // The pinned TabShowcase contains Inbox + its info Badge; Archive/Drafts are
  // additional local examples, not evidence of pinned visual parity.
  assert.equal(await evaluate(`${item('inbox')}.querySelector('.astryx-tab__label > span').textContent`), 'Inbox');
  assert.equal(await evaluate(`${item('inbox')}.querySelector('.astryx-tab__end .astryx-badge').textContent`), '3');
  assert.ok(await evaluate(`${item('archive')}.querySelector('.astryx-tab__icon svg') !== null`));
  assert.ok(await evaluate(`${item('archive')}.querySelector('.astryx-tab__end .astryx-status-dot') !== null`));

  assert.equal(await evaluate(`document.querySelector('#tab-with-selected-icon h3').textContent`), 'Tab — Selected Icon');
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#tab-with-selected-icon .astryx-tab__label > span:first-child')].map(label => label.textContent)`),
    ['Favorites', 'Recent']);
  const star = `${item('favorites')}.querySelector('svg')`;
  const starPath = 'm8 1.5 2 4.1 4.5.7-3.3 3.2.8 4.5-4-2.1L4 14l.8-4.5-3.3-3.2 4.5-.7L8 1.5Z';
  const assertStar = async (fill, stroke) => {
    assert.deepEqual(await evaluate(`(() => {
      const svg = ${star};
      return [svg.getAttribute('viewBox'), svg.getAttribute('fill'),
        svg.getAttribute('stroke'), svg.querySelector('path').getAttribute('d'),
        !!svg.closest('[aria-hidden="true"]')];
    })()`), ['0 0 16 16', fill, stroke, starPath, true]);
  };
  await assertStar('currentColor', 'none');
  assert.equal(await evaluate(`${item('recent')}.querySelector('.astryx-tab__icon')`), null);
  const starFill = `${star}.getAttribute('fill')`;
  assert.equal(await evaluate(starFill), 'currentColor');
  await evaluate(`${item('recent')}.click()`);
  await waitFor(`${item('recent')}.getAttribute('aria-current') === 'true'`);
  assert.equal(await evaluate(starFill), 'none');
  await assertStar('none', 'currentColor');
  await evaluate(`${item('favorites')}.click()`);
  await waitFor(`${starFill} === 'currentColor'`);
  await assertStar('currentColor', 'none');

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
    // The semantic strip is inside the TabList root with its paging controls.
    const listRoot = list.closest('.astryx-tab-list');
    return ${tip}.getAttribute('data-tooltip-anchor') === tab.id &&
      listRoot.parentElement === ${tip}.parentElement &&
      !!(listRoot.compareDocumentPosition(${tip}) & Node.DOCUMENT_POSITION_FOLLOWING) &&
      !listRoot.contains(${tip}) &&
      !tab.querySelector('button, a[href], input, select, textarea, [tabindex], [contenteditable="true"]') &&
      !!tab.querySelector('.astryx-tab__end svg')?.closest('[aria-hidden="true"]');
  })()`), 'help stays outside the strip and the info glyph is decorative');
  await evaluate(`${general}.focus()`);
  await waitFor(`${tip}.matches(':popover-open')`);
  const helpTree = await send('Accessibility.getFullAXTree');
  assert.ok(helpTree.nodes.some(node => !node.ignored && node.role?.value === 'tab' &&
    node.name?.value === 'General' && node.description?.value === 'Name, language, and time zone for this workspace.'));
  assert.deepEqual(await evaluate(`[${general}.getAttribute('aria-controls'), ${advanced}.getAttribute('aria-controls')]`),
    ['panel-general', 'panel-advanced']);
  const assertPanels = async selected => {
    assert.deepEqual(await evaluate(`(() => {
      return [${general}, ${advanced}].map(tab => {
        const panel = document.getElementById(tab.getAttribute('aria-controls'));
        return [tab.dataset.tabValue, tab.getAttribute('aria-selected'), panel?.getAttribute('role'),
          panel?.getAttribute('aria-labelledby') === tab.id, panel?.hidden];
      });
    })()`), [
      ['general', String(selected === 'general'), 'tabpanel', true, selected !== 'general'],
      ['advanced', String(selected === 'advanced'), 'tabpanel', true, selected !== 'advanced'],
    ]);
  };
  await assertPanels('general');
  await evaluate(`${advanced}.focus()`);
  await enter();
  await waitFor(`${advanced}.getAttribute('aria-selected') === 'true' &&
    document.getElementById('panel-general').hidden && !document.getElementById('panel-advanced').hidden`);
  await assertPanels('advanced');
  await evaluate(`${general}.focus()`);
  await enter();
  await waitFor(`${general}.getAttribute('aria-selected') === 'true' &&
    !document.getElementById('panel-general').hidden && document.getElementById('panel-advanced').hidden`);
  await assertPanels('general');
  assert.deepEqual(exceptions, []);
  console.log('Tab: selection, icon swapping, scoped underline geometry, and external help passed');
});
