import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8186'});
  await waitFor(`!!document.getElementById('chat-list-top')`);
  const geometry = await evaluate(`(() => {
    const top = document.getElementById('chat-list-top');
    const bottom = document.getElementById('chat-list-bottom');
    const y = root => {
      const r = document.createRange();
      r.selectNode(root.firstElementChild.lastChild);
      return r.getBoundingClientRect().top - root.getBoundingClientRect().top;
    };
    const insets = [...document.querySelectorAll('#chat-list-density [role="log"]')].map(node => {
      const style = getComputedStyle(node.firstElementChild);
      return [node.dataset.density, style.paddingBlockStart, style.gap];
    });
    return {restsLower: y(bottom) > y(top) + 40, insets, gap: getComputedStyle(top.firstElementChild).gap, tabIndex: top.tabIndex};
  })()`);
  assert.deepEqual(geometry, {
    restsLower: true,
    insets: [['compact','8px','8px'], ['balanced','16px','16px'], ['spacious','24px','24px'], ['compact','8px','20px']],
    gap: '4px',
    tabIndex: 0,
  });
  await evaluate(`document.getElementById('chat-list-toggle').click()`);
  await waitFor(`(() => {
    const log = document.getElementById('chat-list-top');
    return log.getAttribute('aria-busy') === 'true' && log.textContent.includes('Starting at…');
  })()`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'log' && node.properties?.some(p => p.name === 'live' && p.value?.value === 'polite')));
  await evaluate(`document.getElementById('chat-list-toggle').click()`);
  await waitFor(`(() => {
    const log = document.getElementById('chat-list-top');
    return !log.hasAttribute('aria-busy') && log.textContent.includes('Starting at the top');
  })()`);
  assert.ok(await evaluate(`document.getElementById('chat-list-empty').textContent.includes('No messages yet')`));

  const templates = await evaluate(`(() => {
    const basic = document.getElementById('chat-list-showcase');
    const full = document.getElementById('chat-list-full-featured');
    const metadataTimes = root => Array.from(root.querySelectorAll('.astryx-chat-message-metadata time[data-format="time"]'), node => node.dateTime);
    return {
      basicSenders: Array.from(basic.querySelectorAll('article'), node => node.dataset.sender),
      basicDivider: basic.querySelector('.astryx-chat-system-message[data-variant="divider"]').textContent.trim(),
      basicTimes: metadataTimes(basic),
      fullRows: Array.from(full.querySelectorAll('.astryx-chat-system-message'), node => node.textContent.trim()),
      groups: Array.from(full.querySelectorAll('[data-group]'), node => node.dataset.group),
      richText: full.querySelector('strong')?.textContent,
      ghostCode: full.querySelector('[data-variant="ghost"] code')?.textContent.includes('useReducer'),
      fullTimes: metadataTimes(full),
    };
  })()`);
  assert.deepEqual(templates, {
    basicSenders: ['user', 'assistant', 'user'],
    basicDivider: 'March 15, 2026',
    basicTimes: ['2026-03-15T14:30:00Z', '2026-03-15T14:30:15Z', '2026-03-15T14:31:00Z'],
    fullRows: ['Today', 'Agent shared a code snippet'],
    groups: ['first', 'last', 'middle'],
    richText: 'useReducer.ts',
    ghostCode: true,
    fullTimes: ['2026-03-15T14:30:00Z', '2026-03-15T14:30:30Z', '2026-03-15T14:31:00Z'],
  });

  const layout = `document.getElementById('chat-list-history-layout')`;
  const log = `document.getElementById('chat-list-history')`;
  const atEnd = `(() => {
    const el = ${layout};
    return el.scrollHeight > el.clientHeight && Math.abs(el.scrollHeight - el.clientHeight - el.scrollTop) <= 1;
  })()`;
  const click = id => evaluate(`document.getElementById('${id}').click()`);
  const overflowGeometry = () => evaluate(`(() => {
    const el = ${log};
    return [${layout}.scrollHeight, el.querySelector('article').getBoundingClientRect().top - el.getBoundingClientRect().top];
  })()`);
  await waitFor(atEnd);
  const bottomAligned = await overflowGeometry();
  await click('chat-list-align-history');
  await waitFor(`!${log}.querySelector('.astryx-chat-message-list__spacer')`);
  // Pinned ChatMessageList retains the spacer's adjacent 16px flex gap even
  // when overflowing. Source-backed correction: chat-message-list-source-correction.md.
  assert.deepEqual(await overflowGeometry(), [bottomAligned[0] - 16, bottomAligned[1] - 16]);
  await click('chat-list-append-history');
  await waitFor(`${log}.querySelector('article:last-child').textContent.trim() === 'Reply 13' && ${atEnd}`);

  assert.equal(await evaluate(`!!${log}.querySelector('.astryx-chat-message-list__sentinel')`), false);
  await click('chat-list-toggle-history');
  await waitFor(`!!${log}.querySelector('.astryx-chat-message-list__sentinel')`);
  const pending = `${log}.querySelector('.astryx-chat-message-list__loading')`;
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))`);
  assert.equal(await evaluate(`!!${pending}`), false);
  await evaluate(`${layout}.scrollTop = 0`);
  await waitFor(`!!${pending}`);
  assert.ok(await evaluate(`(() => {
    const spinner = ${pending};
    const firstReply = ${log}.querySelector('article');
    return spinner.getAttribute('aria-hidden') === 'true'
      && spinner.getBoundingClientRect().top < firstReply.getBoundingClientRect().top
      && firstReply.textContent.trim() === 'Reply 5'
      && !${log}.hasAttribute('aria-busy');
  })()`));
  await waitFor(`document.querySelector('[data-astryx-live-region="polite"]')?.textContent.includes('Loading older messages')`);
  await waitFor(`!${pending} && ${log}.querySelector('article').textContent.trim() === 'Reply 4'`);
  await click('chat-list-toggle-history');
  await waitFor(`!${log}.querySelector('.astryx-chat-message-list__sentinel')`);
  assert.deepEqual(exceptions, []);
  console.log('ChatMessageList: log semantics, templates, spacing, alignment, streaming, and loading older messages passed');
});
