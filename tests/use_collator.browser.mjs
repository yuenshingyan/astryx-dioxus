import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/i18n/use_collator.js', import.meta.url));
const bridgeUrl = `data:text/javascript;base64,${bridge.toString('base64')}`;

await withTarget(async ({evaluate, exceptions}) => {
  const result = await evaluate(`(async () => {
    const {createCollator, compareWithCollator} = await import(${JSON.stringify(bridgeUrl)});
    const english = createCollator('en');
    const swedish = createCollator('sv-SE');
    const german = createCollator('de-DE');
    const order = (collator, values) => [...values].sort((a, b) => compareWithCollator(collator, a, b));
    const items = ['item10', 'item2'];
    const compare = (collator, left, right) => compareWithCollator(collator, left, right);
    const configured = createCollator('de-DE', true, 'base', true, 'upper', 'sort', 'lookup', 'phonebk');
    let invalidLocale;
    try { createCollator('not_a_locale'); } catch (error) { invalidLocale = error.name; }
    let invalidCollation;
    try { createCollator('en', undefined, undefined, undefined, undefined, undefined,
        undefined, 'invalid!'); } catch (error) { invalidCollation = error.name; }
    return {
      actualIntl: english instanceof Intl.Collator,
      defaultOrder: order(english, items),
      numericOrder: order(createCollator('en', true), items),
      localeExtension: order(createCollator('en-u-kn-true'), items),
      overridesExtension: order(createCollator('en-u-kn-true', false), items),
      swedish: order(swedish, ['z', 'ä']),
      german: order(german, ['z', 'ä']),
      base: compare(createCollator('en', undefined, 'base'), 'a', 'Ä'),
      accent: compare(createCollator('en', undefined, 'accent'), 'a', 'ä'),
      ignorePunctuation: compare(createCollator('en', undefined, undefined, true), 'a-b', 'ab'),
      keepPunctuation: compare(createCollator('en', undefined, undefined, false), 'a-b', 'ab') !== 0,
      upperFirst: order(createCollator('en', undefined, undefined, undefined, 'upper'), ['a', 'A']),
      lowerFirst: order(createCollator('en', undefined, undefined, undefined, 'lower'), ['A', 'a']),
      searchUsage: createCollator('en', undefined, undefined, undefined, undefined, 'search').resolvedOptions().usage,
      resolved: configured.resolvedOptions(),
      expected: new Intl.Collator('de-DE', {
        numeric: true, sensitivity: 'base', ignorePunctuation: true, caseFirst: 'upper',
        usage: 'sort', localeMatcher: 'lookup', collation: 'phonebk',
      }).resolvedOptions(),
      invalidLocale,
      invalidCollation,
    };
  })()`);
  const {resolved, expected, ...behavior} = result;
  assert.deepEqual(resolved, expected);
  assert.deepEqual(behavior, {
    actualIntl: true,
    defaultOrder: ['item10', 'item2'],
    numericOrder: ['item2', 'item10'],
    localeExtension: ['item2', 'item10'],
    overridesExtension: ['item10', 'item2'],
    swedish: ['z', 'ä'],
    german: ['ä', 'z'],
    base: 0,
    accent: -1,
    ignorePunctuation: 0,
    keepPunctuation: true,
    upperFirst: ['A', 'a'],
    lowerFirst: ['a', 'A'],
    searchUsage: 'search',
    invalidLocale: 'RangeError',
    invalidCollation: 'RangeError',
  });
  assert.deepEqual(exceptions, []);
  console.log('useCollator: browser Intl delegation, locale ordering, option forwarding, and invalid input');
});
