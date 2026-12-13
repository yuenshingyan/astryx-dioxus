import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Color/inheritance contracts only: these assertions do not establish visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8238'});
  await waitFor(`document.querySelector('#theme-ocean button')`);
  // Custom properties are not exposed as indexed CSSStyleDeclaration members.
  const read = (selector, property) => evaluate(
    property.startsWith('--')
      ? `getComputedStyle(document.querySelector(${JSON.stringify(selector)})).getPropertyValue(${JSON.stringify(property)})`
      : `getComputedStyle(document.querySelector(${JSON.stringify(selector)}))[${JSON.stringify(property)}]`,
  );
  const apply = '#theme-apply [data-astryx-theme="forest-static-docs"]';
  const outer = '#theme-nested [data-astryx-theme="warm-docs"] > .astryx-card';
  const inner = '#theme-nested [data-astryx-theme="forest-docs"] > .astryx-card';
  const ocean = '#theme-ocean [data-astryx-theme="ocean"] > div';
  const warm = '#theme-distinct [data-astryx-theme="warm-docs"] > .astryx-card';
  const forest = '#theme-distinct [data-astryx-theme="forest-docs"] > .astryx-card';

  for (const mode of ['light', 'dark', 'light']) {
    await evaluate(`document.documentElement.style.colorScheme = ${JSON.stringify(mode)}`);
    const isDark = mode === 'dark';
    const warmText = isDark ? 'rgb(254, 243, 199)' : 'rgb(59, 47, 21)';
    const forestText = isDark ? 'rgb(220, 252, 231)' : 'rgb(5, 46, 22)';
    const accent = isDark ? 'rgb(72, 202, 228)' : 'rgb(0, 119, 182)';
    assert.equal(await read(ocean, 'backgroundColor'), isDark ? 'rgb(10, 22, 40)' : 'rgb(240, 248, 255)');
    assert.equal(await read(`${ocean} p`, 'color'), isDark ? 'rgb(255, 255, 255)' : 'rgb(10, 19, 23)');
    // Resolve the accent on a descendant without relying on a particular Button variant's paint.
    await evaluate(`document.querySelector('#theme-ocean p').style.outlineColor = 'var(--color-accent)'`);
    assert.equal(await read(`${ocean} p`, 'outlineColor'), accent);
    assert.equal(await read(ocean, 'borderTopLeftRadius'), '16px');

    // Card, text and action all inherit the static provider's declaration.
    for (const child of ['.astryx-card', 'h4', 'p', 'button']) {
      assert.equal((await read(`${apply} ${child}`, '--color-text-primary')).trim(),
        'light-dark(#052E16, #DCFCE7)');
    }
    assert.equal(await read(`${apply} .astryx-card`, 'color'), forestText);
    assert.equal(await read(outer, 'color'), warmText);
    assert.equal(await read(inner, 'color'), forestText);
    assert.equal(await read(`${outer} > p`, 'color'), warmText,
      'Nested Forest does not change its Warm sibling');
    assert.equal(await read(outer, 'borderTopLeftRadius'), '20px');
    assert.equal(await read(inner, 'borderTopLeftRadius'), '8px');

    // Distinct has an explicit local mode, independent of the page root.
    const current = await evaluate(`document.querySelector('#theme-distinct .astryx-theme').dataset.theme`);
    if (current !== mode) {
      await evaluate(`document.querySelector('#theme-distinct > button').click()`);
      await waitFor(`document.querySelector('#theme-distinct .astryx-theme').dataset.theme === '${mode}'`);
    }
    assert.equal(await read(warm, 'color'), warmText);
    assert.equal(await read(forest, 'color'), forestText);
    assert.equal(await read(warm, 'borderTopLeftRadius'), '20px');
    assert.equal(await read(forest, 'borderTopLeftRadius'), '8px');
    const content = selector => evaluate(`{
      const card = document.querySelector(${JSON.stringify(selector)}).cloneNode(true);
      card.querySelector('h4').remove(); // Only the provider label differs upstream, too.
      card.textContent.replace(/\\s+/g, ' ').trim();
    }`);
    assert.equal(await content(warm), await content(forest), 'Same badge, copy and action labels');
    const actions = selector => evaluate(`Array.from(document.querySelector(${JSON.stringify(selector)}).querySelectorAll('button'), node => [node.textContent, node.className, node.disabled])`);
    assert.deepEqual(await actions(warm), await actions(forest), 'Same action variants and states');
  }
  // Exercise the actual state handler in both directions, not just an attribute
  // mutation on the provider. Other providers must remain independent.
  const switcher = '#theme-switcher .astryx-theme';
  const switcherCard = `${switcher} > .astryx-card`;
  const originalRootName = await evaluate(`document.documentElement.getAttribute('data-astryx-theme')`);
  try {
    await evaluate(`document.documentElement.setAttribute('data-astryx-theme', 'outside-closure')`);
    for (const mode of ['light', 'dark', 'light']) {
      await evaluate(`document.documentElement.style.colorScheme = ${JSON.stringify(mode)}`);
      const isDark = mode === 'dark';
      await waitFor(`document.querySelector('#theme-chart-mode').textContent === 'ocean · ${mode}'`);
      for (const selection of ['Warm', 'Forest', 'Warm']) {
        await evaluate(`{
          const select = document.querySelector('#theme-switcher select');
          select.value = ${JSON.stringify(selection)};
          select.dispatchEvent(new Event('change', {bubbles: true}));
        }`);
        const name = selection === 'Warm' ? 'warm-docs' : 'forest-docs';
        await waitFor(`document.querySelector(${JSON.stringify(switcher)}).dataset.astryxTheme === '${name}'
          && document.querySelector('#theme-switcher h4').textContent === '${selection} preview'`);
        assert.equal(await evaluate(`document.querySelector('#theme-switcher select').value`), selection);
        const isWarm = selection === 'Warm';
        assert.equal(await read(switcherCard, 'color'), isWarm
          ? (isDark ? 'rgb(254, 243, 199)' : 'rgb(59, 47, 21)')
          : (isDark ? 'rgb(220, 252, 231)' : 'rgb(5, 46, 22)'));
        assert.equal(await read(switcherCard, 'borderTopLeftRadius'), isWarm ? '20px' : '8px');
        assert.equal(await evaluate(`document.querySelector('#theme-switcher button').textContent`), 'Save changes');
        assert.equal(await evaluate(`document.querySelector('#theme-name-value').textContent`), 'harbor',
          'Active theme readout uses its provider, not the root or selected sibling');
        const fills = await evaluate(`Array.from(document.querySelectorAll('#theme-token-values svg rect, #theme-token-values svg text'), node => node.getAttribute('fill'))`);
        assert.deepEqual(fills, ['#0171E3', isDark ? '#8C939B' : '#8494A3', '#0171E3', isDark ? '#FFFFFF' : '#0A1317'],
          'SVG receives concrete resolved values, independently of sibling selection');
      }
    }
  } finally {
    await evaluate(`{
      const name = ${JSON.stringify(originalRootName)};
      if (name === null) document.documentElement.removeAttribute('data-astryx-theme');
      else document.documentElement.setAttribute('data-astryx-theme', name);
    }`);
  }
  assert.deepEqual(exceptions, []);
  console.log('Theme closure: Ocean pairs, inheritance, Distinct children, reversible switcher, concrete SVG values, provider-name readout');
});
