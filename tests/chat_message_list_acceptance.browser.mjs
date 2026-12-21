import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// pin476a3153417dbf75c565f7df05b0784e94ddd59e, canonical :03–05.
// DOM/Chromium AX evidence only: not actual speech, device/AT, or parent approval.
const url = process.env.CHAT_LIST_ACCEPTANCE_URL;
assert.ok(url, 'Set CHAT_LIST_ACCEPTANCE_URL to the compiled chat_message_list_acceptance example');
const deadline = setTimeout(() => {
  console.error('ChatMessageList acceptance exceeded its 75-second suite limit');
  process.exit(1);
}, 75_000);

// Observe the actual engine, including queued delivery and disconnect. Never
// synthesize entries or replace browser scheduling. The descriptor is restored.
const instrumentation = `(() => {
  const descriptor = Object.getOwnPropertyDescriptor(window, 'IntersectionObserver');
  const Original = window.IntersectionObserver;
  const records = [];
  class Observed extends Original {
    constructor(callback, options) {
      const record = {root: options?.root ?? null, target: null, disconnects: 0, deliveries: []};
      super((entries, observer) => {
        record.deliveries.push(entries.map(entry => ({
          target: entry.target.id, intersects: entry.isIntersecting,
          connected: entry.target.isConnected,
        })));
        callback(entries, observer);
      }, options);
      this.record = record;
      records.push(record);
    }
    observe(target) {
      this.record.target = target;
      return super.observe(target);
    }
    disconnect() {
      this.record.disconnects += 1;
      return super.disconnect();
    }
  }
  Object.defineProperty(window, 'IntersectionObserver', {...descriptor, value: Observed});
  window.chatAcceptance = {
    records,
    history: () => records.filter(record => record.target?.matches('.astryx-chat-message-list__sentinel')),
    // A fresh, genuinely visible native observer must dispatch, followed by a
    // rendering opportunity and a task boundary. No fixed sleep or fake entry.
    barrier: () => new Promise(resolve => {
      const probe = document.createElement('div');
      probe.style.cssText = 'position:fixed;top:0;left:0;width:2px;height:2px;pointer-events:none';
      document.body.append(probe);
      const observer = new Original(entries => {
        if (!entries.some(entry => entry.isIntersecting)) return;
        observer.disconnect();
        probe.remove();
        requestAnimationFrame(() => {
          const channel = new MessageChannel();
          channel.port1.onmessage = () => {
            channel.port1.close();
            channel.port2.close();
            resolve(true);
          };
          channel.port2.postMessage(null);
        });
      });
      observer.observe(probe);
    }),
    restore: () => { Object.defineProperty(window, 'IntersectionObserver', descriptor); return true; },
  };
})();`;

