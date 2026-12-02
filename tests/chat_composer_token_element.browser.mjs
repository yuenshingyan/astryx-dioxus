import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// ChatComposerInput.tsx's serialize() at 476a3153, with TypeScript annotations removed.
// This is a consumer contract check, not a round trip through the port's textarea.
function serialize(node) {
  let result = '';
  for (const child of Array.from(node.childNodes)) {
    if (child.nodeType === Node.TEXT_NODE) {
      result += child.textContent ?? '';
    } else if (child instanceof HTMLElement) {
      if (child.hasAttribute('data-astryx-token')) {
        result += child.getAttribute('data-astryx-token-value') ?? '';
      } else if (child.tagName === 'BR') {
        result += '\n';
      } else {
        result += serialize(child);
      }
    }
  }
  return result;
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8231'});
  const standalone = `document.getElementById('chat-composer-standalone-tokens')`;
  await waitFor(`${standalone}?.querySelectorAll(':scope > [data-astryx-token]').length === 2`);
  const rendered = await evaluate(`(() => {
    const host = ${standalone};
    return {
      inEditor: host.closest('[contenteditable]') !== null,
      tokens: Array.from(host.querySelectorAll(':scope > [data-astryx-token]'), node => [
        node.tagName, node.getAttribute('data-astryx-token'), node.dataset.astryxTokenValue,
        node.textContent, node.getAttribute('contenteditable'), node.tabIndex,
      ]),
      badge: host.querySelector('[data-astryx-token] .astryx-badge')?.dataset.variant,
      custom: host.querySelector('[data-astryx-token] strong')?.textContent,
    };
  })()`);
  assert.deepEqual(rendered, {
    inEditor: false,
    tokens: [['SPAN', '', '@ada', 'Ada', 'false', -1], ['SPAN', '', '#design', 'Design', 'false', -1]],
    badge: 'blue',
    custom: 'Design',
  });

  const inEditor = await evaluate(`(() => {
    const fixture = ${standalone}.cloneNode(true);
    fixture.removeAttribute('id');
    fixture.contentEditable = 'true';
    document.body.append(fixture);
    try {
      return {
        hostEditable: fixture.isContentEditable,
        tokensEditable: Array.from(fixture.querySelectorAll('[data-astryx-token]'), node => node.isContentEditable),
        serialized: (${serialize})(fixture),
      };
    } finally {
      fixture.remove();
    }
  })()`);
  assert.deepEqual(inEditor, {
    hostEditable: true,
    tokensEditable: [false, false],
    serialized: 'Ask @ada about #design',
  });
  assert.deepEqual(exceptions, []);
  console.log('ChatComposerTokenElement: standalone markers, editability and pinned serializer output match');
});
