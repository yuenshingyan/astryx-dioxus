import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8228'});

  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const select = (root, selector) => `${root}.querySelector(${JSON.stringify(selector)})`;
  const toggle = root => select(root, 'button[aria-controls]');
  const region = button => `document.getElementById(${button}.getAttribute('aria-controls'))`;
  const click = async element => evaluate(`${element}.click()`);
  const pressKey = async (key, code, windowsVirtualKeyCode, text) => {
    const event = {key, code, windowsVirtualKeyCode};
    // Chromium activates native buttons on the Enter keypress, not the keydown alone.
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...event, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const axHas = async name => {
    const {nodes} = await send('Accessibility.getFullAXTree');
    return nodes.some(node => !node.ignored && node.name?.value === name);
  };

  const collapsible = byId('chat-drawer-collapsible');
  const disclosure = toggle(collapsible);
  const content = region(disclosure);
  const summary = select(collapsible, '.astryx-chat-composer-drawer__summary');
  await waitFor(`${collapsible}?.querySelector('button[aria-expanded="true"]')`);
  const fileNames = ['design-spec.pdf', 'api-schema.json', 'screenshot.png', 'meeting-notes.md', 'test-results.csv', 'deploy-log.txt'];
  const removableFiles = root => `[...${root}.querySelectorAll('button[aria-label^="Remove "]')].map(button => button.getAttribute('aria-label').slice(7))`;
  assert.deepEqual(await evaluate(removableFiles(content)), fileNames,
    'Collapsible starts with all six pinned file tokens');
  assert.equal(await evaluate(`${select(summary, '.astryx-badge')}.textContent.trim()`), '6');
  assert.ok(await axHas('Remove test-results.csv'));
  await click(select(collapsible, 'button[aria-label="Remove deploy-log.txt"]'));
  await waitFor(`!${content}.textContent.includes('deploy-log.txt')`);
  await evaluate(`${disclosure}.focus()`);
  await pressKey(' ', 'Space', 32, ' ');
  await waitFor(`${content}.inert && ${disclosure}.getAttribute('aria-label') === 'Expand Files'`);
  assert.ok(await evaluate(`${content}.textContent.includes('design-spec.pdf')`));
  assert.equal(await evaluate(`${select(summary, '.astryx-badge')}.textContent.trim()`), '5');
  assert.equal(await evaluate(`getComputedStyle(${summary}).opacity`), '1');
  assert.equal(await evaluate(`getComputedStyle(${content}).transitionDuration`), '0s');
  assert.equal(await evaluate(`${content}.getBoundingClientRect().height`), 0);
  assert.ok(!(await axHas('Remove test-results.csv')));
  await evaluate(`${select(content, 'button[aria-label="Remove test-results.csv"]')}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${disclosure}`));
  await pressKey('Enter', 'Enter', 13, '\r');
  await waitFor(`!${content}.inert && ${disclosure}.getAttribute('aria-expanded') === 'true' && document.activeElement === ${disclosure}`);
  assert.equal(await evaluate(`getComputedStyle(${summary}).opacity`), '0');
  assert.equal(await evaluate(`${byId('chat-drawer-uncontrolled-requests')}.textContent`), '[true, false]',
    'Space and Enter each emit exactly one opposite-state callback in uncontrolled mode');

  const controlled = byId('chat-drawer-controlled');
  const controlledToggle = toggle(controlled);
  const controlledRegion = region(controlledToggle);
  const customSummary = select(controlled, '.astryx-chat-composer-drawer__summary');
  const summaryButton = select(customSummary, 'button');
  const apply = byId('apply-chat-drawer-request');
  const requests = byId('chat-drawer-controlled-requests');
  const sendAction = select(controlled, 'button[aria-label="Send"]');
  assert.equal(await evaluate(`${controlledToggle}.getAttribute('aria-label')`), 'Expand Context');
  assert.ok(await evaluate(`${customSummary}.inert && !${customSummary}.querySelector('.astryx-badge')`));
  assert.equal(await evaluate(`getComputedStyle(${customSummary}).opacity`), '1');
  assert.ok(await axHas('Expand Context'));
  assert.ok(!(await axHas('Project context ready')));
  await evaluate(`${controlledToggle}.focus(); ${summaryButton}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${controlledToggle}`));
  // Pointer activation over the custom summary must hit the disclosure, not caller markup.
  const {x, y} = await evaluate(`(() => {
    ${controlledToggle}.scrollIntoView({block: 'center'});
    const rect = ${summaryButton}.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', x, y, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', x, y, button: 'left', clickCount: 1});
  await waitFor(`${apply}.getAttribute('aria-disabled') !== 'true'`);
  assert.equal(await evaluate(`${requests}.textContent`), '[false]',
    'Pointer activation requests expansion exactly once without changing controlled state');
  assert.ok(await evaluate(`${controlledRegion}.inert && ${sendAction} && !${controlledRegion}.contains(${apply}) && !${controlledRegion}.contains(${sendAction})`));
  assert.ok(await axHas('Apply drawer request'));
  assert.ok(await axHas('Send'));
  await evaluate(`${apply}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${apply}`), 'Footer action remains focusable while collapsed');
  await evaluate(`${sendAction}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${sendAction}`), 'Send action remains focusable while collapsed');
  await click(apply);
  await waitFor(`!${controlledRegion}.inert && ${controlledToggle}.getAttribute('aria-label') === 'Collapse Context'`);
  await click(controlledToggle);
  await waitFor(`${apply}.getAttribute('aria-disabled') !== 'true'`);
  assert.ok(await evaluate(`!${controlledRegion}.inert`));
  assert.equal(await evaluate(`${requests}.textContent`), '[false, true]',
    'Controlled collapse requests true exactly once and waits for the owner');
  await click(apply);
  await waitFor(`${controlledRegion}.inert`);

  const attachments = byId('chat-drawer-attachments');
  assert.ok(await evaluate(`!${toggle(attachments)} && !${attachments}.querySelector('[inert]') && !${attachments}.querySelector('.astryx-chat-composer-drawer__summary')`),
    'Omitting count leaves attachments open without a toggle or count summary');
  const carousel = select(attachments, '[aria-roledescription="carousel"]');
  const scroller = select(carousel, '.astryx-carousel__scroller');
  await waitFor(`[...${scroller}.querySelectorAll('img')].filter(img => img.naturalWidth > 0).length === 5`);
  assert.ok(await evaluate(`${scroller}.scrollWidth > ${scroller}.clientWidth`));
  const next = select(carousel, 'button[data-carousel-step="next"]');
  await waitFor(`!${next}.hidden`);
  await click(next);
  await waitFor(`${scroller}.scrollLeft > 0`);
  await click(select(attachments, 'button[aria-label="Remove quarterly-report.pdf"]'));
  await waitFor(`!${attachments}.textContent.includes('quarterly-report.pdf')`);
  assert.ok(await evaluate(`${attachments}.textContent.includes('budget-forecast.xlsx')`),
    'Removing one file preserves the other file');
  await click(select(attachments, 'button[aria-label="Remove budget-forecast.xlsx"]'));
  await waitFor(`!${attachments}.textContent.includes('budget-forecast.xlsx')`);
  // Thumbnail combines the filename and image description in its default action name.
  const removeValley = select(attachments, 'button[aria-label="Remove valley.jpg — Misty valley"]');
  assert.ok(await evaluate(`Boolean(${removeValley})`), 'Valley thumbnail exposes its full remove action name');
  await click(removeValley);
  await waitFor(`${scroller}.querySelectorAll('img').length === 4 && !${removeValley}`);
  assert.ok(await evaluate(`!${scroller}.querySelector('img[alt="Misty valley"]')`),
    'Thumbnail removal removes the chosen image as well as its control');
  assert.ok(await evaluate(`!${toggle(attachments)} && !${attachments}.querySelector('[inert]') && ${scroller}.getBoundingClientRect().height > 0`),
    'Removing files and a thumbnail never collapses the no-count drawer');

  const feedback = byId('chat-drawer-feedback');
  assert.ok(await axHas('Do you want to proceed?'));
  const choice = value => select(feedback, `input[type="radio"][value="${value}"]`);
  assert.deepEqual(await evaluate(`[...${feedback}.querySelectorAll('input[type="radio"]')].map(input => input.value)`), ['A', 'B', 'C']);
  assert.equal(await evaluate(`${feedback}.querySelectorAll('input[type="radio"]:checked').length`), 0);
  assert.deepEqual(await evaluate(`[...${feedback}.querySelectorAll('input[type="radio"]')].map(input => {
    const label = document.getElementById(input.getAttribute('aria-labelledby'));
    return [label.querySelector('.astryx-badge').textContent.trim(), label.textContent.trim().slice(1).trim()];
  })`), [
    ['A', 'Yes'],
    ['B', 'Yes, and don’t ask again for `git add` commands'],
    ['C', 'No, and tell me what to do differently'],
  ], 'Feedback exposes the pinned lettered choice text through associated radio labels');
  await click(choice('B'));
  await waitFor(`${choice('B')}.checked`);
  await click(choice('A'));
  await waitFor(`${choice('A')}.checked`);
  await click(choice('C'));
  await waitFor(`${choice('C')}.checked && !${choice('A')}.checked && !${choice('B')}.checked && ${feedback}.querySelector('.astryx-badge[data-variant="info"]')?.textContent.trim() === 'C'`);
  assert.equal(await evaluate(`${feedback}.querySelectorAll('input[type="radio"]:checked').length`), 1);
  assert.equal(await evaluate(`${feedback}.querySelectorAll('.astryx-badge[data-variant="info"]').length`), 1,
    'Feedback selection is exclusive in both input state and letter highlight');
  await click(toggle(feedback));
  await waitFor(`${region(toggle(feedback))}.inert`);
  await click(toggle(feedback));
  await waitFor(`!${region(toggle(feedback))}.inert && ${choice('C')}.checked`);

  const showcase = byId('chat-drawer-showcase');
  const showcaseRegion = region(toggle(showcase));
  assert.deepEqual(await evaluate(removableFiles(showcaseRegion)), fileNames.slice(0, 4),
    'Showcase starts with the four pinned file tokens');
  const attach = select(showcase, 'button[aria-label="Attach"]');
  assert.ok(await evaluate(`!${showcaseRegion}.contains(${attach})`), 'Attach is a header action outside drawer content');
  const removeSpec = select(showcaseRegion, 'button[aria-label="Remove design-spec.pdf"]');
  await click(removeSpec);
  await waitFor(`!${removeSpec}`);
  await click(toggle(showcase));
  await waitFor(`${showcaseRegion}.inert`);
  assert.equal(await evaluate(`${select(showcase, '.astryx-chat-composer-drawer__summary .astryx-badge')}.textContent.trim()`), '3');
  await evaluate(`${attach}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${attach}`), 'Header action remains focusable while collapsed');
  await click(attach);
  await waitFor(`${showcaseRegion}.inert && ${removeSpec}`);
  assert.equal(await evaluate(`${select(showcase, '.astryx-chat-composer-drawer__summary .astryx-badge')}.textContent.trim()`), '4');
  await click(toggle(showcase));
  await waitFor(`!${showcaseRegion}.inert`);
  assert.deepEqual((await evaluate(removableFiles(showcaseRegion))).sort(), fileNames.slice(0, 4).sort(),
    'Reopening reveals the restored file and preserves every other token');

  const progress = byId('chat-drawer-progress');
  const progressToggle = toggle(progress);
  const progressRegion = region(progressToggle);
  const meter = select(progress, '[role="progressbar"]');
  const header = `${meter}.closest('.astryx-chat-composer__row')`;
  await waitFor(`${progressToggle}?.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(removableFiles(progressRegion)), fileNames.slice(0, 3),
    'With Progress starts expanded with the three pinned attachment tokens');
  assert.equal(await evaluate(`${progressToggle}.getAttribute('aria-label')`), 'Collapse Attachments');
  assert.equal(await evaluate(`${select(progress, '.astryx-chat-composer-drawer__summary .astryx-badge')}.textContent.trim()`), '3');

  const assertHeaderBudget = async state => {
    assert.equal(await evaluate(`${progress}.querySelectorAll('[role="progressbar"]').length`), 1);
    assert.deepEqual(await evaluate(`['aria-valuemin', 'aria-valuenow', 'aria-valuemax', 'aria-valuetext'].map(name => ${meter}.getAttribute(name))`),
      ['0', '42', '100', '42%'], `${state}: context budget is 42 of 100, not attachment count`);
    assert.equal(await evaluate(`document.getElementById(${meter}.getAttribute('aria-labelledby')).textContent`), 'Context usage');
    assert.ok(await evaluate(`Boolean(${header}) && !${progressRegion}.contains(${meter}) && !${meter}.closest('[inert]')`),
      `${state}: budget belongs to the composer header, outside inert drawer content`);
    assert.ok(await evaluate(`${meter}.getBoundingClientRect().width > 0 && ${meter}.getBoundingClientRect().height > 0`),
      `${state}: budget retains layout (behavioral check, not visual parity)`);
    for (const label of ['Mention', 'Attach']) {
      const action = select(header, `button[aria-label="${label}"]`);
      assert.ok(await evaluate(`Boolean(${action}) && !${progressRegion}.contains(${action})`),
        `${state}: ${label} shares the budget header outside the drawer`);
      await evaluate(`${action}.focus()`);
      assert.ok(await evaluate(`document.activeElement === ${action}`), `${state}: ${label} remains focusable`);
      assert.ok(await axHas(label));
    }
    assert.ok(await axHas('Context usage'), `${state}: context usage remains in the accessibility tree`);
  };
  await assertHeaderBudget('expanded');
  await click(progressToggle);
  await waitFor(`${progressRegion}.inert`);
  await assertHeaderBudget('collapsed');
  await click(progressToggle);
  await waitFor(`!${progressRegion}.inert && ${progressToggle}.getAttribute('aria-expanded') === 'true'`);
  await assertHeaderBudget('reopened');
  assert.deepEqual(await evaluate(removableFiles(progressRegion)), fileNames.slice(0, 3),
    'With Progress preserves all attachments across collapse/reopen');

  assert.deepEqual(exceptions, []);
  console.log('ChatComposerDrawer: disclosure, inert content, controlled summary, and five showcase patterns passed');
});
