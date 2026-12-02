import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8237'});
  const preview = `document.querySelector('#translator-render-output')`;
  const render = `${preview}?.textContent`;
  const stable = `${preview}?.getAttribute('data-translator-stable')`;
  const fallback = `document.querySelector('#translator-fallback-output')?.textContent`;
  const effect = `document.querySelector('#translator-effect-output')?.textContent`;
  const status = `document.querySelector('#translator-announcement')`;
  const announce = `document.querySelector('#translator-announce-page')`;
  const section = `document.querySelector('#use-translator-examples')`;
  const toggle = `document.querySelector('#use-translator-examples > button')`;
  const number = (locale, value) => `new Intl.NumberFormat('${locale}').format(${value})`;
  const date = (locale) => `new Intl.DateTimeFormat('${locale}', {
    year: 'numeric', month: 'long', day: 'numeric',
  }).format(new Date(1747828800000))`;

  // The provider example marks a mounted showcase, even if this fixture is not registered.
  await waitFor(`Boolean(${section} || document.querySelector('#internationalization-examples'))`);
  assert.equal(await evaluate(`Boolean(${section})`), true,
    'Showcase mounted without UseTranslatorExamples; register it in examples/showcase.rs');

  await waitFor(`Boolean(${effect})`);
  assert.equal(await evaluate(effect), 'Page 1,234');
  assert.equal(await evaluate(stable), 'true');
  assert.equal(await evaluate(render), await evaluate(`'Avery · ' + ${number('en-US', 1234.5)} + ' · ' + ${date('en-US')} + ' · 0 results'`));
  assert.equal(await evaluate(fallback), '1,234 more');
  assert.equal(await evaluate(`${status}.getAttribute('role')`), 'status');
  await evaluate(`${announce}.click()`);
  await waitFor(`${status}.textContent === 'Page 1,234'`);

  await evaluate(`${toggle}.click()`);
  const expected = await evaluate(`'Page actuelle : ' + ${number('fr-FR', 1234)}`);
  await waitFor(`${effect} === ${JSON.stringify(expected)}`);
  assert.equal(await evaluate(stable), 'true', 'Locale switching must not change the translator handle');
  assert.equal(await evaluate(render), await evaluate(`'Avery : ' + ${number('fr-FR', 1234.5)} + ' le ' + ${date('fr-FR')} + ' · 0 résultat'`));
  assert.equal(await evaluate(fallback), await evaluate(`${number('fr-FR', 1234)} + ' more'`));
  assert.equal(await evaluate(`${status}.textContent`), 'Page 1,234');
  await evaluate(`${announce}.click()`);
  await waitFor(`${status}.textContent === ${JSON.stringify(expected)}`);
  assert.deepEqual(exceptions, []);
});
