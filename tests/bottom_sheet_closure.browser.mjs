import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral coverage only: these assertions are not a pinned visual comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  await send('Emulation.setDeviceMetricsOverride', {width: 720, height: 800, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8253'});
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const root = "document.getElementById('bottom-sheet-examples')";
  const sheet = label => `${root}.querySelector(${JSON.stringify(`dialog[aria-label="${label}"]`)})`;
  const button = (label, scope = root) => `[...${scope}.querySelectorAll('button')].find(node => node.textContent.trim() === ${JSON.stringify(label)})`;
  const click = (label, scope) => evaluate(`${button(label, scope)}.click()`);
  const open = async label => evaluate(`${button(label)}.focus(); ${button(label)}.click()`);
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  };
  const expectStep = async (label, height) => {
    const target = sheet(label);
    // Wait through retained exits so a stale outgoing close cannot silently clear
    // the incoming step. Also prove this is not the deprecated context path.
    await waitFor(`${target}.matches(':modal') && ${root}.querySelectorAll('dialog[open]').length === 1 && ${target}.firstElementChild.getAnimations().length === 0`);
    assert.equal(await evaluate(`${root}.querySelectorAll('dialog[data-open="true"]').length`), 1);
    assert.equal(await evaluate(`${target}.dataset.switcher`), 'false');
    assert.equal(await evaluate(`${target}.dataset.height`), height);
    assert.equal(await evaluate(`${root}.querySelectorAll('[data-sheet-dimmer]').length`), 1);
    assert.ok(await evaluate(`${target}.contains(document.activeElement)`), `${label} owns focus`);
    const geometry = await evaluate(`(() => { const r = ${target}.firstElementChild.getBoundingClientRect(); return {height: r.height, bottom: r.bottom}; })()`);
    assert.ok(Math.abs(geometry.bottom - 800) < 1, `${label} is bottom anchored`);
    if (height !== 'hug') assert.ok(Math.abs(geometry.height - 800 * (height === 'capped' ? .62 : .92)) < 1, `${height} viewport budget`);
    return geometry.height;
  };
  const expectClosed = async opener => {
    await waitFor(`${root}.querySelectorAll('dialog[open]').length === 0 && document.activeElement === ${button(opener)}`);
    assert.equal(await evaluate(`${root}.querySelectorAll('[data-sheet-dimmer]').length`), 0);
  };
  // Navigation can finish before Dioxus mounts this section. Keep the polling
  // predicate false (rather than throwing) until both flows are present.
  await waitFor(`${root} && ${sheet('Notification channels')} && ${sheet('Confirm settings')}`);

  // BottomSheet:33: both replacement directions, explicit exits, platform exit,
  // confirmation autofocus and caller-owned save feedback.
  const reviewOpener = 'Review notification settings';
  await open(reviewOpener);
  await expectStep(reviewOpener, 'hug');
  await click('Cancel', sheet(reviewOpener));
  await expectClosed(reviewOpener);
  await open(reviewOpener);
  await expectStep(reviewOpener, 'hug');
  await click('Continue', sheet(reviewOpener));
  await expectStep('Confirm settings', 'hug');
  assert.ok(await evaluate(`document.activeElement === ${sheet('Confirm settings')}.querySelector('[data-autofocus]')`));
  await click('Back', sheet('Confirm settings'));
  await expectStep(reviewOpener, 'hug');
  await click('Continue', sheet(reviewOpener));
  await expectStep('Confirm settings', 'hug');
  await escape();
  await expectClosed(reviewOpener);
  await open(reviewOpener);
  await expectStep(reviewOpener, 'hug');
  await click('Continue', sheet(reviewOpener));
  await expectStep('Confirm settings', 'hug');
  await click('Save', sheet('Confirm settings'));
  await expectClosed(reviewOpener);
  assert.ok(await evaluate(`[...${root}.querySelectorAll('output')].some(node => node.textContent === 'Settings saved')`));

  // BottomSheet:34: three independent hosts, increasing heights, retained form
  // choices across Back/Continue, Finish and Escape from the middle step.
  const setup = 'Set up notifications';
  const frequency = 'Notification frequency';
  const channels = 'Notification channels';
  await open(setup);
  const hugHeight = await expectStep(setup, 'hug');
  await click('Continue', sheet(setup));
  const cappedHeight = await expectStep(frequency, 'capped');
  await evaluate(`(() => { const select = ${sheet(frequency)}.querySelector('select'); select.value = 'Weekly'; select.dispatchEvent(new Event('change', {bubbles: true})); })()`);
  await waitFor(`${sheet(frequency)}.querySelector('select').value === 'Weekly'`);
  await click('Continue', sheet(frequency));
  const tallHeight = await expectStep(channels, 'tall');
  assert.ok(hugHeight < cappedHeight && cappedHeight < tallHeight, 'three distinct increasing heights');
  await evaluate(`${sheet(channels)}.querySelectorAll('input[type=checkbox]')[1].click()`);
  await waitFor(`${sheet(channels)}.querySelectorAll('input[type=checkbox]')[1].checked`);
  await click('Back', sheet(channels));
  await expectStep(frequency, 'capped');
  assert.equal(await evaluate(`${sheet(frequency)}.querySelector('select').value`), 'Weekly');
  await click('Back', sheet(frequency));
  await expectStep(setup, 'hug');
  await click('Continue', sheet(setup));
  await expectStep(frequency, 'capped');
  await click('Continue', sheet(frequency));
  await expectStep(channels, 'tall');
  assert.equal(await evaluate(`${sheet(channels)}.querySelectorAll('input[type=checkbox]')[1].checked`), true);
  await click('Finish', sheet(channels));
  await expectClosed(setup);
  assert.ok(await evaluate(`[...${root}.querySelectorAll('output')].some(node => node.textContent === 'Weekly notifications saved')`));
  await open(setup);
  await expectStep(setup, 'hug');
  await click('Continue', sheet(setup));
  await expectStep(frequency, 'capped');
  await escape();
  await expectClosed(setup);
  await open(setup);
  await expectStep(setup, 'hug');
  await click('Cancel', sheet(setup));
  await expectClosed(setup);
  assert.deepEqual(exceptions, []);
  console.log('BottomSheet:33–34 standalone review and three-height replacement behavior passed');
});
