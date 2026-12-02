import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8214'});
  const buttons = id => `Array.from(document.querySelectorAll('#${id} .astryx-collapsible-trigger'))`;
  const single = buttons('single-accordion');
  const multiple = buttons('multiple-accordion');
  const states = selector => `${selector}.map(button => {
    const expanded = button.getAttribute('aria-expanded');
    const panel = document.getElementById(button.getAttribute('aria-controls'));
    return panel && (getComputedStyle(panel).display !== 'none') === (expanded === 'true')
      ? expanded : 'trigger/panel mismatch';
  }).join(',')`;
  const output = id => `document.getElementById('${id}').textContent`;
  const singleChange = output('group-disclosure-change');
  const multipleChange = output('multiple-group-change');
  await waitFor(`${states(single)} === 'true,false,false' && ${output('group-wrapper-mounts')} === 'true,false'`);
  assert.equal(await evaluate(states(multiple)), 'true,false,true');
  assert.deepEqual(await evaluate(`(() => {
    const wrapper = document.querySelector('[data-testid="divided-accordion"]');
    return [wrapper.tagName, wrapper.id, wrapper.dataset.density,
      wrapper.style.getPropertyValue('--fixture-group').trim(),
      getComputedStyle(wrapper).display, getComputedStyle(wrapper).flexDirection,
      ...Array.from(wrapper.children, row => row.classList.contains('astryx-collapsible'))];
  })()`), ['DIV', 'single-accordion', 'balanced', 'divided', 'flex', 'column', true, true, true]);
  assert.ok(await evaluate(`!document.querySelector('[data-testid="plain-accordion"], [style*="--fixture-group: plain"]')`));
  assert.ok(await evaluate(`${multiple}.every(button => button.parentElement.parentElement.id === 'multiple-accordion')`));
  await evaluate(`${single}[1].focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${states(single)} === 'false,true,false' && ${singleChange} === 'privacy'`);
  assert.ok(await evaluate(`document.activeElement === ${single}[1]`));
  assert.equal(await evaluate(output('grouped-standalone-disclosure-change')), 'false');
  await evaluate(`${single}[1].click(); ${multiple}[1].click()`);
  await waitFor(`${states(single)} === 'false,false,false' && ${singleChange} === 'cleared'`);
  await waitFor(`${states(multiple)} === 'true,true,true' && ${multipleChange} === 'features,integrations,pricing'`);
  await evaluate(`${multiple}[0].click()`);
  await waitFor(`${states(multiple)} === 'false,true,true' && ${multipleChange} === 'integrations,pricing'`);

  const cards = buttons('collapsible-group-cards');
  assert.equal(await evaluate(states(cards)), 'true,false,false');
  assert.ok(await evaluate(`${cards}.every(button => button.closest('.astryx-card') && !button.closest('.astryx-collapsible-group'))`));
  await evaluate(`${cards}[1].click()`);
  await waitFor(`${states(cards)} === 'false,true,false'`);
  await evaluate(`${cards}[1].click()`);
  await waitFor(`${states(cards)} === 'false,false,false'`);

  const densities = ['compact', 'balanced', 'spacious'];
  const densityButtons = density => `Array.from(document.querySelectorAll('#collapsible-group-densities .astryx-collapsible-group[data-density="${density}"] .astryx-collapsible-trigger'))`;
  const samples = densities.map(densityButtons);
  for (const sample of samples) {
    assert.equal(await evaluate(states(sample)), 'true,false,false');
  }
  // The pinned density declarations use spacing-1/2/3 (0.25/0.5/0.75 rem).
  // Content always has spacing-1 at block-start, even without group padding.
  const rem = await evaluate(`parseFloat(getComputedStyle(document.documentElement).fontSize)`);
  const assertChrome = async (selector, density, hasDividers) => {
    const actual = await evaluate(`${selector}.map(button => {
      const row = button.parentElement;
      const trigger = getComputedStyle(button);
      const panel = getComputedStyle(document.getElementById(button.getAttribute('aria-controls')));
      const chrome = getComputedStyle(row);
      const probe = document.createElement('span');
      probe.style.color = 'var(--color-border)';
      row.append(probe);
      const dividerColorMatches = chrome.borderBlockStartColor === getComputedStyle(probe).color;
      probe.remove();
      return {
        density: row.getAttribute('data-density'),
        padding: [trigger.paddingBlockStart, trigger.paddingBlockEnd, panel.paddingBlockStart, panel.paddingBlockEnd].map(parseFloat),
        line: parseFloat(chrome.borderBlockStartWidth),
        paintsDivider: chrome.borderBlockStartStyle === 'solid' && dividerColorMatches,
      };
    })`);
    assert.ok(actual.length > 0, `missing rows: ${selector}`);
    const padding = rem * ({compact: 0.25, balanced: 0.5, spacious: 0.75}[density] ?? 0);
    assert.deepEqual(actual, actual.map((_, index) => {
      const paintsDivider = hasDividers && index > 0;
      return {density, padding: [padding, padding, rem * 0.25, padding], line: paintsDivider ? 1 : 0, paintsDivider};
    }), selector);
  };
  for (const [index, sample] of samples.entries()) {
    await assertChrome(sample, densities[index], true);
  }
  await assertChrome(single, 'balanced', true);
  await assertChrome(multiple, null, false);
  await evaluate(`${samples[0]}[2].click()`);
  await waitFor(`${states(samples[0])} === 'false,false,true'`);
  assert.equal(await evaluate(states(samples[1])), 'true,false,false');
  assert.equal(await evaluate(states(samples[2])), 'true,false,false');

  const controlled = buttons('collapsible-group-controlled');
  const apply = `document.querySelector('#collapsible-group-controlled > button')`;
  assert.ok(await evaluate(`!${controlled}[0].closest('.astryx-collapsible-group') && ${apply}.disabled`));
  await assertChrome(controlled, 'compact', false);
  await evaluate(`${controlled}[0].click()`);
  await waitFor(`!${apply}.disabled`);
  assert.equal(await evaluate(states(controlled)), 'false');
  await evaluate(`${apply}.click()`);
  await waitFor(`${states(controlled)} === 'true' && ${apply}.disabled`);
  await evaluate(`${controlled}[0].click()`);
  await waitFor(`!${apply}.disabled`);
  assert.equal(await evaluate(states(controlled)), 'true');
  await evaluate(`${apply}.click()`);
  await waitFor(`${states(controlled)} === 'false' && ${apply}.disabled`);

  assert.deepEqual(exceptions, []);
  console.log('CollapsibleGroup: selection ownership, keyboard focus, wrapper and density layout, and catalog arrangements passed');
});
