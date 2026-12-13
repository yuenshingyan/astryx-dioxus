import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const setPreference = value => send('Emulation.setEmulatedMedia', {
    features: [{name:'prefers-color-scheme', value}],
  });
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await setPreference('light');
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8238'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const scope = (example, name) => `#theme-${example} [data-astryx-theme="${name}"]`;
  const style = (selector, property) => `getComputedStyle(${query(selector)}).${property}`;
  const attr = (selector, name) => `${query(selector)}.getAttribute(${JSON.stringify(name)})`;
  const warm = `${scope('distinct', 'warm-docs')} .astryx-card`;
  const forest = `${scope('distinct', 'forest-docs')} .astryx-card`;
  const chartFill = '#theme-token-values svg rect';
  const benchmarkFill = `${chartFill}:nth-child(2)`;
  const nestedMode = '#theme-system-in-dark';
  await waitFor(query(chartFill));
  const rootMode = await evaluate(attr('html', 'data-theme'));
  const rootName = await evaluate(attr('html', 'data-astryx-theme'));
  await evaluate(`document.documentElement.style.colorScheme = 'light dark'`);

  const apply = scope('apply', 'forest-static-docs');
  assert.equal(await evaluate(style(`${apply} .astryx-card`, 'color')), 'rgb(5, 46, 22)');
  assert.equal(await evaluate(style(apply, 'display')), 'contents');
  assert.equal(await evaluate(attr(apply, 'style')), null);
  assert.equal(await evaluate(attr(apply, 'data-theme')), null);
  assert.equal(await evaluate(style(`${scope('nested', 'warm-docs')} > .astryx-card`, 'color')), 'rgb(59, 47, 21)');
  assert.equal(await evaluate(style(`${scope('nested', 'forest-docs')} > .astryx-card`, 'color')), 'rgb(5, 46, 22)');
  assert.equal(await evaluate(`${query('#theme-name-value')}.textContent`), 'harbor');

  const ocean = `${scope('ocean', 'ocean')} > div`;
  assert.equal(await evaluate(style(ocean, 'backgroundColor')), 'rgb(240, 248, 255)');
  assert.equal(await evaluate(style(ocean, 'borderTopLeftRadius')), '16px');
  assert.equal(await evaluate(attr(chartFill, 'fill')), '#0171E3');
  assert.equal(await evaluate(attr(benchmarkFill, 'fill')), '#8494A3');
  assert.equal(await evaluate(attr('#theme-token-values svg text', 'fill')), '#0A1317');
  assert.equal(await evaluate(attr('#theme-token-values svg', 'aria-label')), 'Themed bar chart');

  assert.equal(await evaluate(style(warm, 'color')), 'rgb(59, 47, 21)');
  assert.equal(await evaluate(style(forest, 'color')), 'rgb(5, 46, 22)');
  assert.equal(await evaluate(style(warm, 'borderTopLeftRadius')), '20px');
  assert.equal(await evaluate(style(forest, 'borderTopLeftRadius')), '8px');
  const buttonLabels = selector => `Array.from(${query(selector)}.querySelectorAll('button'), button => button.textContent)`;
  assert.deepEqual(await evaluate(buttonLabels(warm)), await evaluate(buttonLabels(forest)));
  assert.equal(await evaluate(style(nestedMode, 'colorScheme')), 'light dark');
  await evaluate(`${query('#theme-distinct > button')}.click()`);
  await waitFor(`${style(warm, 'color')} === 'rgb(254, 243, 199)' && ${style(forest, 'color')} === 'rgb(220, 252, 231)'`);

  const switcher = '#theme-switcher .astryx-theme';
  const switcherCard = `${switcher} .astryx-card`;
  assert.equal(await evaluate(attr(switcher, 'data-astryx-theme')), 'warm-docs');
  assert.equal(await evaluate(style(switcherCard, 'color')), 'rgb(59, 47, 21)');
  await evaluate(`{
    const select = ${query('#theme-switcher select')};
    select.value = 'Forest';
    select.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  await waitFor(`${attr(switcher, 'data-astryx-theme')} === 'forest-docs' && ${style(switcherCard, 'color')} === 'rgb(5, 46, 22)'`);

  // System follows preference when the page supports both, and a host's forced
  // scheme otherwise. The nested System under a forced Theme starts afresh.
  await evaluate(`document.documentElement.style.colorScheme = 'dark'`);
  await waitFor(`${attr(benchmarkFill, 'fill')} === '#8C939B'`);
  assert.equal(await evaluate(`${query('#theme-chart-mode')}.textContent`), 'ocean · dark');
  assert.equal(await evaluate(attr('#theme-token-values svg text', 'fill')), '#FFFFFF');
  assert.equal(await evaluate(style(ocean, 'backgroundColor')), 'rgb(10, 22, 40)');
  assert.equal(await evaluate(style(ocean, 'borderTopLeftRadius')), '16px');
  assert.equal(await evaluate(style(nestedMode, 'color')), 'rgb(10, 19, 23)');
  await evaluate(`document.documentElement.style.colorScheme = 'light'`);
  await waitFor(`${attr(benchmarkFill, 'fill')} === '#8494A3'`);
  await setPreference('dark');
  await waitFor(`${style(nestedMode, 'color')} === 'rgb(223, 226, 229)'`);
  assert.equal(await evaluate(attr(benchmarkFill, 'fill')), '#8494A3');
  await evaluate(`document.documentElement.style.colorScheme = 'light dark'`);
  await waitFor(`${attr(benchmarkFill, 'fill')} === '#8C939B'`);
  assert.equal(await evaluate(attr('html', 'data-theme')), rootMode);
  assert.equal(await evaluate(attr('html', 'data-astryx-theme')), rootName);
  assert.deepEqual(exceptions, []);
  console.log('Theme: static and runtime scopes, switcher, inherited schemes, and hook examples passed');
});
