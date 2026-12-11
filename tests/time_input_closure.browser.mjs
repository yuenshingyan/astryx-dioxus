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
    await pointer(false);
    const press = async (id, key) => {
      await evaluate(`document.getElementById('${id}').dispatchEvent(new KeyboardEvent('keydown', {key: '${key}', bubbles:true, cancelable:true}))`);
    };
    const step = "document.getElementById('time-step-default')";
    await press('time-step-default', 'ArrowUp');
    await waitFor(`${step}.value === '09:01'`);
    await press('time-step-default', 'ArrowUp');
    assert.equal(await evaluate(`${step}.value`), '09:01', 'max rejects arrow step');
    await press('time-step-default', 'ArrowDown');
    await waitFor(`${step}.value === '09:00'`);
    await press('time-step-default', 'ArrowDown');
    assert.equal(await evaluate(`${step}.value`), '09:00', 'min rejects arrow step');
    for (const key of ['ArrowUp', 'ArrowDown']) {
      await press('time-step-fractional', key);
      assert.equal(await evaluate("document.getElementById('time-step-fractional').value"), '09:00');
    }
    const transition = "document.getElementById('time-transition-input')";
    const events = "document.getElementById('time-transition-events').textContent";
    const controlled = "document.getElementById('time-transition-controlled').textContent";
    const spinner = "document.querySelector('#time-transition .astryx-spinner[aria-hidden=true]')";
    await press('time-transition-input', 'ArrowUp');
    await waitFor(`${events} === 'change:14:31:45,action:14:31:45' && ${transition}.getAttribute('aria-busy') === 'true'`);
    assert.equal(await evaluate(controlled), '14:30:45', 'caller has not committed yet');
    assert.equal(await evaluate(`${transition}.value`), '14:31:45', 'optimistic ISO seconds displayed');
    assert.ok(await evaluate(`!!${spinner}`));
    await press('time-transition-input', 'ArrowUp');
    assert.equal(await evaluate(events), 'change:14:31:45,action:14:31:45', 'pending action prevents duplicate mutation');
    await evaluate("document.getElementById('time-transition-release').click()");
    await waitFor(`${controlled} === '14:31:45' && !${transition}.hasAttribute('aria-busy') && !${spinner}`);
    await evaluate("document.querySelector('#time-transition button[aria-label=\"Clear Transition\"]').click()");
    await waitFor(`${events} === 'change:14:31:45,action:14:31:45,change:none,action:none'`);
    assert.equal(await evaluate(`${transition}.value`), '', 'clear is optimistic None');
    await evaluate("document.getElementById('time-transition-release').click()");
    await waitFor(`${controlled} === '' && !${transition}.hasAttribute('aria-busy')`);
    assert.equal(await evaluate("document.querySelectorAll('#time-transition .astryx-input-clear-button').length"), 0);
    assert.deepEqual(exceptions, []);
    console.log('TimeInput closure: legacy precedence, fine/coarse native exceptions, alias and locale closed values passed');
  } finally {
    await pointer(false);
  }
});
