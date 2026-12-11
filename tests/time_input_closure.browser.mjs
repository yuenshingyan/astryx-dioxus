import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral contract only: this suite makes no screenshot/device-picker claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const field = id => `document.getElementById('time-closure-${id}')`;
  const type = async (id, expected) => {
    await waitFor(`${field(id)}?.type === ${JSON.stringify(expected)}`);
    assert.equal(await evaluate(`${field(id)}.type`), expected, id);
  };
  const value = async (id, expected, native) => {
    const text = native
      ? `${field(id)}.parentElement.querySelector('.astryx-time-input__overlay').textContent`
      : `${field(id)}.value`;
    await waitFor(`${text} === ${JSON.stringify(expected)}`);
    assert.equal(await evaluate(text), expected, id);
  };
  const pointer = async coarse => {
    await send('Emulation.setTouchEmulationEnabled', {enabled: coarse, maxTouchPoints: 1});
    await send('Emulation.setDeviceMetricsOverride', {
      width: coarse ? 390 : 1200, height: coarse ? 844 : 1600,
      deviceScaleFactor: 1, mobile: coarse,
    });
    await waitFor(`matchMedia('(pointer: coarse)').matches === ${coarse}`);
  };
  await pointer(false);
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8326'});
  await waitFor(field('text'));
  try {
    for (const coarse of [false, true, false]) {
      await pointer(coarse);
      for (const id of ['text', 'popover', 'never', 'override-text']) await type(id, 'text');
      for (const id of ['always', 'override-native']) {
        await type(id, 'time');
        assert.equal(await evaluate(`${field(id)}.value`), '14:30:45');
        assert.equal(await evaluate(`${field(id)}.step`), '1');
      }
      await type('touch', coarse ? 'time' : 'text');
      await waitFor(`document.getElementById('time-input-showcase').type === '${coarse ? 'time' : 'text'}'`);
      assert.equal(await evaluate("document.getElementById('time-input-increment').type"), 'text');
      // Seconds independently retain the default adaptive typed surface.
      assert.equal(await evaluate(`Array.from(document.querySelectorAll('#time-input-examples input')).find(input => input.labels?.[0]?.textContent === 'With seconds').type`), 'text');
      for (const [id, expected] of [
        ['prefer-12', '2:30 pm'], ['fixed-24', '14:30'],
        ['prefer-24', '14:30'], ['fixed-12', '2:30 PM'],
      ]) {
        await type(id, coarse ? 'time' : 'text');
        await value(id, expected, coarse);
        if (coarse) assert.equal(await evaluate(`${field(id)}.value`), '14:30');
      }
      await evaluate(`${field('popover')}.focus(); ${field('popover')}.click()`);
      assert.equal(await evaluate("document.querySelectorAll('#time-input-closure [role=dialog], #time-input-closure [aria-haspopup]').length"), 0);
    }
    assert.deepEqual(exceptions, []);
    console.log('TimeInput closure: legacy precedence, fine/coarse native exceptions, alias and locale closed values passed');
  } finally {
    await pointer(false);
  }
});
