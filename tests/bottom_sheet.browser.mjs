import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8253'});
  await send('Emulation.setDeviceMetricsOverride', {width: 720, height: 800, deviceScaleFactor: 1, mobile: false});
  const root = "document.getElementById('bottom-sheet-examples')";
  const trigger = "document.getElementById('bottom-sheet-trigger')";
  const panel = `${root}.querySelector('dialog:modal')`;
  const sheet = label => `${root}.querySelector(${JSON.stringify(`dialog[aria-label="${label}"]`)})`;
  const button = (label, scope = root) => `[...${scope}.querySelectorAll('button')].find(node => node.textContent.trim() === ${JSON.stringify(label)})`;
  const click = (label, scope) => evaluate(`${button(label, scope)}.click()`);
  const key = async (name, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key: name, code: name, windowsVirtualKeyCode, modifiers});
  };
  const escape = () => key('Escape', 27);
  const pressAt = async (x, y) => {
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${panel}?.contains(document.activeElement) && ${panel}.firstElementChild.getAnimations().length === 0`);
  assert.equal(await evaluate("getComputedStyle(document.body).overflowY"), 'hidden');
  assert.ok(await evaluate(`(() => { const rect = ${panel}.firstElementChild.getBoundingClientRect(); return rect.left === 0 && rect.right === innerWidth && Math.abs(rect.bottom - innerHeight) < 1 && rect.height <= innerHeight * .62 + 1; })()`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Filters'));
  const first = `${panel}.querySelector('input[type=checkbox]')`;
  await evaluate(`${first}.click()`);
  await waitFor(`${first}.checked`);
  await escape();
  const closed = `!${panel} && document.activeElement === ${trigger}`;
  await waitFor(closed);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${panel} && ${first}.checked`);
  await evaluate(`Array.from(${panel}.querySelectorAll('button')).find(button => button.textContent.trim() === 'Apply').click()`);
  await waitFor(closed);
  const nearby = sheet('Nearby places');
  const nearbyBody = `${nearby}.querySelector('[role=region]')`;
  await click('Open tall list');
  await waitFor(`${nearby}.matches(':modal') && ${nearbyBody}.tabIndex === 0`);
  await evaluate(`${nearby}.firstElementChild.focus()`);
  await key('Tab', 9);
  await waitFor(`document.activeElement === ${button('Done', nearby)}`);
  await key('Tab', 9, 8);
  assert.equal(await evaluate(`document.activeElement === ${nearbyBody}`), false);
  await escape();
  await waitFor(`!${nearby}.open`);

  const peek = sheet('Directions to the Ferry Building');
  const surface = `${peek}.firstElementChild`;
  const height = `innerHeight - ${surface}.getBoundingClientRect().top`;
  const grip = `${surface}.firstElementChild.getBoundingClientRect()`;
  const drag = async delta => {
    const {x, y} = await evaluate(`({x: innerWidth / 2, y: ${grip}.top + ${grip}.height / 2})`);
    const mouse = (type, at, button, buttons) => send('Input.dispatchMouseEvent', {type, x, y: at, button, buttons, clickCount: 1});
    await mouse('mousePressed', y, 'left', 1);
    // Identify the held button as well as its mask so CDP retains native capture.
    await mouse('mouseMoved', y + delta, 'left', 1);
    // Exercise nearest-detent settling rather than flinging to the adjacent stop.
    await new Promise(resolve => setTimeout(resolve, 120));
    await mouse('mouseReleased', y + delta, 'left', 0);
  };
  await click('Show directions');
  await waitFor(`${peek}.matches(':modal') && Math.abs(${height} - innerHeight * .92) < 1`);
  await drag(336);
  await waitFor(`Math.abs(${height} - innerHeight * .5) < 1 && ${surface}.offsetHeight === 400`);
  await drag(304);
  await waitFor(`Math.abs(${height} - 96) < 1 && ${surface}.offsetHeight > 700`);
  assert.equal(await evaluate(`Number(getComputedStyle(${peek}, '::backdrop').opacity).toFixed(1)`), '0.3');
  await drag(-304);
  await waitFor(`Math.abs(${height} - innerHeight * .5) < 1`);
  await escape();
  await waitFor(`!${peek}.open`);

  const comment = sheet('Write a comment');
  await click('Write a comment');
  await waitFor(`${comment}.matches(':modal') && ${comment}.firstElementChild.getAnimations().length === 0`);
  await pressAt(30, 15);
  assert.equal(await evaluate(`${comment}.matches(':modal')`), true);
  assert.equal(await evaluate(`${comment}.querySelector('[role=region]').tabIndex`), 0);
  await escape();
  await waitFor(`!${comment}.open`);

  const list = sheet('Orders');
  const order = sheet('Order 1042');
  const edit = sheet('Edit order');
  await evaluate(`${button('Deep link to order edit')}.focus(); ${button('Deep link to order edit')}.click()`);
  await waitFor(`[${list},${order},${edit}].every(node => node.matches(':modal'))`);
  assert.deepEqual(await evaluate(`[${list},${order},${edit}].map(node => node.dataset.sheetDepth)`), ['2', '1', '0']);
  assert.equal(await evaluate(`${root}.querySelectorAll('[data-sheet-dimmer]').length`), 1);
  assert.ok(await evaluate(`${edit}.contains(document.activeElement)`));
  await click('Save and close all', edit);
  await waitFor(`!${panel} && document.activeElement === ${button('Deep link to order edit')}`);

  const saved = sheet('Saved places');
  const detail = sheet('Ferry Building details');
  await click('Open saved places');
  await waitFor(`${saved}.matches(':modal')`);
  await click('Ferry Building details', saved);
  await waitFor(`${detail}.matches(':modal')`);
  await click('Close list', detail);
  await waitFor(`!${saved}.open && !${detail}.open`);
  await click('Open saved places');
  await waitFor(`${detail}.matches(':modal') && ${detail}.contains(document.activeElement)`);
  await escape();
  await waitFor(`!${detail}.open && document.activeElement === ${saved}.firstElementChild`);
  assert.deepEqual(await evaluate(`[${saved}.matches(':modal'), ${saved}.dataset.open, ${detail}.dataset.open]`),
    [true, 'true', 'false'], 'closing the child preserves the requested parent modal');
  await escape();
  await waitFor(`!${saved}.open`);

  const details = sheet('Place details');
  await click('Show place details');
  await waitFor(`${details}.matches(':popover-open')`);
  assert.equal(await evaluate("document.documentElement.hasAttribute('data-astryx-sheet-lock')"), false);
  await evaluate(`${button('Interact with page')}.focus(); ${button('Interact with page')}.click()`);
  await waitFor(`${root}.textContent.includes('Page interactions: 1')`);
  assert.equal(await evaluate(`${details}.matches(':popover-open')`), true);
  await click('Close details', details);
  await waitFor(`!${details}.matches(':popover-open') && document.activeElement === ${button('Interact with page')}`);

  assert.deepEqual(exceptions, []);
  console.log('BottomSheet: modal, detents, form policy, stacking, nested lifetime and nonmodal focus passed');
});
