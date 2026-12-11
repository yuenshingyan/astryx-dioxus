import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const motion = value => send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value}],
  });
  await motion('reduce');
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8224'});
  const controlled = 'document.querySelector("#outline-controlled-example")';
  const scoped = 'document.querySelector("#outline-scoped-example")';
  const pane = 'document.querySelector("#outline-scoped-pane")';
  const flash = `${scoped}.querySelector('.outline-example-arrival')`;
  const log = `${scoped}.dataset.navigationLog`;
  const clickLink = (root, id) => evaluate(`${root}.querySelector('nav a[href="#${id}"]').click()`);
  const clickButton = label => evaluate(`[...${controlled}.querySelectorAll('button')].find(button => button.textContent.trim() === '${label}').click()`);
  const selected = async (id, label) => {
    await waitFor(`${controlled}?.querySelector('a[aria-current="location"]')?.hash === '#${id}' && ${controlled}.textContent.includes('Active section: ${label}')`);
    assert.equal(await evaluate(`${controlled}.querySelectorAll('[aria-current="location"]').length`), 1);
  };

  // Outline:14: test the actual callback-driven caller, not just static markup.
  await selected('ctrl-details', 'Details');
  await clickButton('Previous');
  await selected('ctrl-summary', 'Summary');
  await clickButton('Previous');
  await selected('ctrl-summary', 'Summary');
  await clickButton('Next');
  await selected('ctrl-details', 'Details');
  await clickLink(controlled, 'ctrl-next-steps');
  await selected('ctrl-next-steps', 'Next steps');
  assert.equal(await evaluate('location.hash'), '#ctrl-next-steps');
  await clickButton('Next');
  await selected('ctrl-next-steps', 'Next steps');
  await clickButton('Previous');
  await selected('ctrl-results', 'Results');
  await clickLink(controlled, 'ctrl-summary');
  await selected('ctrl-summary', 'Summary');
  assert.equal(await evaluate('location.hash'), '#ctrl-summary');

  // Outline:13: seed an arrival, then hold a real navigation open long enough
  // to observe the start effect before interrupting it. No timing race against
  // Chrome's smooth animation and no mocked callbacks or showcase state.
  await waitFor(`${pane} && ${scoped}?.querySelector('nav')`);
  await clickLink(scoped, 'outline-panel-settings');
  const seed = 'start outline-panel-settings; end outline-panel-settings';
  await waitFor(`${log} === '${seed}' && ${flash}?.parentElement.id === 'outline-panel-settings'`);
  assert.ok(await evaluate(`Math.abs(document.getElementById('outline-panel-settings').getBoundingClientRect().top - ${pane}.getBoundingClientRect().top - ${pane}.clientTop - 40 - parseFloat(getComputedStyle(document.getElementById('outline-panel-settings')).scrollMarginTop)) <= 1`), 'initial flash follows actual arrival');
  await motion('no-preference');
  await evaluate(`(() => {
    const pane = ${pane}, original = pane.scrollTo;
    pane.outlineClosureRestore = () => { pane.scrollTo = original; };
    pane.scrollTo = function (options) {
      if (options.behavior === 'smooth') {
        this.dataset.closureRequestedTop = options.top;
        return; // External scroll boundary deliberately never arrives.
      }
      return original.call(this, options);
    };
  })()`);
  let expected = seed;
  for (let attempt = 0; attempt < 2; attempt++) {
    await clickLink(scoped, 'outline-panel-reference');
    expected += '; start outline-panel-reference';
    await waitFor(`${log} === '${expected}' && !${flash}`);
    if (attempt === 1) {
      assert.equal(await evaluate('window.outlineClosurePreviousFlash.isConnected'), false, 'start removes the previous effect');
    }
    assert.ok(await evaluate(`Math.abs(${pane}.scrollTop - Number(${pane}.dataset.closureRequestedTop)) > 1`), 'interruption is tested before arrival');
    await evaluate(`${pane}.dispatchEvent(new WheelEvent('wheel', {deltaY: 80}))`);
    expected += '; end outline-panel-reference';
    await waitFor(`${log} === '${expected}' && ${flash}?.parentElement.id === 'outline-panel-reference'`);
    assert.equal(await evaluate(`${scoped}.querySelectorAll('.outline-example-arrival').length`), 1, 'end sets only the resolved heading effect');
    assert.equal(await evaluate(`getComputedStyle(${flash}).animationName`), 'outline-example-arrival');
    if (attempt === 1) {
      assert.equal(await evaluate(`${flash} === window.outlineClosurePreviousFlash`), false, 'same-heading navigation creates a fresh effect node to replay the animation');
    }
    await evaluate(`window.outlineClosurePreviousFlash = ${flash}`);
    await evaluate(`${pane}.dispatchEvent(new Event('scrollend')); ${pane}.dispatchEvent(new WheelEvent('wheel'))`);
    await pause(1300);
    assert.equal(await evaluate(log), expected, 'late settle, wheel and timeout cannot duplicate the paired end');
    assert.equal(await evaluate(`${flash} === window.outlineClosurePreviousFlash`), true, 'late events cannot replay the effect');
  }
  await evaluate(`${pane}.outlineClosureRestore(); delete window.outlineClosurePreviousFlash`);
  assert.deepEqual(exceptions, []);
  console.log('Outline closure: controlled links/buttons/status and clear/set/replay effects across interrupted paired callbacks passed');
});
