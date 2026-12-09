import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8174';
const viewport = id => `document.getElementById('${id}')?.closest('.astryx-table-scroll-wrapper')`;
const command = view => `${view}?.querySelector('.astryx-table-infinite-scroll__command')`;
const sentinel = view => `${view}?.querySelector('.astryx-table-infinite-scroll__sentinel')`;
const control = name => `document.getElementById('infinite-scroll-${name}')`;

async function navigate(send, source) {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument', {source});
  await send('Page.navigate', {url});
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await navigate(send, `
    window.productObservation = [];
    window.recoveryObservation = [];
    window.IntersectionObserver = class extends IntersectionObserver {
      observe(node) {
        if (node.classList.contains('astryx-table-infinite-scroll__sentinel')) {
          const id = node.closest('.astryx-table-scroll-wrapper')?.querySelector('table')?.id;
          this.log = id === 'infinite-scroll-products' ? productObservation : recoveryObservation;
          this.log.push(['observe', this.root === null, this.rootMargin, this.thresholds]);
        }
        super.observe(node);
      }
      disconnect() {
        this.log?.push(['disconnect']);
        super.disconnect();
      }
    };
  `);
  const table = `document.getElementById('infinite-scroll-products')`;
  const view = viewport('infinite-scroll-products');
  await waitFor(`productObservation.length > 0`);
  const [viewportId, surfaceId] = await evaluate(`[
    ${view}.dataset.astryxScrollViewport,
    ${view}.querySelector('[data-astryx-table-infinite-scroll]').dataset.astryxTableInfiniteScroll
  ]`);
  assert.ok(viewportId, 'Table exposes its viewport ID');
  assert.equal(surfaceId, viewportId, 'the observer surface uses its own Table viewport ID');
  assert.equal(await evaluate(`${table}.tBodies[0].rows.length`), 4, 'does not preload offscreen batches');
  assert.deepEqual(await evaluate('productObservation[0]'), ['observe', true, '0px 0px 0px 0px', [0]]);
  await evaluate(`(() => {
    ${control('hold-loading')}.focus({preventScroll: true});
    ${sentinel(view)}.scrollIntoView({block: 'start', behavior: 'instant'});
  })()`);
  await waitFor(`${table}.tBodies[0].rows.length === 20 && !${command(view)}`);
  assert.equal(await evaluate(`${table}.tBodies[0].rows[19].textContent`), 'Product 20');
  assert.equal(await evaluate(`document.activeElement === ${control('hold-loading')}`), true, 'unrelated focus stays put');
  const log = await evaluate('productObservation');
  assert.ok(log.filter(([event]) => event === 'observe').length >= 4, 'fresh native geometry between short batches');
  assert.deepEqual(log.at(-1), ['disconnect']);
  assert.equal(await evaluate(`!!${sentinel(view)}`), false);

  const recoveryView = viewport('infinite-scroll-recovery');
  const recoveryButton = command(recoveryView);
  await evaluate(`${sentinel(recoveryView)}.scrollIntoView({block: 'center', behavior: 'instant'})`);
  await waitFor(`${control('request-count')}.textContent === 'Requests: 1' && !${control('settle-request')}.disabled`);
  await waitFor(`${recoveryButton}?.getAttribute('aria-busy') === 'true'`);
  await evaluate(`(() => {
    window.automaticCommand = ${recoveryButton};
    window.automaticStatus = automaticCommand.querySelector('[role=status]');
    automaticCommand.click();
    automaticCommand.click();
  })()`);
  assert.equal(await evaluate(`${control('request-count')}.textContent`), 'Requests: 1',
    'manual activation cannot overlap an automatically started pending request');
  assert.deepEqual(await evaluate(`[
    automaticCommand.disabled, ${recoveryView}.querySelectorAll('[role=status]').length,
    automaticStatus.closest('button') === automaticCommand
  ]`), [false, 1, true], 'automatic loading uses the same focusable Button announcement owner');
  await evaluate(`${control('settle-request')}.click()`);
  await waitFor(`${control('settled-count')}.textContent === 'Settled: 1' && !${recoveryButton}?.hasAttribute('aria-busy')`);
  assert.equal(await evaluate(`${recoveryView}.querySelectorAll('[role=alert]').length`), 0,
    'a rejected caller batch adds no hook-owned product error chrome');
  assert.deepEqual(await evaluate(`[
    automaticCommand === ${recoveryButton},
    automaticStatus === ${recoveryButton}.querySelector('[role=status]')
  ]`), [true, true], 'settlement without a controlled true phase preserves command and status identity');
  assert.deepEqual(await evaluate('recoveryObservation.map(([event]) => event)'), ['observe', 'disconnect'],
    'a rejected visible batch stays paused when caller rerenders replace the callback');
  await evaluate(`${recoveryButton}.click()`);
  await waitFor(`${control('request-count')}.textContent === 'Requests: 2'`);
  assert.deepEqual(exceptions, []);
});

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await navigate(send, 'window.IntersectionObserver = undefined;');
  const view = viewport('infinite-scroll-recovery');
  const button = command(view);
  const hold = control('hold-loading');
  const settle = control('settle-request');
  const requests = control('request-count');
  const settled = control('settled-count');
  const busy = `${button}?.getAttribute('aria-busy') === 'true'`;
  await waitFor(`!!${button}`);
  await evaluate(`(() => {
    window.loadCommand = ${button};
    loadCommand.focus();
    ${hold}.click();
  })()`);
  await waitFor(busy);
  await evaluate('loadCommand.click()');
  assert.equal(await evaluate(`${requests}.textContent`), 'Requests: 0');
  await evaluate(`${hold}.click()`);
  await waitFor(`!(${busy})`);

  await evaluate('loadCommand.click(); loadCommand.click();');
  await waitFor(`${requests}.textContent === 'Requests: 1' && ${busy}`);
  await waitFor(`loadCommand.querySelector('[role=status]').textContent === 'Loading'`);
  assert.deepEqual(await evaluate(`[
    loadCommand === ${button}, document.activeElement === loadCommand,
    loadCommand.disabled, ${view}.querySelectorAll('[role=status]').length
  ]`), [true, true, false, 1]);
  for (const [key, code, nativeVirtualKeyCode] of [['Enter', 'Enter', 13], [' ', 'Space', 32]]) {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, nativeVirtualKeyCode, windowsVirtualKeyCode: nativeVirtualKeyCode});
    }
  }
  assert.equal(await evaluate(`${requests}.textContent`), 'Requests: 1');

  await evaluate(`${hold}.click()`);
  await waitFor(`${hold}.getAttribute('aria-pressed') === 'true'`);
  await evaluate(`${settle}.click()`);
  await waitFor(`${settled}.textContent === 'Settled: 1'`);
  assert.equal(await evaluate(busy), true, 'settlement does not override controlled loading');
  await evaluate(`${hold}.click()`);
  await waitFor(`!(${busy})`);
  assert.equal(await evaluate('document.activeElement === loadCommand'), true);
  await evaluate('loadCommand.click()');
  await waitFor(`${requests}.textContent === 'Requests: 2' && ${busy}`);
  await evaluate(`(() => {
    window.beforeExhaustion = [scrollX, scrollY, ${view}.scrollLeft, ${view}.scrollTop];
    window.rowsBeforeTerminalBatch = ${view}.querySelector('table').tBodies[0].rows.length;
    ${settle}.click();
  })()`);
  await waitFor(`!${button} && document.activeElement === ${view}`);
  assert.equal(await evaluate(`${view}.querySelector('table').tBodies[0].rows.length`),
    await evaluate('rowsBeforeTerminalBatch'), 'empty terminal batch clears hasMore without appending rows');
  assert.equal(await evaluate(`!!${sentinel(view)}`), false);
  assert.deepEqual(await evaluate(`[scrollX, scrollY, ${view}.scrollLeft, ${view}.scrollTop]`), await evaluate('beforeExhaustion'));
  assert.deepEqual(exceptions, []);
});

console.log('Infinite-scroll Table: native observer rearming, exhaustion, fallback, busy, focus and retry');
