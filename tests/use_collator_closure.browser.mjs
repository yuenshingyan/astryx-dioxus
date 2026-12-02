import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = new URL(process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174');
url.search = 'use-collator-probe';
url.hash = '';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: url.href});
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const text = id => `${byId(id)}?.textContent`;
  const click = id => evaluate(`${byId(id)}.click()`);
  const generation = text('collator-generation');
  const rows = `Array.from(document.querySelectorAll('#collator-table tbody tr'), row => row.cells[0].textContent)`;
  const expectOrder = async (expectedGeneration, expectedRows) => {
    await waitFor(`${generation} === '${expectedGeneration}'`);
    assert.deepEqual(await evaluate(rows), expectedRows);
  };

  const swedishDefault = ['item10', 'item2', 'z', 'ä'];
  const germanDefault = ['ä', 'item10', 'item2', 'z'];
  const germanNumeric = ['ä', 'item2', 'item10', 'z'];
  await expectOrder(1, swedishDefault);

  await click('rerender');
  await waitFor(`${text('rerender')} === 'Rerender (1)'`);
  assert.equal(await evaluate(generation), '1');
  assert.deepEqual(await evaluate(rows), swedishDefault);

  await click('change-locale');
  await expectOrder(2, germanDefault);

  await click('numeric');
  await expectOrder(3, germanNumeric);
  await click('rerender');
  await waitFor(`${text('rerender')} === 'Rerender (2)'`);
  assert.equal(await evaluate(generation), '3');
  assert.deepEqual(await evaluate(rows), germanNumeric);

  // Same values in a new options allocation still change the memo dependency.
  await click('numeric');
  await expectOrder(4, germanNumeric);
  await click('omit-options');
  await expectOrder(5, germanDefault);
  assert.deepEqual(exceptions, []);
});
