import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8188'});
  const root = `document.getElementById('chat-layout-main')`;
  const atEnd = `${root}.scrollHeight - ${root}.clientHeight - ${root}.scrollTop <= 1`;
  const pill = `${root}.querySelector('.astryx-chat-layout-scroll-button')`;
  const isExpanded = `${pill}.hasAttribute('data-expanded')`;
  const unreadLabel = `${pill}.querySelector('button').textContent.trim() === 'New messages'`;
  await waitFor(`!!${root} && ${root}.scrollTop > 0 && ${atEnd}`);
  assert.deepEqual(await evaluate(`(() => {
    const panel = document.getElementById('chat-layout-panel');
    const dock = ${root}.querySelector('.astryx-chat-layout__dock');
    return [panel.scrollHeight === panel.clientHeight, getComputedStyle(dock).position, Math.abs(dock.getBoundingClientRect().bottom - ${root}.getBoundingClientRect().bottom) <= 1];
  })()`), [true, 'sticky', true]);
  await evaluate(`${root}.scrollTop -= 24`);
  await waitFor(`${root}.style.overflowAnchor !== 'none'`);
  assert.equal(await evaluate(`${pill}.inert`), true);
  await evaluate(`${root}.scrollTop = 0`);
  await waitFor(`!${pill}.inert && !${isExpanded}`);
  const add = `${root}.querySelector('.astryx-chat-layout__composer button')`;
  // Simulate a streaming reply growing without appending a new message.
  assert.equal(await evaluate(`(async () => {
    const last = Array.from(${root}.querySelectorAll('article')).at(-1);
    last.style.paddingBlockEnd = '40px';
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const isExpanded = ${isExpanded};
    last.style.removeProperty('padding-block-end');
    return isExpanded;
  })()`), false);
  await evaluate(`${add}.click()`);
  await waitFor(`${root}.querySelectorAll('article').length === 13 && ${isExpanded} && ${unreadLabel}`);
  assert.equal(await evaluate(`${root}.scrollTop`), 0);
  // The unread action stays available even inside the compact icon's 100px threshold.
  await evaluate(`(async () => {
    ${root}.scrollTop = ${root}.scrollHeight - ${root}.clientHeight - 24;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  })()`);
  await waitFor(`Math.abs(${root}.scrollHeight - ${root}.clientHeight - ${root}.scrollTop - 24) <= 1`);
  assert.equal(await evaluate(`!${pill}.inert && ${unreadLabel}`), true);
  await evaluate(`${pill}.querySelector('button').focus({preventScroll:true})`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${pill}.inert && !${isExpanded} && ${atEnd}`);
  assert.equal(await evaluate(`document.activeElement.getAttribute('role')`), 'log');
  await evaluate(`${add}.click()`);
  await waitFor(`${root}.querySelectorAll('article').length === 14 && ${atEnd}`);
  await evaluate(`${root}.scrollTop = 0`);
  await waitFor(`!${pill}.inert && !${isExpanded}`);
  await evaluate(`${pill}.querySelector('button').click()`);
  await waitFor(`${pill}.inert && ${atEnd}`);
  const showcase = `document.getElementById('chat-layout-showcase')`;
  assert.deepEqual(await evaluate(`(() => {
    const cases = [${root}, document.getElementById('chat-layout-panel'), document.getElementById('chat-layout-empty')];
    return cases.map(layout => {
      const area = getComputedStyle(layout.querySelector('.astryx-chat-layout__messages'));
      const composer = getComputedStyle(layout.querySelector('.astryx-chat-layout__composer'));
      const blur = getComputedStyle(layout.querySelector('.astryx-chat-layout__blur'));
      const inner = getComputedStyle(layout.querySelector('.astryx-chat-layout__composer-inner'));
      return [layout.dataset.density, area.maxWidth, area.paddingInlineStart,
        composer.paddingInlineStart, composer.paddingBlockEnd, blur.height, blur.backdropFilter,
        inner.maxWidth, blur.maskImage, area.position, area.flexGrow, area.flexShrink];
    });
  })()`), [
    ['balanced', '100%', '0px', '12px', '12px', '100px', 'blur(12px)',
      '100%', 'linear-gradient(rgba(0, 0, 0, 0), rgb(0, 0, 0) 36px)', 'static', '1', '0'],
    ['compact', '100%', '0px', '8px', '8px', '80px', 'blur(12px)',
      '100%', 'linear-gradient(rgba(0, 0, 0, 0), rgb(0, 0, 0) 24px)', 'static', '1', '0'],
    ['spacious', '800px', '16px', '16px', '12px', '120px', 'blur(12px)',
      '800px', 'linear-gradient(rgba(0, 0, 0, 0), rgb(0, 0, 0) 48px)', 'static', '1', '0'],
  ]);
  assert.equal(await evaluate(`(() => {
    const layout = document.getElementById('chat-layout-empty');
    const empty = layout.querySelector('.astryx-chat-layout__empty').getBoundingClientRect();
    const prompt = layout.querySelector('p').getBoundingClientRect();
    return Math.abs((empty.top + empty.bottom) - (prompt.top + prompt.bottom)) <= 1;
  })()`), true);
  const start = `document.getElementById('chat-layout-start')`;
  const {x, y} = await evaluate(`(() => {
    ${start}.scrollIntoView({block: 'center'});
    const rect = ${start}.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', x, y, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', x, y, button: 'left', clickCount: 1});
  const emptyExample = `document.getElementById('chat-layout-empty')`;
  await waitFor(`${emptyExample}.textContent.includes('How can I help?')`);
  assert.equal(await evaluate(`!!${emptyExample}.querySelector('.astryx-chat-layout__empty, .astryx-chat-layout-scroll-button')`), false);

  assert.equal(await evaluate(`${showcase}.textContent.includes('/review the changes in this file') && ${showcase}.textContent.includes('Reading the file now...')`), true);
  assert.equal(await evaluate(`${showcase}.parentElement.style.height`), '100dvh');
  // Resize down AND back up: verifies dynamic height rather than an initial fit.
  // This is viewport emulation, not a real mobile-toolbar/device check.
  for (const height of [740, 600, 740]) {
    await send('Emulation.setDeviceMetricsOverride', {width: 390, height, deviceScaleFactor: 1, mobile: false});
    await waitFor(`${showcase}.clientHeight === ${height}`);
    await evaluate(`${showcase}.parentElement.scrollIntoView({block: 'start'})`);
    assert.equal(await evaluate(`(() => {
      const layout = ${showcase}.getBoundingClientRect();
      const composer = ${showcase}.querySelector('.astryx-chat-layout__composer').getBoundingClientRect();
      return Math.abs(layout.top) <= 1 && Math.abs(layout.bottom - innerHeight) <= 1
        && composer.top >= 0 && composer.bottom <= innerHeight + 1;
    })()`), true, `100dvh composer must remain visible at 390 × ${height}`);
    assert.deepEqual(await evaluate(`(() => {
      const panel = document.getElementById('chat-layout-panel');
      const host = panel.parentElement;
      // The 600px content box has a separate 1px border on each edge.
      // Measuring the border box would incorrectly expect 600 instead of 602.
      return [panel.dataset.density, host.clientHeight,
        host.getBoundingClientRect().width <= 390,
        panel.clientWidth <= host.clientWidth,
        panel.querySelectorAll('article').length,
        [...panel.querySelectorAll('article')].every(node => node.dataset.density === 'compact'),
        !!panel.querySelector('.astryx-chat-composer')];
    })()`), ['compact', 600, true, true, 4, true, true],
    'Panel View retains compact conversation and composer at narrow width');
  }

  const parent = `document.getElementById('chat-layout-transcript-host')`;
  const page = `document.scrollingElement`;
  const selectMode = mode => evaluate(`(() => {
    const select = document.getElementById('chat-layout-scroll-target');
    select.value = ${JSON.stringify(mode)};
    select.dispatchEvent(new Event('change', {bubbles: true}));
  })()`);
  const isFollowing = scroller => `${scroller}.style.overflowAnchor === 'none'`;
  const distance = scroller => `${scroller}.scrollHeight - ${scroller}.clientHeight - ${scroller}.scrollTop`;
  const addReply = async count => {
    await evaluate(`${add}.click()`);
    await waitFor(`${root}.querySelectorAll('article').length === ${count}`);
  };
  let count = 14;
  for (const [mode, scroller] of [['ancestor', parent], ['document', page]]) {
    await selectMode(mode);
    await waitFor(`${isFollowing(scroller)} && ${scroller}.scrollTop > 0 && ${distance(scroller)} <= 1`);
    assert.deepEqual(await evaluate(`(() => {
      const dock = ${root}.querySelector('.astryx-chat-layout__dock');
      const area = ${root}.querySelector('.astryx-chat-layout__messages');
      return [${root}.scrollTop, getComputedStyle(dock).position,
        Math.abs(dock.getBoundingClientRect().bottom - innerHeight) <= 1,
        parseFloat(area.style.getPropertyValue('--_chat-dock-room')) === dock.offsetHeight];
    })()`), [0, 'fixed', true, true]);
    await addReply(++count);
    await waitFor(`${distance(scroller)} <= 1`);
    await evaluate(`${scroller}.scrollTop = 0`);
    await waitFor(`!${pill}.inert`);
    await addReply(++count);
    await waitFor(`${isExpanded} && ${unreadLabel}`);
    assert.equal(await evaluate(`${scroller}.scrollTop`), 0);
    await evaluate(`${pill}.querySelector('button').click()`);
    await waitFor(`${pill}.inert && !${isExpanded} && ${distance(scroller)} <= 1`);
    await selectMode('root');
    await waitFor(`!(${isFollowing(scroller)}) && ${isFollowing(root)} && ${atEnd}`);
  }
  // The old target no longer responds to transcript growth after switching.
  await evaluate(`${page}.scrollTop = 0`);
  await addReply(++count);
  await waitFor(atEnd);
  assert.equal(await evaluate(`${page}.scrollTop`), 0);

  assert.deepEqual(exceptions, []);
  console.log('ChatLayout: density, slots, viewport sizing, unread actions, transcript growth and scroll targets passed');
});
