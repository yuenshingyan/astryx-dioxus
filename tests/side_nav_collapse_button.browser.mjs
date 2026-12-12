import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8152'});
  const button = `document.getElementById('collapse-workspace')`;
  await waitFor(`${button}?.getAttribute('aria-label') === 'Collapse sidebar'`);
  const rail = `${button}.closest('nav')`;
  const action = (selector) => `${selector}.getAttribute('aria-label')`;
  const isCollapsed = (selector) => `${selector}.hasAttribute('data-collapsed')`;
  const width = () => evaluate(`${rail}.getBoundingClientRect().width`);
  const expandedWidth = await width();
  const assertOnlyManualToggle = async () => {
    assert.deepEqual(await evaluate(`Array.from(${rail}.querySelectorAll('button'), btn => btn.id)`),
      ['collapse-workspace'], 'has_button: false leaves only the manually placed footer control');
  };
  await assertOnlyManualToggle();
  const direction = () => evaluate(`(() => {
    const path = ${button}.querySelector('svg path');
    const matrix = path.getScreenCTM();
    const tip = path.getPointAtLength(path.getTotalLength() / 2).matrixTransform(matrix);
    const tail = path.getPointAtLength(0).matrixTransform(matrix);
    return tip.x < tail.x ? 'left' : 'right';
  })()`);
  assert.equal(await direction(), 'left', 'LTR collapse points left');
  const cancel = `document.getElementById('collapse-cancel')`;
  await evaluate(`${cancel}.click()`);
  await waitFor(`${cancel}.getAttribute('aria-pressed') === 'true'`);
  await evaluate(`${button}.click()`);
  assert.equal(await evaluate(isCollapsed(rail)), false, 'cancelled click must not collapse the rail');
  await evaluate(`${cancel}.click()`);
  await waitFor(`${cancel}.getAttribute('aria-pressed') === 'false'`);
  await evaluate(`${button}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${action(button)} === 'Expand sidebar' && ${isCollapsed(rail)}`);
  assert.ok(await width() < expandedWidth, 'keyboard activation collapses the actual rail');
  assert.deepEqual(await evaluate(`[
    ${rail}.querySelector('a[aria-current="page"]').getAttribute('aria-label'),
    ${rail}.querySelector('.astryx-side-nav-item__label') === null,
    ${rail}.querySelector('.astryx-side-nav-heading') === null,
  ]`), ['Home', true, true]);
  await assertOnlyManualToggle();
  assert.deepEqual(await evaluate(`(() => {
    const button = ${button};
    const mirror = button.querySelector('.astryx-side-nav-collapse-button__mirror');
    const chevron = getComputedStyle(mirror.firstElementChild);
    return [button === document.activeElement, getComputedStyle(mirror).transform,
      chevron.transform, chevron.transitionDuration,
      document.getElementById('collapse-basic').getAttribute('aria-label')];
  })()`), [true, 'none', 'matrix(-1, 0, 0, -1, 0, 0)', '0s', 'Collapse sidebar']);
  assert.equal(await direction(), 'right', 'LTR expand points right');
  await evaluate(`${button}.closest('nav').dir = 'rtl'`);
  assert.equal(await direction(), 'left', 'RTL expand points left');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Expand sidebar'));
  await evaluate(`${button}.click()`);
  await waitFor(`${action(button)} === 'Collapse sidebar' && !${isCollapsed(rail)}`);
  assert.equal(await width(), expandedWidth, 'expansion restores rail width');
  await assertOnlyManualToggle();
  assert.equal(await direction(), 'right', 'RTL collapse points right');

  const external = `document.getElementById('collapse-external')`;
  const legacy = `document.getElementById('collapse-legacy')`;
  const externalRail = `document.getElementById('collapse-external-rail')`;
  const builtIn = `${externalRail}.querySelector('button')`;
  await waitFor(`${legacy} != null && ${action(external)} === 'Collapse sidebar'`);
  assert.ok(await evaluate(`${external}.closest('nav') === null && ${legacy}.closest('nav') === null`),
    'controlled and legacy buttons are outside the SideNav context');
  assert.equal(await evaluate(action(builtIn)), 'Toggle project navigation');
  await evaluate(`${external}.click()`);
  await waitFor(`${isCollapsed(externalRail)} && ${action(external)} === 'Expand sidebar'`);
  await waitFor(`${isCollapsed(legacy)}`);
  await evaluate(`${legacy}.click()`);
  await waitFor(`!${isCollapsed(externalRail)} && ${action(external)} === 'Collapse sidebar'`);
  await evaluate(`${builtIn}.click()`);
  await waitFor(`${isCollapsed(externalRail)} && ${action(external)} === 'Expand sidebar'`);
  await evaluate(`${external}.click()`);
  await waitFor(`!${isCollapsed(externalRail)} && ${action(external)} === 'Collapse sidebar'`);
  assert.deepEqual(exceptions, []);
  console.log('SideNavCollapseButton: context, controlled and legacy toggles, rail geometry, cancellation, keyboard/focus, RTL, and reduced motion passed');
});
