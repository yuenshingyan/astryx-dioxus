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
  assert.ok(await evaluate(`!${toggle(attachments)} && !${attachments}.querySelector('[inert]')`));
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

  const feedback = byId('chat-drawer-feedback');
  assert.ok(await axHas('Do you want to proceed?'));
  const choice = value => select(feedback, `input[type="radio"][value="${value}"]`);
  await click(choice('A'));
  await waitFor(`${choice('A')}.checked`);
  await click(choice('C'));
  await waitFor(`${choice('C')}.checked && !${choice('A')}.checked && ${feedback}.querySelector('.astryx-badge[data-variant="info"]')?.textContent.trim() === 'C'`);
  await click(toggle(feedback));
  await waitFor(`${region(toggle(feedback))}.inert`);
  await click(toggle(feedback));
  await waitFor(`!${region(toggle(feedback))}.inert && ${choice('C')}.checked`);

  const showcase = byId('chat-drawer-showcase');
  const showcaseRegion = region(toggle(showcase));
  const removeSpec = select(showcaseRegion, 'button[aria-label="Remove design-spec.pdf"]');
  await click(removeSpec);
  await waitFor(`!${removeSpec}`);
  await click(toggle(showcase));
  await waitFor(`${showcaseRegion}.inert`);
  await click(select(showcase, 'button[aria-label="Attach"]'));
  await waitFor(`${showcaseRegion}.inert && ${removeSpec}`);
  assert.equal(await evaluate(`${select(showcase, '.astryx-chat-composer-drawer__summary .astryx-badge')}.textContent.trim()`), '4');

  const progress = byId('chat-drawer-progress');
  await click(toggle(progress));
  await waitFor(`${region(toggle(progress))}.inert`);
  const meter = select(progress, '[role="progressbar"]');
  assert.equal(await evaluate(`${meter}.getAttribute('aria-valuenow')`), '42');
  assert.ok(await evaluate(`${meter}.getBoundingClientRect().width > 0 && !${region(toggle(progress))}.contains(${meter})`));
  assert.ok(await axHas('Context usage'));

  assert.deepEqual(exceptions, []);
  console.log('ChatComposerDrawer: disclosure, inert content, controlled summary, and five showcase patterns passed');
});
