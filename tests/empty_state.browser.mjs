import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8133'});
  await send('Page.bringToFront');
  await waitFor(`document.readyState === 'complete' && !!document.getElementById('empty-state-dynamic')`);
  const live = `document.querySelector('[data-astryx-live-region="polite"]')`;
  await waitFor(`${live}?.textContent === ''`);
  const root = `document.getElementById('empty-state-dynamic')`;
  const click = () => evaluate(`document.getElementById('empty-state-toggle').click()`);
  assert.deepEqual(await evaluate(`(() => {
    const compact = document.getElementById('empty-state-compact');
    const regular = ${root};
    return [regular.querySelector('h4').textContent, getComputedStyle(compact.querySelector('.astryx-empty-state__actions')).flexDirection,
      getComputedStyle(regular.querySelector('.astryx-empty-state__actions')).flexDirection,
      parseFloat(getComputedStyle(compact).paddingBlockStart) < parseFloat(getComputedStyle(regular).paddingBlockStart),
      compact.firstElementChild.getAttribute('aria-hidden'), compact.hasAttribute('aria-live')];
  })()`), ['Nothing to review', 'column', 'row', true, 'true', false]);
  await click();
  await waitFor(`${live}.textContent === 'No matching results Try another query.'`);
  // Exercise separate announcement turns, not the writer's same-frame batching.
  await waitFor(`${live}.textContent === ''`);
  await click();
  await waitFor(`${live}.textContent === 'No matching results Try fewer filters.'`);
  await waitFor(`${live}.textContent === ''`);
  await click();
  await waitFor(`${root} === null`);
  await click();
  await waitFor(`${live}.textContent === 'Nothing to review Try another query.'`);
  await waitFor(`${live}.textContent === ''`);

  assert.deepEqual(await evaluate(`(() => {
    const initial = document.getElementById('empty-state-showcase');
    return [initial.querySelector('.astryx-empty-state-title').tagName,
      initial.hasAttribute('data-variant')];
  })()`), ['H3', false], 'omitted props select h3 and regular density');

  const title = `${root}.querySelector('.astryx-empty-state-title')`;
  const measureLayout = () => evaluate(`(() => {
    const root = ${root};
    const style = getComputedStyle(root);
    const actions = root.querySelector('.astryx-empty-state__actions');
    const [first, second] = Array.from(actions.querySelectorAll(':scope > button'),
      button => button.getBoundingClientRect());
    return {
      blockPadding: parseFloat(style.paddingBlockStart),
      inlinePadding: parseFloat(style.paddingInlineStart),
      gap: parseFloat(style.rowGap),
      direction: getComputedStyle(actions).flexDirection,
      sideBySide: (first.right <= second.left || second.right <= first.left) && first.top === second.top,
      stacked: first.bottom <= second.top,
    };
  })()`);
  const regular = await measureLayout();
  assert.equal(regular.direction, 'row');
  assert.equal(regular.sideBySide, true);

  for (const isCompact of [false, true]) {
    if (isCompact) {
      await evaluate(`document.getElementById('empty-state-density').click()`);
      await waitFor(`${root}.dataset.variant === 'compact'`);
      const compact = await measureLayout();
      assert.equal(compact.direction, 'column');
      assert.equal(compact.stacked, true);
      for (const property of ['blockPadding', 'inlinePadding', 'gap']) {
        assert.ok(compact[property] < regular[property], `compact ${property} should be smaller`);
      }
    }

    const typography = () => evaluate(`(() => {
      const style = getComputedStyle(${title});
      return [style.fontSize, style.lineHeight, style.fontWeight, style.fontFamily];
    })()`);
    const fixedTypography = await typography();
    for (const level of [4, 5, 6, 1, 2, 3]) {
      await waitFor(`${title}.tagName === 'H${level}'`);
      assert.equal(await evaluate(`${title}.textContent`), 'Nothing to review');
      assert.deepEqual(await typography(), fixedTypography,
        `h${level} should not change title typography (compact: ${isCompact})`);
      await evaluate(`document.getElementById('empty-state-heading-level').click()`);
    }
    await waitFor(`${title}.tagName === 'H4'`);
  }

  const pattern = id => `document.getElementById(${JSON.stringify(`empty-state-${id}`)})`;
  const feedback = pattern('action');
  const verifyAction = async (id, label, message) => {
    const button = `Array.from(${pattern(id)}.querySelectorAll('button'))
      .find(button => button.textContent.trim() === ${JSON.stringify(label)})`;
    await evaluate(`${button}.focus()`);
    assert.equal(await evaluate(`document.activeElement === ${button}`), true,
      `${id}: ${label} accepts keyboard focus`);
    // Include Enter's character payload so CDP triggers native button activation.
    await send('Input.dispatchKeyEvent', {
      type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r',
    });
    await send('Input.dispatchKeyEvent', {
      type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13,
    });
    await waitFor(`${feedback}.textContent === ${JSON.stringify(message)}`);
    assert.equal(await evaluate(`document.activeElement === ${button}`), true,
      `${id}: action feedback does not steal focus`);
  };
  for (const [id, heading] of [
    ['showcase', 'No results found'], ['actions', 'No results found'],
    ['compact', 'No notifications'], ['onboarding', 'No projects yet'],
  ]) {
    assert.deepEqual(await evaluate(`(() => {
      const root = ${pattern(id)};
      const [icon, text, actions] = root.children;
      return [icon.getAttribute('aria-hidden'), !!icon.querySelector('svg'),
        text.firstElementChild.textContent, !!text.querySelector('.astryx-empty-state-description'),
        !!actions.querySelector('button'), root.hasAttribute('role')];
    })()`), ['true', true, heading, true, true, false], id);
  }
  await verifyAction('showcase', 'Clear filters', 'Demo: your filters would be cleared here');
  await verifyAction('actions', 'Go back', 'Demo: you would go back to the previous page here');
  await verifyAction('actions', 'Clear filters', 'Demo: your filters would be cleared here');
  assert.ok(await evaluate(`(() => {
    const compact = ${pattern('compact')};
    const card = compact.closest('.astryx-card');
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    return card.getBoundingClientRect().width <= 18 * rem + 1 && compact.scrollWidth <= compact.clientWidth;
  })()`), 'compact pattern should fit its constrained Card');
  assert.deepEqual(await evaluate(`(() => {
    const compact = ${pattern('compact')};
    const actions = compact.querySelector('.astryx-empty-state__actions');
    const buttons = Array.from(actions.querySelectorAll('button'));
    const [first, second] = buttons.map(button => button.getBoundingClientRect());
    return [compact.dataset.variant, actions.children.length,
      actions.firstElementChild.contains(buttons[0]) && actions.firstElementChild.contains(buttons[1]),
      first.top === second.top && first.right <= second.left,
      buttons.map(button => button.dataset.size),
      compact.querySelector('.astryx-empty-state-description').textContent];
  })()`), ['compact', 1, true, true, ['sm', 'sm'],
    "You're all caught up. New notifications will appear here."],
  'compact keeps the caller-owned HStack row inside the vertical action slot');
  await verifyAction('compact', 'Settings', 'Demo: notification settings would open here');
  await verifyAction('compact', 'Refresh', 'Demo: notifications would be checked again here');
  assert.equal(await evaluate(`${pattern('list')}.querySelector('h4').textContent`), 'No recent projects');
  for (const id of ['showcase', 'actions', 'compact', 'list', 'onboarding']) {
    assert.deepEqual(await evaluate(`(() => {
      const root = ${pattern(id)};
      const description = root.querySelector('.astryx-empty-state-description');
      const actions = root.querySelector('.astryx-empty-state__actions');
      return [!!description.textContent.trim(),
        !!(description.compareDocumentPosition(actions) & Node.DOCUMENT_POSITION_FOLLOWING),
        !!actions.querySelector('button, a[href]'),
        root.matches('[role="alert"], [aria-live]') || !!root.querySelector(
          '[role="alert"], .astryx-empty-state__text[aria-live], .astryx-empty-state__text [aria-live]')];
    })()`), [true, true, true, false], `${id}: guidance then next step, not an alert`);
  }
  await evaluate(`${pattern('list')}.querySelector('a[href="#empty-state-container"]').click()`);
  await waitFor(`location.hash === '#empty-state-container'`);
  assert.ok(await evaluate(`!!${pattern('onboarding')}.closest('.astryx-card')`));
  await verifyAction('onboarding', 'Import', 'Demo: a project import would start here');
  await verifyAction('onboarding', 'Create project', 'Demo: a new project form would open here');

  assert.deepEqual(exceptions, []);
  console.log('EmptyState: native headings and typography, layout, showcase actions, and live-region writes passed');
});
