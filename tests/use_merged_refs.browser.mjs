import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL;
assert.ok(url, 'Set SHOWCASE_URL to the root URL of the showcase example preview');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url});
  const byId = (suffix) => `document.getElementById('merged-refs-${suffix}')`;
  const target = byId('target');
  const notifications = `${byId('notifications')}?.textContent`;
  const click = (suffix) => evaluate(`${byId(suffix)}.click()`);
  const expectNotifications = (expected) => waitFor(`${notifications} === ${JSON.stringify(expected)}`);
  const expectForwardedFocus = async () => {
    await evaluate(`${byId('consumer-focus')}.focus(); ${byId('consumer-focus')}.click()`);
    await waitFor(`document.activeElement === ${target}`);
  };
  const expectInternalResize = async () => {
    const input = (value) => evaluate(`(() => {
      const area = ${target};
      area.value = ${JSON.stringify(value)};
      area.dispatchEvent(new Event('input', {bubbles: true}));
    })()`);
    const line = 'One line';
    await input(line);
    await waitFor(`${target}.offsetHeight < 50`);
    const height = await evaluate(`${target}.offsetHeight`);
    await input(Array(6).fill(line).join('\n'));
    await waitFor(`${target}.offsetHeight > ${height} + 80 && ${target}.clientHeight >= ${target}.scrollHeight`);
    await input(line);
    await waitFor(`${target}.offsetHeight === ${height}`);
  };

  await expectNotifications('A+');
  await evaluate(`window.originalMergedTarget = ${target}`);
  await expectForwardedFocus();
  await expectInternalResize();

  await click('rerender');
  await waitFor(`${byId('count')}?.textContent === 'Example count: 1'`);
  assert.equal(await evaluate(notifications), 'A+');
  assert.equal(await evaluate(`${target} === window.originalMergedTarget`), true);

  await click('swap');
  await expectNotifications('A+ A- B+');
  assert.equal(await evaluate(`${target} === window.originalMergedTarget`), true);
  await expectForwardedFocus();
  await expectInternalResize();

  await click('toggle');
  await expectNotifications('A+ A- B+ B-');
  assert.equal(await evaluate(`${target} === null`), true);
  await click('toggle');
  await expectNotifications('A+ A- B+ B- B+');
  assert.equal(await evaluate(`${target} !== window.originalMergedTarget`), true);
  await expectForwardedFocus();
  await expectInternalResize();
  assert.deepEqual(exceptions, []);
});
