import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral color-resolution checks, not a screenshot/appearance comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8192'});
  await waitFor(`document.querySelectorAll('#syntax-custom-tokens [data-custom-syntax-role]').length === 28`);
  const roles = ['keyword', 'string', 'comment', 'number', 'function', 'type', 'variable',
    'operator', 'constant', 'tag', 'attribute', 'property', 'punctuation', 'background'];
  const read = `Array.from(document.querySelectorAll('#syntax-custom-tokens [data-custom-syntax-role]'), node => [
    node.closest('[data-astryx-syntax-theme]').dataset.astryxSyntaxTheme,
    node.dataset.customSyntaxRole, node.textContent, getComputedStyle(node).color,
  ])`;
  for (const isDark of [false, true, false]) {
    if (isDark !== await evaluate(`document.querySelector('#syntax-theme-scopes .astryx-theme').dataset.theme === 'dark'`)) {
      await evaluate(`document.querySelector('#syntax-theme-scopes > button').click()`);
    }
    await waitFor(`document.querySelector('#syntax-theme-scopes .astryx-theme').dataset.theme === '${isDark ? 'dark' : 'light'}'`);
    const expected = ['custom-fixed', 'custom-paired'].flatMap(name => roles.map((role, index) => [
      name, role, role, name === 'custom-paired' && isDark
        ? `rgb(${index + 101}, 40, 50)` : `rgb(${index + 1}, 20, 30)`,
    ]));
    assert.deepEqual(await evaluate(read), expected,
      `All fourteen supplied child roles inherit ${isDark ? 'dark' : 'light'} custom values; fixed values stay fixed`);
  }
  assert.deepEqual(exceptions, []);
  console.log('SyntaxTheme closure: every fixed/paired role inherits and resolves light → dark → light');
});
