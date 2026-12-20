import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Runs against the compiled Dioxus showcase, not a DOM reconstruction.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8186'});
  await waitFor(`!!document.getElementById('chat-density-nearest-bubble')`);
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const probeIds = [
    'standalone', 'inherited', 'explicit-balanced', 'explicit-compact', 'explicit-spacious',
    'dynamic-override', 'nearest', 'nearest-default', 'after-nested',
  ];
  const ids = ['outer', 'inner', 'inner-default', ...probeIds.flatMap(id => [id, `${id}-bubble`])]
    .map(id => `chat-density-${id}`);
  await evaluate(`window.__chatDensityNodes = ${JSON.stringify(ids)}.map(id => document.getElementById(id))`);

  const assertState = async (outer, inner, override = null) => {
    const expected = {
      standalone: 'balanced', inherited: outer,
      'explicit-balanced': 'balanced', 'explicit-compact': 'compact', 'explicit-spacious': 'spacious',
      'dynamic-override': override ?? outer, nearest: inner, 'nearest-default': 'balanced',
      'after-nested': outer,
    };
    await waitFor(`Object.entries(${JSON.stringify(expected)}).every(([id, density]) => {
      const article = document.getElementById('chat-density-' + id);
      return article.dataset.density === density &&
        [...article.querySelectorAll('[data-density]')].length === 3 &&
        [...article.querySelectorAll('[data-density]')].every(node => node.dataset.density === density);
    })`);
    const actual = await evaluate(`(() => {
      const probes = Object.fromEntries(${JSON.stringify(probeIds)}.map(id => {
        const article = document.getElementById('chat-density-' + id);
        const bubble = document.getElementById('chat-density-' + id + '-bubble');
        const body = article.querySelector('.astryx-chat-message__body');
        const name = article.querySelector('.astryx-chat-message-bubble__name');
        const metadata = article.querySelector('.astryx-chat-message-bubble__metadata');
        return [id, [article.dataset.density, bubble.dataset.density, name.dataset.density, metadata.dataset.density,
          getComputedStyle(article).gap, getComputedStyle(body).gap,
          getComputedStyle(bubble).paddingInlineStart, getComputedStyle(bubble).paddingBlockStart]];
      }));
      return {
        lists: ['outer', 'inner', 'inner-default'].map(id => document.getElementById('chat-density-' + id).dataset.density),
        probes,
        retained: window.__chatDensityNodes.every((node, index) => node === document.getElementById(${JSON.stringify(ids)}[index])),
      };
    })()`);
    const geometry = {
      compact: ['6px', '2px', '16px', '12px'],
      balanced: ['8px', '4px', '16px', '12px'],
      spacious: ['12px', '6px', '20px', '16px'],
    };
    assert.deepEqual(actual, {
      lists: [outer, inner, 'balanced'],
      probes: Object.fromEntries(Object.entries(expected).map(([id, density]) =>
        [id, [density, density, density, density, ...geometry[density]]])),
      retained: true,
    });
  };

  // Omission inherits; every explicit variant, especially Balanced, wins under
  // every parent density. Restoring None must resume reactive inheritance.
  for (const [index, outer] of ['compact', 'balanced', 'spacious', 'compact'].entries()) {
    await assertState(outer, 'spacious');
    for (const override of ['balanced', 'compact', 'spacious', null]) {
      await click(`chat-density-override-${override ?? 'omitted'}`);
      await assertState(outer, 'spacious', override);
    }
    if (index < 3) await click('chat-density-cycle-outer');
  }
  for (const inner of ['compact', 'balanced', 'spacious']) {
    await click('chat-density-cycle-inner');
    await assertState('compact', inner);
  }
  await click('chat-density-cycle-outer');
  await assertState('balanced', 'spacious');
  await click('chat-density-cycle-outer');
  await assertState('spacious', 'spacious');

  const named = await evaluate(`Array.from(document.querySelectorAll('#chat-list-density [role="log"]'), list => [
    list.dataset.density,
    Array.from(list.querySelectorAll('article'), node => node.dataset.density),
    Array.from(list.querySelectorAll('.astryx-chat-message-bubble'), node => node.dataset.density),
  ])`);
  assert.deepEqual(named, ['compact', 'balanced', 'spacious', 'compact'].map(density =>
    [density, [density, density], [density, density]]));
  await evaluate(`delete window.__chatDensityNodes`);
  assert.deepEqual(exceptions, []);
  console.log('Chat density: omission, explicit overrides, nearest provider, retained-node live updates and bubble propagation passed');
});
