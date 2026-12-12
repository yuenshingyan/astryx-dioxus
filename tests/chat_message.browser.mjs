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

  // Assert the actual Showcase transcript, not a similar recipe elsewhere.
  // This verifies composition only; pinned appearance requires raster evidence.
  const showcase = await evaluate(`(() => {
    const list = document.getElementById('chat-message-showcase');
    return {
      maxWidth: getComputedStyle(list).maxWidth,
      articles: [...list.querySelectorAll('article')].map(article => {
        const body = article.querySelector('.astryx-chat-message__body');
        const bubbles = [...body.querySelectorAll('.astryx-chat-message-bubble')];
        const metadata = article.querySelector('.astryx-chat-message-metadata');
        const status = metadata?.querySelector('[data-status]');
        const time = metadata?.querySelector('time');
        return {
          sender: article.dataset.sender,
          bubbles: bubbles.map(bubble => ({group: bubble.dataset.group ?? null,
            variant: bubble.dataset.variant, text: bubble.textContent.trim()})),
          avatarCount: article.querySelectorAll('.astryx-chat-message__avatar').length,
          name: article.querySelector('.astryx-chat-message-bubble__name')?.textContent.trim() ?? null,
          wrapperSlots: article.querySelectorAll('.astryx-chat-message__name, .astryx-chat-message__metadata').length,
          metadataCount: article.querySelectorAll('.astryx-chat-message-metadata').length,
          finalBubbleOwnsMetadata: bubbles.at(-1)?.nextElementSibling?.classList
            .contains('astryx-chat-message-bubble__metadata') ?? false,
          time: {datetime: time?.getAttribute('datetime'), text: time?.textContent},
          status: status ? {value: status.dataset.status, text: status.textContent.trim(),
            title: status.title, decorative: status.querySelector('[aria-hidden="true"]') !== null} : null,
          model: metadata?.textContent.includes('Claude Opus 4.6'),
          ghostPaint: article.dataset.sender === 'assistant' ? getComputedStyle(bubbles[0]).backgroundColor : null,
        };
      }),
    };
  })()`);
  assert.deepEqual(showcase, {
    maxWidth: '600px',
    articles: [
      {
        sender: 'user',
        bubbles: [
          {group: 'first', variant: 'filled', text: 'I just pushed the refactored auth module.'},
          {group: 'last', variant: 'filled', text: 'Can you review the token validation changes?'},
        ],
        avatarCount: 0, name: null, wrapperSlots: 0, metadataCount: 1,
        finalBubbleOwnsMetadata: true,
        time: {datetime: '2026-04-28T14:30:00', text: '2:30 PM'},
        status: {value: 'read', text: 'Read', title: 'Read', decorative: true},
        model: false, ghostPaint: null,
      },
      {
        sender: 'assistant',
        bubbles: [{group: null, variant: 'ghost',
          text: 'Looks good — the refresh token rotation is solid and the error handling covers all the edge cases. Ship it.'}],
        avatarCount: 1, name: 'Agent', wrapperSlots: 0, metadataCount: 1,
        finalBubbleOwnsMetadata: true,
        time: {datetime: '2026-04-28T14:31:00', text: '2:31 PM'},
        status: null, model: true, ghostPaint: 'rgba(0, 0, 0, 0)',
      },
    ],
  }, 'ChatMessageShowcase grouped user/read receipt and named ghost assistant details');

  // Scope the AX assertion to the empty-name article, rather than accepting
  // the same fallback on an unrelated assistant article elsewhere in the page.
  await send('DOM.enable');
  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {
    nodeId: root.nodeId, selector: '#chat-message-empty-slots',
  });
  const {nodes: emptyAX} = await send('Accessibility.getPartialAXTree', {nodeId});
  assert.ok(emptyAX.some(node => !node.ignored && node.role?.value === 'article' &&
    node.name?.value === 'Message de : assistant'), 'empty name resolves to translated fallback');

  const collapsedGeometry = await evaluate(`(() => {
    const article = document.getElementById('chat-message-empty-slots');
    const body = article.querySelector('.astryx-chat-message__body');
    const bounds = node => {
      const r = node.getBoundingClientRect();
      return [r.x, r.y, r.width, r.height];
    };
    const before = [bounds(article), bounds(body)];
    article.querySelectorAll('.astryx-chat-message__avatar, .astryx-chat-message__name, .astryx-chat-message__metadata')
      .forEach(node => node.remove());
    return {before, after: [bounds(article), bounds(body)]};
  })()`);
  assert.deepEqual(collapsedGeometry.before, collapsedGeometry.after,
    'non-rendering slots leave no avatar gap or name/metadata space');

  const composition = await evaluate(`(() => {
    const ghostList = document.getElementById('chat-message-ghost');
    const articles = [...ghostList.querySelectorAll('article')];
    const grouped = [...document.querySelectorAll('#chat-message-multi-bubble article')];
    const radii = article => [...article.querySelectorAll('.astryx-chat-message-bubble')].map(bubble => {
      const style = getComputedStyle(bubble);
      const isUser = article.dataset.sender === 'user';
      return [style[isUser ? 'borderStartEndRadius' : 'borderStartStartRadius'],
        style[isUser ? 'borderEndEndRadius' : 'borderEndStartRadius']].map(parseFloat);
    });
    const directions = ['ltr', 'rtl'].map(dir => {
      grouped.forEach(article => article.dir = dir);
      return grouped.map(radii);
    });
    grouped.forEach(article => article.removeAttribute('dir'));
    return {
      ghostOnChildrenOnly: articles.every(article => !article.hasAttribute('data-variant')) &&
        articles.map(article => article.querySelector('.astryx-chat-message-bubble').dataset.variant).join(',') === 'ghost,filled,ghost',
      customChildPreserved: !!articles[0].querySelector('.astryx-chat-message-bubble > div'),
      directions,
      slots: grouped.map(article => ({
        names: article.querySelectorAll('.astryx-chat-message-bubble__name').length,
        metadata: article.querySelectorAll('.astryx-chat-message-bubble__metadata').length,
        lastOwnsMetadata: [...article.querySelectorAll('.astryx-chat-message-bubble')].at(-1)
          ?.nextElementSibling?.classList.contains('astryx-chat-message-bubble__metadata') ?? false,
      })),
    };
  })()`);
  assert.equal(composition.ghostOnChildrenOnly, true, 'ghost belongs to bubble, not article');
  assert.equal(composition.customChildPreserved, true, 'ghost preserves caller div');
  for (const [user, assistant] of composition.directions) {
    assert.ok(user[0][0] > user[0][1], 'first user bubble reduces only trailing corner');
    assert.deepEqual(user[1], [user[0][1], user[0][1]], 'middle reduces both connecting corners');
    assert.deepEqual(user[2], [user[0][1], user[0][0]], 'last reverses first corners');
    assert.ok(assistant[0][0] > assistant[0][1], 'assistant groups on logical start');
    assert.deepEqual(assistant[1], [assistant[0][1], assistant[0][0]]);
  }
  assert.deepEqual(composition.slots, [
    {names: 0, metadata: 1, lastOwnsMetadata: true},
    {names: 1, metadata: 1, lastOwnsMetadata: true},
  ]);

  const row = `document.querySelector('#chat-message-reactive .astryx-chat-message-metadata')`;
  assert.equal(await evaluate(`${row}.dataset.user`), 'true');
  await evaluate(`document.getElementById('chat-message-toggle').click()`);
  await waitFor(`!${row}.hasAttribute('data-user')`);
  assert.deepEqual(exceptions, []);
  console.log('ChatMessage: article names, logical alignment, collapsed slots, example composition, and reactive sender inheritance passed');
});