try {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Network.enable');
    await send('Network.setBlockedURLs', {urls: ['https://*']});
    await send('Accessibility.enable');
    const {identifier} = await send('Page.addScriptToEvaluateOnNewDocument', {source: instrumentation});
    const el = id => `document.getElementById(${JSON.stringify(id)})`;
    const log = el('acceptance-log');
    const history = 'window.chatAcceptance.history()';
    const sentinel = `${log}?.querySelector('.astryx-chat-message-list__sentinel')`;
    const pending = `${log}?.querySelector('.astryx-chat-message-list__loading')`;
    const readCount = id => evaluate(`Number(${el(id)}.textContent)`);
    const click = id => evaluate(`${el(id)}.click()`);
    const barrier = async () => {
      await evaluate('window.chatAcceptance.barrier()');
      const before = await readCount('acceptance-barriers');
      await click('acceptance-barrier');
      await waitFor(`${el('acceptance-barriers')}.textContent === '${before + 1}'`);
    };
    const selectSurface = async value => {
      await evaluate(`(() => {
        const select = ${el('acceptance-surface')};
        select.value = ${JSON.stringify(value)};
        select.dispatchEvent(new Event('change', {bubbles: true}));
      })()`);
    };
    const expectPending = async () => {
      await waitFor(`!!${pending}`);
      assert.deepEqual(await evaluate(`(() => {
        const spinner = ${pending};
        const message = ${el('acceptance-message')};
        return [spinner.getAttribute('aria-hidden'),
          !!(spinner.compareDocumentPosition(message) & Node.DOCUMENT_POSITION_FOLLOWING),
          spinner.getBoundingClientRect().bottom <= message.getBoundingClientRect().top,
          ${log}.hasAttribute('aria-busy')];
      })()`), ['true', true, true, false], 'pending indicator precedes messages, is silent, and is not streaming busy');
    };
    const release = async () => {
      const starts = await readCount('acceptance-starts');
      await click('acceptance-release');
      await waitFor(`${el('acceptance-completions')}.textContent === '${starts}'`);
      await waitFor(`!${pending}`);
    };
    try {
      await send('Page.navigate', {url});
      await waitFor(`!!${sentinel} && Number(${el('acceptance-starts')}.textContent) > 0`);
      await barrier();
      assert.equal(await readCount('acceptance-starts'), 1, 'initially visible standalone sentinel requests history without scrolling');
      assert.deepEqual(await evaluate(`(() => {
        const records = ${history};
        return [records.length, records[0].root === null,
          records[0].deliveries.flat().some(entry => entry.intersects && entry.connected)];
      })()`), [1, true, true]);
      await expectPending();
      await release();
      console.log('Standalone initially-visible history, native delivery and deterministic completion passed');

      // Removing the public callback removes/disconnects the observer. A native
      // dispatch barrier plus an App acknowledgment makes the negative check
      // meaningful even if the old observer had delivery queued.
      await click('acceptance-callback');
      await waitFor(`!${sentinel} && ${history}.every(record => record.disconnects > 0)`);
      let starts = await readCount('acceptance-starts');
      await evaluate(`${el('acceptance-host')}.dispatchEvent(new Event('scroll'))`);
      await barrier();
      assert.equal(await readCount('acceptance-starts'), starts, 'no callback after removal');

      await selectSurface('root');
      await waitFor(`!!${el('acceptance-layout')}`);
      await click('acceptance-callback');
      await waitFor(`${history}.length === 2 && Number(${el('acceptance-starts')}.textContent) === ${starts + 1}`);
      await expectPending();
      assert.equal(await evaluate(`${history}.at(-1).root === ${el('acceptance-layout')}`), true);
      await release();
      await evaluate(`window.acceptanceLog = ${log}; window.acceptanceSentinel = ${sentinel}; true`);

      // These changes preserve the mounted log/sentinel. Inspect actual native
      // roots, not select values or an inferred root from application markup.
      for (const [surface, expectedRoot] of [
        ['ancestor', el('acceptance-host')],
        ['document', 'null'],
        ['root', el('acceptance-layout')],
      ]) {
        const previousLength = await evaluate(`${history}.length`);
        starts = await readCount('acceptance-starts');
        await selectSurface(surface);
        await waitFor(`${history}.length === ${previousLength + 1}
          && ${history}.at(-2).disconnects > 0
          && Number(${el('acceptance-starts')}.textContent) === ${starts + 1}`);
        assert.deepEqual(await evaluate(`[
          ${history}.at(-1).root === ${expectedRoot},
          ${log} === window.acceptanceLog,
          ${sentinel} === window.acceptanceSentinel,
          ${history}.at(-1).deliveries.flat().some(entry => entry.intersects && entry.connected)
        ]`), [true, true, true, true], surface);
        await expectPending();
        await release();
      }

      console.log('Native layout/ancestor/document roots and same-node retargeting passed');

      // Remove just the sentinel while pending; the caller's App operation must
      // still finish. This does not require the library's scoped waiter to live
      // after unmount and does not impose cancellation/exhaustion/overlap policy.
      await click('acceptance-callback');
      await waitFor(`!${sentinel} && ${history}.at(-1).disconnects > 0`);
      starts = await readCount('acceptance-starts');
      await click('acceptance-callback');
      await waitFor(`Number(${el('acceptance-starts')}.textContent) === ${starts + 1}`);
      await expectPending();
      await click('acceptance-callback');
      await waitFor(`!${sentinel} && !${pending} && ${history}.every(record => record.disconnects > 0)`);
      await barrier();
      assert.equal(await readCount('acceptance-starts'), starts + 1);
      assert.equal(await readCount('acceptance-completions'), starts, 'parent operation still awaits caller release');
      await release();
      assert.equal(await evaluate(`${log} === window.acceptanceLog`), true);

      // Then remove the entire list during a fresh pending operation.
      starts = await readCount('acceptance-starts');
      await click('acceptance-callback');
      await waitFor(`Number(${el('acceptance-starts')}.textContent) === ${starts + 1}`);
      await expectPending();
      await click('acceptance-mount');
      await waitFor(`!${log} && ${history}.every(record => record.disconnects > 0)`);
      await barrier();
      assert.equal(await readCount('acceptance-starts'), starts + 1, 'no observer callback after list unmount');
      assert.equal(await readCount('acceptance-completions'), starts);
      await release();
      await click('acceptance-callback'); // remount without observing history
      await click('acceptance-mount');
      await waitFor(`!!${log} && !${sentinel}`);

      // Inspect precisely this DOM-backed AX log, never some other live region.
      await evaluate(`window.acceptanceLog = ${log};
        window.acceptanceMessage = ${el('acceptance-message')};
        window.acceptanceMutations = [];
        window.acceptanceStreamObserver = new MutationObserver(() => {
          window.acceptanceMutations.push({
            text: window.acceptanceMessage.textContent.trim(),
            busy: window.acceptanceLog.getAttribute('aria-busy'),
          });
        });
        window.acceptanceStreamObserver.observe(window.acceptanceLog,
          {subtree: true, characterData: true, childList: true, attributes: true});
        ${el('acceptance-focus')}.focus({preventScroll: true});`);
      const {root} = await send('DOM.getDocument');
      const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#acceptance-log'});
      const {node} = await send('DOM.describeNode', {nodeId});
      const backendDOMNodeId = node.backendNodeId;
      const assertAX = async isBusy => {
        const {nodes} = await send('Accessibility.getPartialAXTree', {backendNodeId: backendDOMNodeId, fetchRelatives: false});
        const ax = nodes.find(candidate => candidate.backendDOMNodeId === backendDOMNodeId);
        assert.ok(ax && !ax.ignored, 'same backend log remains exposed');
        assert.equal(ax.role?.value, 'log');
        assert.equal(ax.name?.value, 'Acceptance transcript');
        assert.equal(ax.properties?.find(property => property.name === 'live')?.value?.value, 'polite');
        const busy = ax.properties?.find(property => property.name === 'busy')?.value;
        if (isBusy) {
          // Chromium encodes this AX boolean as either true or integer 1;
          // require the boolean AX type and exactly its affirmative encoding.
          assert.equal(busy?.type, 'boolean');
          assert.ok(busy.value === true || busy.value === 1);
        } else {
          assert.equal(busy, undefined, 'completed log has no busy AX property');
        }
      };
      await assertAX(false);
      for (const [index, text] of ['A', 'A streamed', 'A streamed answer', 'A streamed answer complete.'].entries()) {
        await click('acceptance-token');
        await waitFor(`${el('acceptance-message')}.textContent.trim() === ${JSON.stringify(text)}`);
        assert.deepEqual(await evaluate(`[
          ${log} === window.acceptanceLog,
          ${el('acceptance-message')} === window.acceptanceMessage,
          ${log}.getAttribute('aria-busy'),
          document.activeElement.id
        ]`), [true, true, index < 3 ? 'true' : null, 'acceptance-focus']);
        await assertAX(index < 3);
      }
      await barrier();
      const mutations = await evaluate('window.acceptanceMutations');
      for (const partial of ['A', 'A streamed', 'A streamed answer']) {
        const observations = mutations.filter(mutation => mutation.text === partial);
        assert.ok(observations.length > 0, `observed partial ${partial}`);
        assert.ok(observations.every(mutation => mutation.busy === 'true'), `busy throughout ${partial}`);
      }
      assert.ok(mutations.some(mutation => mutation.text === 'A streamed answer complete.' && mutation.busy === null));
      assert.deepEqual(exceptions, []);
      console.log('ChatMessageList :03–05: native roots/retarget/disconnect, caller-owned pending cleanup, same-node multi-token DOM/AX busy and focus passed; speech/manual/parent gates not claimed');
    } finally {
      await evaluate(`window.acceptanceStreamObserver?.disconnect(); window.chatAcceptance?.restore()`);
      await send('Page.removeScriptToEvaluateOnNewDocument', {identifier});
    }
  });
} finally {
  clearTimeout(deadline);
}
