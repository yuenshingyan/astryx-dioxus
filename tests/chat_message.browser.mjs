import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8184'});
  await waitFor(`!!document.getElementById('chat-message-empty-slots')`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const label of ['Agent', 'Message from user', 'Message from system', 'Message de : assistant']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'article' && node.name?.value === label), label);
  }
  const geometry = await evaluate(`(() => {
    const agent = document.getElementById('chat-message-agent');
    const avatar = agent.firstElementChild;
    const column = agent.lastElementChild;
    const user = document.getElementById('chat-message-user');
    const body = user.querySelector('.astryx-chat-message__body');
    const endAligned = body.lastElementChild.getBoundingClientRect().right === body.getBoundingClientRect().right;
    user.dir = 'rtl';
    return [column.getBoundingClientRect().left - avatar.getBoundingClientRect().right,
      endAligned, body.lastElementChild.getBoundingClientRect().left === body.getBoundingClientRect().left,
      getComputedStyle(body).rowGap];
  })()`);
  assert.deepEqual(geometry, [12, true, true, '4px']);

  // Exercise logical start as well as logical end; this is layout evidence,
  // not a raster comparison with the pinned upstream appearance.
  const assistantAlignment = await evaluate(`(() => {
    const article = document.getElementById('chat-message-agent');
    const body = article.querySelector('.astryx-chat-message__body');
    const bubble = body.querySelector('.astryx-chat-message-bubble');
    const near = (a, b) => Math.abs(a - b) < 1;
    const aligned = edge => near(body.getBoundingClientRect()[edge], bubble.getBoundingClientRect()[edge]);
    article.dir = 'ltr';
    const ltr = aligned('left');
    article.dir = 'rtl';
    const rtl = aligned('right');
    article.removeAttribute('dir');
    return {ltr, rtl, density: article.dataset.density,
      descendantDensity: bubble.dataset.density, gap: getComputedStyle(body).rowGap};
  })()`);
  assert.deepEqual(assistantAlignment, {
    ltr: true, rtl: true, density: 'spacious', descendantDensity: 'spacious', gap: '6px',
  });

  const examples = await evaluate(`(() => {
    const agent = document.querySelector('#chat-message-avatar-name article');
    const raw = document.getElementById('chat-message-raw');
    const body = '.astryx-chat-message__body';
    const rawBody = raw.querySelector(body);
    const rawName = raw.querySelector('.astryx-chat-message__name');
    const ghost = document.querySelector('#chat-message-ghost [data-variant="ghost"]');
    const style = getComputedStyle(ghost);
    const x = element => element.getBoundingClientRect().left;
    const midpoint = element => x(element) + element.getBoundingClientRect().width / 2;
    const system = document.querySelector('#chat-message-system ' + body);
    const empty = document.getElementById('chat-message-empty-slots');
    const slotDisplays = ['avatar', 'name', 'metadata'].map(slot =>
      getComputedStyle(empty.querySelector('.astryx-chat-message__' + slot)).display
    );
    const groups = id => [...document.querySelectorAll('#' + id + ' [data-group]')].map(node => node.dataset.group);
    const assistant = document.querySelector('#chat-message-showcase article[data-sender="assistant"]');
    const assistantMetadata = assistant.querySelector('.astryx-chat-message-bubble__metadata');
    return {
      bubbleOwner: !!agent.querySelector(body + ' > .astryx-chat-message-bubble__name') &&
        !!agent.querySelector(body + ' > .astryx-chat-message-bubble__metadata') &&
        !agent.hasAttribute('aria-labelledby'),
      rawOwner: raw.getAttribute('aria-labelledby') === rawName.id &&
        rawBody.previousElementSibling === rawName &&
        rawBody.nextElementSibling?.classList.contains('astryx-chat-message__metadata'),
      rawInset: x(rawBody.firstElementChild) - x(rawBody),
      ghostInset: x(ghost.firstElementChild) - x(ghost.parentElement),
      ghostPaint: style.backgroundColor,
      centered: Math.abs(midpoint(system) - midpoint(system.firstElementChild)) < 1,
      slotDisplays,
      multiBubbleGroups: groups('chat-message-multi-bubble'),
      showcaseGroups: groups('chat-message-showcase'),
      showcaseStatus: document.querySelector('#chat-message-showcase [data-status]').dataset.status,
      showcaseAssistant: !!assistant.querySelector('.astryx-chat-message__avatar') &&
        !!assistant.querySelector('.astryx-chat-message-bubble__name') &&
        !!assistant.querySelector('[data-variant="ghost"]') &&
        assistantMetadata.querySelector('time')?.textContent === '2:31 PM' &&
        assistantMetadata.textContent.includes('Claude Opus 4.6'),
    };
  })()`);
  assert.deepEqual(examples, {
    bubbleOwner: true, rawOwner: true, rawInset: 0, ghostInset: 16,
    ghostPaint: 'rgba(0, 0, 0, 0)', centered: true,
    slotDisplays: ['none', 'none', 'none'],
    multiBubbleGroups: ['first', 'middle', 'last', 'first', 'last'],
    showcaseGroups: ['first', 'last'], showcaseStatus: 'read', showcaseAssistant: true,
  });

  const row = `document.querySelector('#chat-message-reactive .astryx-chat-message-metadata')`;
  assert.equal(await evaluate(`${row}.dataset.user`), 'true');
  await evaluate(`document.getElementById('chat-message-toggle').click()`);
  await waitFor(`!${row}.hasAttribute('data-user')`);
  assert.deepEqual(exceptions, []);
  console.log('ChatMessage: article names, logical alignment, collapsed slots, example composition, and reactive sender inheritance passed');
});
