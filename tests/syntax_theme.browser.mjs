import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8192'});
  const roots = '#syntax-theme-presets [data-astryx-syntax-theme]';
  const presetBlocks = `${roots} .astryx-code-block`;
  await waitFor(`document.querySelectorAll('${presetBlocks}').length === 3`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${presetBlocks}'), node => [
    node.closest('[data-astryx-syntax-theme]').dataset.astryxSyntaxTheme,
    getComputedStyle(node).backgroundColor,
    getComputedStyle(node).getPropertyValue('--color-syntax-keyword').trim(),
  ])`), [
    ['one-dark-pro', 'rgb(40, 44, 52)', '#c678dd'],
    ['dracula', 'rgb(40, 42, 54)', '#ff79c6'],
    ['github-light', 'rgb(255, 255, 255)', '#cf222e'],
  ]);

  const svg = `document.querySelector('#syntax-theme-examples svg[role="img"][aria-label="Keyword color"] text')`;
  assert.deepEqual(await evaluate(`[${svg}.textContent, ${svg}.getAttribute('fill'), getComputedStyle(${svg}).fill]`), [
    'const', '#cf222e', 'rgb(207, 34, 46)',
  ]);

  const paints = `['default', 'region', 'single', 'region-sibling', 'default-sibling'].map(scope => {
    const block = document.querySelector('#syntax-' + scope + ' .astryx-code-block');
    const keyword = block.querySelector('[data-syntax-token="keyword"]');
    return [getComputedStyle(block).backgroundColor, getComputedStyle(keyword).color];
  })`;
  const light = ['rgb(255, 255, 255)', 'rgb(0, 100, 224)'];
  const dark = ['rgb(230, 237, 243)', 'rgb(38, 148, 254)'];
  const region = ['rgb(40, 42, 54)', 'rgb(255, 121, 198)'];
  const single = ['rgb(46, 52, 64)', 'rgb(129, 161, 193)'];
  assert.deepEqual(await evaluate(paints), [light, region, single, region, light]);
  await evaluate(`document.querySelector('#syntax-theme-scopes > button').click()`);
  await waitFor(`document.querySelector('#syntax-theme-scopes .astryx-theme').dataset.theme === 'dark'`);
  assert.deepEqual(await evaluate(paints), [dark, region, single, region, dark]);
  assert.deepEqual(exceptions, []);
  console.log('SyntaxTheme: preset paint, hook SVG, and scope precedence across schemes passed');
});
