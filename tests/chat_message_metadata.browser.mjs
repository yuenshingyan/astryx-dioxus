import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setTimezoneOverride', {timezoneId: 'UTC'});
  await send('Emulation.setLocaleOverride', {locale: 'en_US'});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    // Pin the clock two hours after the template's relative timestamp.
    Date.now = () => Date.parse('2026-04-28T18:45:00Z');
    Object.defineProperty(navigator, 'clipboard', {value: {async writeText(text) {
      if (window.rejectMetadataCopy) throw new Error('Clipboard denied');
      window.copiedMetadataReply = text;
    }}});
  `});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8288'});
  await waitFor(`document.querySelectorAll('#chat-message-metadata-examples .astryx-chat-message-metadata').length === 12`);
  const state = await evaluate(`(() => {
    const row = document.getElementById('chat-metadata-read');
    const x = el => el.getBoundingClientRect().left;
    const isReversed = x(row.firstElementChild) > x(row.lastElementChild);
    row.dir = 'rtl';
    const isMirrored = x(row.firstElementChild) < x(row.lastElementChild);
    const error = document.querySelector('#chat-metadata-error [data-status="error"]');
    const probe = document.createElement('span');
    probe.style.color = 'var(--color-text-error)';
    error.append(probe);
    const hasErrorColor = getComputedStyle(error).color === getComputedStyle(probe).color;
    probe.remove();
    const statuses = [...document.querySelectorAll('#chat-message-metadata-examples [data-status]')];
    return {isReversed, isMirrored, hasErrorColor, labels: [...new Set(statuses.map(s => s.textContent))].sort(), isPassive: !document.querySelector('#chat-message-metadata-examples :is(.astryx-chat-message-metadata, .astryx-chat-message-metadata__status):is([aria-live], [role], [tabindex])')};
  })()`);
  assert.deepEqual(state, {isReversed: true, isMirrored: true, hasErrorColor: true, labels: ['Delivered', 'Failed', 'Read', 'Sending', 'Sent'], isPassive: true});
  await waitFor(`document.querySelector('#chat-metadata-timestamps time[data-format="relative"]')`);
  const groups = ['showcase', 'timestamps', 'status', 'footer'];
  assert.deepEqual(await evaluate(`${JSON.stringify(groups)}.map(group =>
    document.querySelectorAll('#chat-metadata-' + group + ' .astryx-chat-message-bubble__metadata .astryx-chat-message-metadata').length
  )`), [3, 2, 5, 2]);
  // Compare each transcript's composition with its pinned CLI template, not its paint.
  const names = ['Copy', 'Retry', 'Good response', 'Bad response'];
  const transcript = (group, inspect) => evaluate(`Array.from(document.querySelectorAll('#chat-metadata-${group} article'), article => {
    const bubble = article.querySelector('.astryx-chat-message-bubble');
    const row = bubble.nextElementSibling.querySelector('.astryx-chat-message-metadata');
    const time = row.querySelector('time');
    const status = row.querySelector('[data-status]');
    return [article.dataset.sender, bubble.textContent.trim(), time.dateTime, time.dataset.format,
      time.textContent.trim().replace(/\\s+/g, ' '), ${inspect}];
  })`);
  assert.deepEqual(await transcript('showcase', `[
    status?.dataset.status ?? null, status?.textContent.trim() ?? null,
    Array.from(row.querySelectorAll('button'), button => [button.getAttribute('aria-label'), !!button.querySelector('svg path[d]')]),
    Array.from(row.children).filter(child => child.textContent === '·').length,
  ]`), [
    ['assistant', 'Sorry, something went wrong on my end.', '2026-03-15T14:30:00Z', 'time', '2:30 PM', ['error', 'Failed', [['Retry', true]], 2]],
    ['user', 'No worries — try again with just the last 24 hours of logs.', '2026-03-15T14:31:00Z', 'time', '2:31 PM', ['read', 'Read', [], 1]],
    ['assistant', 'The canary at 11:42 AM caused a memory spike. Rolled back at 11:58 AM.', '2026-03-15T14:32:00Z', 'time', '2:32 PM', [null, null, names.map(name => [name, true]), 1]],
  ]);
  assert.deepEqual(await transcript('timestamps', `(() => {
    // Ignore only the inert marker and popover tied to this timestamp's anchor.
    const host = Array.from(row.querySelectorAll('template[data-hover-anchor]'))
      .find(marker => marker.dataset.hoverAnchor === time.id);
    const details = host && document.getElementById(host.id.replace(/-host$/, ''));
    const slots = Array.from(row.childNodes).filter(node => node !== host && node !== details && (
      node.nodeType === Node.ELEMENT_NODE || (node.nodeType === Node.TEXT_NODE && node.textContent.trim())
    ));
    return slots.length === 1 && slots[0].contains(time)
      && row.querySelectorAll('time').length === 1 && !row.textContent.includes('·')
      && !row.querySelector('[data-status]') && !Array.from(row.querySelectorAll('button')).some(button => !details?.contains(button));
  })()`), [
    ['user', 'Thanks — any blockers I should know about?', '2026-04-29T14:30:00Z', 'time', '2:30 PM', true],
    ['assistant', 'Relative timestamps work too — helpful for older messages where the exact time matters less than recency.', '2026-04-28T16:45:00Z', 'relative', '2 hours ago', true],
  ]);
  assert.deepEqual(await transcript('status', `[
    status.dataset.status, !!status.querySelector('[aria-hidden="true"] svg path[d]'), status.title, status.textContent.trim(),
    Array.from(row.children, child => child === status ? 'status' : child.contains(time) ? 'time' : child.textContent),
  ]`), [
    ['sending', 'Sending', 'Deploying the update now…'],
    ['sent', 'Sent', 'Config pushed to staging.'],
    ['delivered', 'Delivered', 'Verified on the staging cluster.'],
    ['read', 'Read', 'Looks good — promoting to prod.'],
    ['error', 'Failed', 'Rollback triggered, checking logs.'],
  ].map(([key, caption, message]) => [
    'user', message, '2026-04-29T10:15:00Z', 'time', '10:15 AM', [key, true, caption, caption, ['time', '·', 'status']],
  ]));
  const animation = `getComputedStyle(document.querySelector('#chat-message-metadata-examples [data-status="sending"]')).animationName`;
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  await waitFor(`${animation} === 'astryx-chat-message-sending'`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor(`${animation} === 'none'`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'StaticText' && node.name?.value === 'Failed'));
  for (const name of names) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === name), name);
  }
  // Compare the Footer Actions composition to the pinned template's content,
  // independently of its paint and the action callback checks below.
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#chat-metadata-footer article'), article => {
    const bubble = article.querySelector('.astryx-chat-message-bubble');
    const row = bubble.nextElementSibling.querySelector('.astryx-chat-message-metadata');
    return {
      sender: article.dataset.sender,
      message: bubble.textContent.trim(),
      time: row.querySelector('time').dateTime,
      status: row.querySelector('[data-status]')?.dataset.status ?? null,
      icons: row.querySelectorAll('button svg path[d]').length,
    };
  })`), [
    {sender: 'user', message: 'Summarize the Q1 revenue report.', time: '2026-04-29T09:41:00Z', status: 'read', icons: 0},
    {sender: 'assistant', message: 'Q1 revenue reached $2.4B, up 18% year-over-year. Enterprise subscriptions drove 62% of the growth, while ad revenue held steady at $890M.', time: '2026-04-29T09:42:00Z', status: null, icons: 4},
  ]);
  const footer = '#chat-metadata-footer .astryx-chat-message-metadata';
  const showcase = '#chat-metadata-showcase article:last-child .astryx-chat-message-metadata';
  for (const [scope, model] of [[footer, 'GPT-4o'], [showcase, 'Claude Opus 4.6']]) {
    assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${scope} button'), button => button.getAttribute('aria-label'))`), names);
    assert.ok(await evaluate(`Array.from(document.querySelectorAll('${scope}')).some(row => row.textContent.includes('${model}'))`), model);
  }
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const toast = '#chat-message-metadata-examples [data-toast-id]:not([data-exiting])';
  const activate = async (scope, label, feedback) => {
    await evaluate(`document.querySelector('${scope} button[aria-label="${label}"]').focus()`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
    await waitFor(`document.querySelector('${toast} [data-toast-announcement]')?.textContent === ${JSON.stringify(feedback)}`);
    await evaluate(`document.querySelector('${toast} button[aria-label="Dismiss"]').click()`);
    await waitFor(`!document.querySelector('${toast}')`);
  };
  const retry = 'Demo: the answer would be generated again here';
  await activate('#chat-metadata-error', 'Retry', retry);
  for (const scope of [showcase, footer]) {
    await activate(scope, 'Retry', retry);
    await activate(scope, 'Good response', 'Demo: your thumbs-up would be sent here');
    await activate(scope, 'Bad response', 'Demo: your thumbs-down would be sent here');
    await activate(scope, 'Copy', 'Copied');
    assert.equal(await evaluate('window.copiedMetadataReply'), await evaluate(`document.querySelector('${scope} button[aria-label="Copy"]').closest('article').querySelector('.astryx-chat-message-bubble').textContent.trim()`));
    await evaluate('window.rejectMetadataCopy = true');
    await activate(scope, 'Copy', 'Could not copy');
    await evaluate('window.rejectMetadataCopy = false');
  }
  assert.deepEqual(exceptions, []);
  console.log('ChatMessageMetadata: named previews, timed statuses, sender order, reduced motion, and footer actions passed');
});
