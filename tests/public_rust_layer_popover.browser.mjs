import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8292'});
  const dialog = `document.querySelector('dialog[aria-labelledby="transfer-project-title"]')`;
  const requiredTrigger = `document.getElementById('required-dialog-preview-trigger')`;
  await waitFor(`${requiredTrigger} && document.querySelector('#popover-examples [aria-label="Save search"]')`);
  await evaluate(`${requiredTrigger}.click()`);
  await waitFor(`${dialog}.matches(':modal')`);

  // Move the real mounted showcase nodes under the required Dialog to exercise
  // its local Escape handler as well as the shared document listener.
  await evaluate(`(() => {
    const explicitTrigger = document.querySelector('#popover-examples [aria-haspopup=dialog]');
    const explicit = document.getElementById(explicitTrigger.getAttribute('aria-controls'));
    const automatic = document.querySelector('#popover-examples .astryx-popover[aria-label="Save search"]');
    const anchor = document.getElementById(automatic.dataset.popoverAnchor);
    const automaticTrigger = anchor.querySelector('button');
    const outside = document.createElement('button');
    outside.textContent = 'Dialog action outside either popover';
    ${dialog}.append(outside, explicitTrigger, explicit, anchor, automatic);
    window.popoverTest = {explicitTrigger, explicit, automaticTrigger, automatic, outside};
  })()`);
  const {explicit, explicitTrigger, automatic, automaticTrigger, outside} = Object.fromEntries(
    ['explicit', 'explicitTrigger', 'automatic', 'automaticTrigger', 'outside']
      .map(key => [key, `popoverTest.${key}`]),
  );
  const isOpen = panel => `${panel}.matches(':popover-open')`;
  const afterRender = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const keydown = (target, extra = '') => evaluate(`(() => {
    const event = new KeyboardEvent('keydown', {key: 'Escape', bubbles: true, cancelable: true, ${extra}});
    ${target}.dispatchEvent(event);
    return event.defaultPrevented;
  })()`);
  const trustedEscape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    }
  };

  await evaluate(`${automaticTrigger}.focus(); ${automaticTrigger}.click()`);
  const input = `${automatic}.querySelector('input')`;
  await waitFor(`${isOpen(automatic)} && document.activeElement === ${input}`);
  assert.equal(await keydown(input, 'isComposing: true'), true, 'IME Escape is claimed');
  assert.equal(await keydown(input, 'keyCode: 229'), true, 'legacy IME Escape is claimed');
  await afterRender();
  assert.equal(await evaluate(isOpen(automatic)), true, 'IME does not dismiss the Popover');
  await evaluate(`${input}.addEventListener('keydown', event => event.preventDefault(), {once: true})`);
  assert.equal(await keydown(input), true);
  await afterRender();
  assert.equal(await evaluate(isOpen(automatic)), true, 'content can veto Escape');
  await evaluate(`${outside}.focus()`);
  await trustedEscape();
  await afterRender();
  assert.equal(await evaluate(isOpen(automatic)), true, 'Escape on another Dialog control is not eligible');
  await evaluate(`${input}.focus()`);
  await trustedEscape();
  await waitFor(`!${isOpen(automatic)} && document.activeElement === ${automaticTrigger}`);
  assert.equal(await evaluate(`${dialog}.matches(':modal')`), true, 'the nested Popover gets the first eligible Escape');
  await trustedEscape();
  assert.equal(await evaluate(`${dialog}.matches(':modal')`), true, 'the required Dialog still blocks Escape after Popover closes');

  await evaluate(`${explicitTrigger}.click()`);
  await waitFor(isOpen(explicit));
  // Keep the first peer open during the second trigger's click, then restore
  // light dismissal without changing the first peer's registration order.
  await evaluate(`${explicit}.dataset.popoverLightDismiss = 'false'; ${automaticTrigger}.click()`);
  await waitFor(isOpen(automatic));
  await evaluate(`${explicit}.dataset.popoverLightDismiss = 'true'`);
  await evaluate(`${outside}.addEventListener('click', event => event.preventDefault(), {once: true}); ${outside}.click()`);
  await afterRender();
  assert.equal(await evaluate(`${isOpen(explicit)} && ${isOpen(automatic)}`), true, 'outside click veto keeps both peers open');
  await evaluate(`${outside}.click()`);
  await waitFor(`!${isOpen(automatic)}`);
  assert.equal(await evaluate(isOpen(explicit)), true, 'only the topmost peer receives the outside click');
  await evaluate(`${outside}.click()`);
  await waitFor(`!${isOpen(explicit)}`);
  assert.equal(await evaluate(`${dialog}.matches(':modal')`), true);
  assert.deepEqual(exceptions, []);
});
