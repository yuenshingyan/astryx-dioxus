import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Contract assertions only: this suite does not compare paint or spoken output.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8186'});
  await waitFor(`!!document.getElementById('chat-list-full-featured')`);
  const logState = () => evaluate(`(() => {
    const log = document.getElementById('chat-list-top');
    return [log.getAttribute('role'), log.getAttribute('aria-live'), log.getAttribute('aria-busy'), log.tabIndex, log.textContent.trim()];
  })()`);
  assert.deepEqual(await logState(), ['log', 'polite', null, 0, 'Starting at the top']);
  await evaluate(`document.getElementById('chat-list-toggle').click()`);
  await waitFor(`document.getElementById('chat-list-top').getAttribute('aria-busy') === 'true'`);
  assert.deepEqual(await logState(), ['log', 'polite', 'true', 0, 'Starting at…']);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'log'
    && node.properties?.some(p => p.name === 'live' && p.value?.value === 'polite')
    && node.properties?.some(p => p.name === 'busy' && [true, 1].includes(p.value?.value))),
  'streaming log exposes both polite and busy on the same accessibility node');
  const {root} = await send('DOM.getDocument', {depth: -1, pierce: true});
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#chat-list-top'});
  const {node} = await send('DOM.describeNode', {nodeId});
  const {nodes: scopedNodes} = await send('Accessibility.getPartialAXTree', {
    backendNodeId: node.backendNodeId, fetchRelatives: false,
  });
  const scopedLog = scopedNodes.find(entry => !entry.ignored && entry.backendDOMNodeId === node.backendNodeId);
  assert.equal(scopedLog?.role?.value, 'log');
  assert.equal(scopedLog.properties.find(property => property.name === 'live')?.value.value, 'polite');
  assert.ok([true, 1].includes(scopedLog.properties.find(property => property.name === 'busy')?.value.value),
    'the exact streaming transcript, not another busy log, exposes the busy state');
  await evaluate(`document.getElementById('chat-list-toggle').click()`);
  await waitFor(`!document.getElementById('chat-list-top').hasAttribute('aria-busy')`);
  assert.deepEqual(await logState(), ['log', 'polite', null, 0, 'Starting at the top']);

  const examples = await evaluate(`(() => {
    const full = document.getElementById('chat-list-full-featured');
    const basic = document.getElementById('chat-list-showcase');
    const status = root => [...root.querySelectorAll('[data-status]')].map(node => [node.dataset.status, node.textContent.trim()]);
    return {
      fullSenders: [...full.querySelectorAll('article')].map(node => node.dataset.sender),
      fullDividers: [...full.querySelectorAll('.astryx-chat-system-message')].map(node => node.dataset.variant),
      files: ['useReducer.ts', 'formState.ts'].map(name => full.textContent.includes(name)),
      emphasis: [...full.querySelectorAll('strong')].map(node => node.textContent),
      fullStatus: status(full),
      basicStatus: status(basic),
      code: full.querySelector('[data-variant="ghost"][data-group="middle"] pre code')?.textContent,
      basicBubbles: basic.querySelectorAll('.astryx-chat-message-bubble').length,
    };
  })()`);
  assert.deepEqual(examples, {
    fullSenders: ['user', 'assistant', 'user'],
    fullDividers: ['divider', 'default'],
    files: [true, true],
    emphasis: ['useReducer.ts', 'pure and easy to test'],
    fullStatus: [['read', 'Read'], ['delivered', 'Delivered']],
    basicStatus: [['read', 'Read'], ['delivered', 'Delivered']],
    code: "const [state, dispatch] = useReducer(\n  (state, action) => ({\n    ...state,\n    [action.field]: action.value,\n  }),\n  { name: '', email: '' }\n);",
    basicBubbles: 3,
  });
  assert.deepEqual(exceptions, []);
  console.log('ChatMessageList closure: default/streaming/completion ARIA and rich/basic example contracts passed');
});
