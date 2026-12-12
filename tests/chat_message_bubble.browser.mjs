import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8185'});
  await waitFor(`!!document.getElementById('chat-bubble-wide')`);
  const state = await evaluate(`(() => {
    const group = document.getElementById('chat-bubble-group');
    const middle = document.getElementById('chat-bubble-middle');
    const css = getComputedStyle(middle);
    const corners = () => [css.borderTopLeftRadius, css.borderBottomLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius];
    const ltr = corners();
    group.dir = 'rtl';
    const rtl = corners();
    group.removeAttribute('dir');
    const wide = document.getElementById('chat-bubble-wide');
    const wideCss = getComputedStyle(wide);
    const avatar = group.querySelector('.astryx-chat-message__avatar');
    const name = group.querySelector('[data-chat-name]');
    return {ltr, rtl, fits: wide.offsetWidth === wide.parentElement.clientWidth, cap: wideCss.maxWidth,
      ghost: [wideCss.paddingBlockStart, wideCss.paddingInlineStart, wideCss.backgroundColor],
      avatarOffset: avatar.getBoundingClientRect().top - group.getBoundingClientRect().top,
      nameHeight: name.getBoundingClientRect().height};
  })()`);
  assert.deepEqual(state, {
    ltr: ['4px', '4px', '28px', '28px'], rtl: ['28px', '28px', '4px', '4px'],
    fits: true, cap: 'none', ghost: ['0px', '16px', 'rgba(0, 0, 0, 0)'], avatarOffset: 20, nameHeight: 20,
  });

  const examples = await evaluate(`(() => {
    const bubbleSelector = '.astryx-chat-message-bubble';
    const bubblesIn = selector => [...document.querySelectorAll(selector + ' ' + bubbleSelector)];
    const summarize = bubble => [bubble.dataset.sender, bubble.dataset.variant, bubble.dataset.group ?? null];
    const corners = bubble => {
      const css = getComputedStyle(bubble);
      return [css.borderTopLeftRadius, css.borderBottomLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius];
    };
    const geometry = bubble => {
      const css = getComputedStyle(bubble);
      return [css.paddingBlockStart, css.paddingInlineStart, css.backgroundColor === 'rgba(0, 0, 0, 0)'];
    };
    const density = [...document.querySelectorAll('.chat-bubble-density-example')].map(log => {
      const [first, last, standalone] = log.querySelectorAll(bubbleSelector);
      const css = getComputedStyle(standalone);
      return {
        density: log.dataset.density,
        inherited: [first, last, standalone].every(bubble => bubble.dataset.density === log.dataset.density),
        insets: [css.paddingBlockStart, css.paddingInlineStart],
        corners: corners(standalone),
        gap: Math.round(last.getBoundingClientRect().top - first.getBoundingClientRect().bottom),
        defaultCap: css.maxWidth,
      };
    });
    const [named] = bubblesIn('#chat-bubble-metadata');
    const name = named.previousElementSibling;
    const metadata = named.nextElementSibling;
    const inset = el => getComputedStyle(el).paddingInlineStart;
    const [, reply, wide] = bubblesIn('#chat-bubble-custom-content');
    const card = wide.querySelector('.astryx-clickable-card');
    // Slots are siblings of the painting root; verify ownership, not just text presence.
    const slotsIn = selector => [...document.querySelectorAll(selector + ' .astryx-chat-message__body')].map(content => {
      const bubbles = [...content.querySelectorAll(bubbleSelector)];
      const names = [...content.querySelectorAll('.astryx-chat-message-bubble__name')];
      const metadata = [...content.querySelectorAll('.astryx-chat-message-bubble__metadata')];
      return {
        groups: bubbles.map(bubble => bubble.dataset.group ?? null),
        names: names.length,
        metadata: metadata.length,
        firstName: names.every(name => name.nextElementSibling === bubbles[0]),
        lastMetadata: metadata.every(slot => slot.previousElementSibling === bubbles.at(-1)),
        timestamps: metadata.flatMap(slot => [...slot.querySelectorAll('time')].map(time => time.getAttribute('datetime'))),
      };
    });
    return {
      groupingSlots: slotsIn('#chat-bubble-grouping'),
      metadataSlots: slotsIn('#chat-bubble-metadata'),
      showcaseSlots: slotsIn('#chat-bubble-showcase'),
      showcase: bubblesIn('#chat-bubble-showcase').map(summarize),
      variants: ['filled', 'ghost'].map(variant =>
        bubblesIn('#chat-bubble-variants-' + variant).map(bubble => [...summarize(bubble), ...geometry(bubble)])),
      grouping: bubblesIn('#chat-bubble-grouping').map(corners),
      density,
      metadata: [name.textContent.trim(), !!metadata.querySelector('time[datetime]'), inset(name), inset(named), inset(metadata)],
      artifact: {
        label: card.querySelector('button').getAttribute('aria-label'),
        inlineAligned: Math.abs(card.getBoundingClientRect().left - reply.getBoundingClientRect().left - parseFloat(inset(reply))) < 1,
        hasTimestamp: !!wide.nextElementSibling.querySelector('time[datetime]'),
      },
    };
  })()`);
  const slots = (groups, names, timestamp) => ({
    groups, names, metadata: 1, firstName: true, lastMetadata: true, timestamps: [timestamp],
  });
  assert.deepEqual(examples.groupingSlots, [
    slots(['first', 'middle', 'last'], 1, '2026-04-10T10:45:00Z'),
    slots(['first', 'last'], 0, '2026-04-10T10:46:00Z'),
  ]);
  assert.deepEqual(examples.metadataSlots, [
    slots([null], 1, '2026-04-10T09:15:00Z'),
    slots([null], 0, '2026-04-10T09:16:00Z'),
  ]);
  assert.deepEqual(examples.showcaseSlots, [
    slots(['first', 'last'], 0, '2026-04-10T09:15:00Z'),
    slots([null], 0, '2026-04-10T09:16:00Z'),
  ]);
  assert.deepEqual(examples.showcase, [
    ['user', 'filled', 'first'], ['user', 'filled', 'last'], ['assistant', 'ghost', null],
  ]);
  assert.deepEqual(examples.variants, [
    [['user', 'filled', null, '12px', '16px', false], ['assistant', 'filled', null, '12px', '16px', false]],
    [['user', 'ghost', null, '0px', '16px', true], ['assistant', 'ghost', null, '0px', '16px', true]],
  ]);
  assert.deepEqual(examples.grouping, [
    ['28px', '4px', '28px', '28px'], ['4px', '4px', '28px', '28px'], ['4px', '28px', '28px', '28px'],
    ['28px', '28px', '28px', '4px'], ['28px', '28px', '4px', '28px'],
  ]);
  assert.deepEqual(examples.density.map(({density, inherited, insets, corners, gap}) =>
    [density, inherited, insets, corners, gap]), [
    ['compact', true, ['12px', '16px'], Array(4).fill('12px'), 2],
    ['balanced', true, ['12px', '16px'], Array(4).fill('28px'), 4],
    ['spacious', true, ['16px', '20px'], Array(4).fill('28px'), 6],
  ]);
  for (const {defaultCap} of examples.density) assert.match(defaultCap, /^max\(80%,\s*280px\)$/);
  assert.deepEqual(examples.metadata, ['Agent', true, '16px', '16px', '16px']);
  assert.deepEqual(examples.artifact, {label: 'Open Q3 performance report', inlineAligned: true, hasTimestamp: true});

  const reflow = await evaluate(`(() => {
    const fixture = document.getElementById('chat-bubble-narrow');
    const name = fixture.querySelector('[data-chat-name]');
    const metadata = fixture.querySelector('.astryx-chat-message-bubble__metadata');
    const lineCount = element => {
      const range = document.createRange();
      range.selectNodeContents(element);
      return range.getClientRects().length;
    };
    return {
      width: fixture.clientWidth,
      fits: [fixture, name, metadata].every(element => element.scrollWidth <= element.clientWidth),
      nameFitsVertically: name.scrollHeight <= name.clientHeight,
      nameGrows: name.clientHeight > ${state.nameHeight},
      nameWraps: lineCount(name) > 1,
      metadataWraps: lineCount(metadata) > 1,
    };
  })()`);
  assert.deepEqual(reflow, {
    width: 320, fits: true, nameFitsVertically: true, nameGrows: true, nameWraps: true, metadataWraps: true,
  });
  assert.deepEqual(exceptions, []);
  console.log('ChatMessageBubble: six catalog examples, RTL corners, avatar offset and narrow slot reflow passed');
});
