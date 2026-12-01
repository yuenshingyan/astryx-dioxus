import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8214'});
  const buttons = id => `Array.from(document.querySelectorAll('#${id} .astryx-collapsible-trigger'))`;
  const single = buttons('single-accordion');
  const multiple = buttons('multiple-accordion');
  const states = selector => `${selector}.map(button => button.getAttribute('aria-expanded')).join(',')`;
  await waitFor(`${states(single)} === 'true,false,false'`);
  assert.equal(await evaluate(states(multiple)), 'true,false,false');
  await evaluate(`${single}[1].focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${states(single)} === 'false,true,false'`);
  assert.ok(await evaluate(`document.activeElement === ${single}[1]`));
  await evaluate(`${single}[1].click(); ${multiple}[1].click()`);
  await waitFor(`${states(single)} === 'false,false,false' && ${states(multiple)} === 'true,true,false'`);
  assert.deepEqual(await evaluate(`${single}.slice(0, 2).map(button => getComputedStyle(button.parentElement).borderBlockStartWidth)`), ['0px', '1px']);
  assert.ok(await evaluate(`${multiple}.every(button => button.parentElement.parentElement.id === 'multiple-accordion')`));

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
  const rowPadding = trigger => `parseFloat(getComputedStyle(${trigger}).paddingBlockStart)`;
  const [compact, balanced, spacious] = await evaluate(`[${samples.map(sample => rowPadding(`${sample}[0]`)).join(',')}]`);
  assert.ok(0 < compact && compact < balanced && balanced < spacious);
  assert.equal(await evaluate(rowPadding(`${single}[0]`)), balanced);
  assert.equal(await evaluate(rowPadding(`${multiple}[0]`)), 0);
  await evaluate(`${samples[0]}[2].click()`);
  await waitFor(`${states(samples[0])} === 'false,false,true'`);
  assert.equal(await evaluate(states(samples[1])), 'true,false,false');
  assert.equal(await evaluate(states(samples[2])), 'true,false,false');

  const controlled = buttons('collapsible-group-controlled');
  const apply = `document.querySelector('#collapsible-group-controlled > button')`;
  assert.ok(await evaluate(`!${controlled}[0].closest('.astryx-collapsible-group') && ${apply}.disabled`));
  assert.equal(await evaluate(rowPadding(`${controlled}[0]`)), compact);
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
