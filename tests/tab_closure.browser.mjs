import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Requires a development showcase: the documented panel_id warning is debug-only.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.tabClosureWarnings = [];
    const originalWarn = console.warn;
    console.warn = function (...args) {
      window.tabClosureWarnings.push(args.map(String).join(' '));
      return originalWarn.apply(this, args);
    };
  `});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8226'});
  const root = `document.getElementById('tab-navigation-diagnostic')`;
  // Navigation completes before the WASM showcase mounts; keep polling until both exist.
  const tab = value => `${root}?.querySelector('[data-tab-value="${value}"]')`;
  await waitFor(`${tab('named')}?.getAttribute('aria-current') === 'true'`);
  assert.equal(await evaluate(`${root}.dataset.development`), 'true',
    'panel_id diagnostic coverage requires a development showcase build');
  await waitFor(`window.tabClosureWarnings.some(message => message.includes('Tab: panel_id does nothing'))`);
  const warningCount = () => evaluate(`window.tabClosureWarnings.filter(message =>
    message.includes('Tab: panel_id does nothing')).length`);
  assert.equal(await warningCount(), 1, 'navigation panel_id warns once on mount');
  assert.equal(await evaluate(`${tab('named')}.hasAttribute('aria-controls')`), false);
  assert.equal(await evaluate(`${tab('named')}.tagName`), 'BUTTON');
  assert.equal(await evaluate(`${tab('hidden')}.getAttribute('aria-label')`), 'Hidden action');
  assert.equal(await evaluate(`${tab('hidden')}.querySelector('.astryx-tab__label')`), null);
  await evaluate(`${tab('hidden')}.click()`);
  await waitFor(`${tab('hidden')}.getAttribute('aria-current') === 'true'`);
  assert.equal(await evaluate(`${tab('named')}.hasAttribute('aria-current')`), false);
  await evaluate(`${tab('named')}.click()`);
  await waitFor(`${tab('named')}.getAttribute('aria-current') === 'true'`);
  assert.equal(await warningCount(), 1, 'selection rerenders do not repeat the warning');
  assert.equal(await evaluate(`${tab('named')}.hasAttribute('aria-controls')`), false);

  assert.ok(await evaluate(`document.querySelectorAll('#tab-examples .astryx-tab__end').length >= 3`),
    'badge, status and decorative info examples are mounted');
  assert.deepEqual(await evaluate(`(() => {
    const interactive = 'button, a[href], input, select, textarea, [tabindex], [contenteditable="true"]';
    return [...document.querySelectorAll('#tab-examples .astryx-tab__end')]
      .filter(end => end.querySelector(interactive)).map(end => end.textContent);
  })()`), [], 'badge, status and info slots do not contain interactive controls');
  assert.deepEqual(exceptions, []);
  console.log('Tab closure: hidden accessible label, controlled selection, passive end slots and navigation panel_id warning passed');
});
