import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const element = name => `document.getElementById('interactive-role-${name}')`;
const active = 'document.activeElement.id';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080';
  const {errorText} = await send('Page.navigate', {url});
  assert.equal(errorText, undefined, `Could not navigate to the showcase at ${url}`);
  try {
    await waitFor("document.getElementById('use-interactive-role-examples') !== null");
  } catch (cause) {
    throw new Error(
      `Missing useInteractiveRole example at ${url}. Mount use_interactive_role::UseInteractiveRoleHookUsage in examples/showcase.rs.`,
      {cause},
    );
  }

  const link = element('link');
  const trigger = element('trigger');
  const inert = element('inert');
  const output = element('actions');
  await waitFor(`${trigger}?.getAttribute('aria-expanded') === 'false'`);

  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const enter = () => press('Enter', 'Enter', 13, '\r');
  const tab = () => press('Tab', 'Tab', 9);

  assert.deepEqual(await evaluate(`[
    ${link}.tagName, ${element('action')}.tagName, ${trigger}.tagName,
    ${inert}.tagName, ${inert}.tabIndex, ${trigger}.getAttribute('aria-haspopup'),
  ]`), ['A', 'BUTTON', 'BUTTON', 'SPAN', -1, 'dialog']);
  await evaluate(`${link}.focus()`);
  assert.equal(await evaluate(active), 'interactive-role-link');
  await tab();
  assert.equal(await evaluate(active), 'interactive-role-action');
  await enter();
  await waitFor(`${output}.textContent === 'Actions: 1'`);
  await tab();
  assert.equal(await evaluate(active), 'interactive-role-trigger');
  await evaluate(`${inert}.focus()`);
  assert.equal(await evaluate(active), 'interactive-role-trigger', 'plain content cannot take focus');
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  await enter();
  await waitFor(`${trigger}.getAttribute('aria-expanded') === 'true' && ${panel}.matches(':popover-open')`);
  assert.match(await evaluate(`${panel}.textContent`), /Opened through the tile's context role/);
  await press('Escape', 'Escape', 27);
  await waitFor(`${trigger}.getAttribute('aria-expanded') === 'false' && !${panel}.matches(':popover-open')`);

  const initialUrl = await evaluate('location.href');
  const destination = await evaluate(`${link}.href`);
  assert.equal(destination, new URL('#interactive-role-details', initialUrl).href);
  assert.notEqual(initialUrl, destination, 'the fixture starts before following the link');
  const {x, y, hitsLink} = await evaluate(`(async () => {
    ${link}.scrollIntoView({block: 'center', behavior: 'instant'});
    await new Promise(requestAnimationFrame);
    const {left, top, width, height} = ${link}.getBoundingClientRect();
    const x = left + width / 2;
    const y = top + height / 2;
    return {x, y, hitsLink: ${link}.contains(document.elementFromPoint(x, y))};
  })()`);
  assert.ok(hitsLink, 'the middle-click coordinates hit the anchor');
  const {targetInfos} = await send('Target.getTargets');
  const seen = new Set(targetInfos.map(info => info.targetId));
  let openedTab;
  try {
    const click = {x, y, button: 'middle', clickCount: 1};
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', buttons: 4, ...click});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', buttons: 0, ...click});
    for (let i = 0; i < 100 && !openedTab; i++) {
      const {targetInfos: targets} = await send('Target.getTargets');
      openedTab = targets.find(info => info.type === 'page' && !seen.has(info.targetId) && info.url === destination);
      if (!openedTab) await new Promise(resolve => setTimeout(resolve, 50));
    }
    assert.ok(openedTab, 'middle click opens the native link in another tab');
    assert.equal(await evaluate('location.href'), initialUrl, 'middle click does not navigate the opener');
  } finally {
    if (openedTab) await send('Target.closeTarget', {targetId: openedTab.targetId});
  }

  await send('Page.bringToFront');
  await evaluate(`${link}.focus()`);
  await enter();
  await waitFor(`location.href === ${JSON.stringify(destination)}`);
  assert.deepEqual(exceptions, []);
});
