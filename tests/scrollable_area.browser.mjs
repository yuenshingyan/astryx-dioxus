import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8142'});
  await send('Page.bringToFront');
  const get = id => `document.getElementById('scroll-area-${id}')`;
  await waitFor(`['block', 'inline', 'both', 'pass', 'hold', 'allow', 'contain', 'change'].every(id =>
    document.getElementById('scroll-area-' + id)?.hasAttribute('data-overflow-x'))`);
  assert.deepEqual(await evaluate(`['block','inline','both','pass','hold','allow','contain'].map(id => {
    const el = document.getElementById('scroll-area-' + id), css = getComputedStyle(el);
    return [css.overflowX, css.overflowY, css.overscrollBehaviorY, el.getAttribute('tabindex')];
  })`), [
    ['hidden','auto','auto','0'], ['auto','hidden','auto','0'], ['auto','auto','auto','0'],
    ['clip','clip','auto',null], ['hidden','auto','auto',null], ['hidden','auto','auto','0'], ['hidden','auto','contain','0'],
  ]);
  assert.equal(await evaluate(`(() => {
    const viewport = ${get('block')};
    const heading = viewport.querySelector('h3');
    const start = heading.getBoundingClientRect().top;
    viewport.scrollTop = 100;
    return viewport.scrollTop > 0 && heading.getBoundingClientRect().top < start;
  })()`), true);
  const rail = await evaluate(`(() => {
    const viewport = ${get('inline')};
    const content = viewport.querySelector(':scope > [data-scroll-content]');
    const card = document.getElementById('scroll-area-rail-card');
    const heading = document.getElementById('scroll-area-rail-heading');
    const first = content.querySelector('.astryx-card');
    const outer = card.getBoundingClientRect();
    const bounds = viewport.getBoundingClientRect();
    const cardStyle = getComputedStyle(card);
    const contentStyle = getComputedStyle(content);
    return {
      leftGap: bounds.left - outer.left - parseFloat(cardStyle.borderLeftWidth),
      rightGap: outer.right - bounds.right - parseFloat(cardStyle.borderRightWidth),
      headingDelta: first.getBoundingClientRect().left - heading.getBoundingClientRect().left,
      border: parseFloat(cardStyle.borderLeftWidth),
      firstWidth: first.getBoundingClientRect().width,
      blockStart: contentStyle.paddingBlockStart,
      blockEnd: contentStyle.paddingBlockEnd,
      inlineEnd: contentStyle.paddingInlineEnd,
      overflow: viewport.scrollWidth - viewport.clientWidth,
    };
  })()`);
  assert.ok(Math.abs(rail.leftGap) < 1 && Math.abs(rail.rightGap) < 1, JSON.stringify(rail));
  // The Rust Card subtracts its border when publishing insets; rail content uses the full spacing step.
  assert.ok(Math.abs(rail.headingDelta) <= rail.border + 0.5, JSON.stringify(rail));
  assert.equal(rail.firstWidth, 170);
  assert.ok(parseFloat(rail.blockStart) > 0 && parseFloat(rail.blockStart) < parseFloat(rail.blockEnd));
  assert.equal(rail.blockEnd, rail.inlineEnd);
  assert.ok(rail.overflow > 0);
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${get('inline')};
    const content = viewport.querySelector('[data-scroll-content]');
    const padding = () => {
      const css = getComputedStyle(content);
      return [css.paddingInlineStart, css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd];
    };
    const bleedPadding = padding();
    const bleedWidth = viewport.getBoundingClientRect().width;
    viewport.classList.remove('astryx-scrollable-area--full-bleed');
    const insetPadding = padding();
    const insetWidth = viewport.getBoundingClientRect().width;
    viewport.classList.add('astryx-scrollable-area--full-bleed');
    return [JSON.stringify(bleedPadding) === JSON.stringify(insetPadding), bleedWidth > insetWidth];
  })()`), [true, true], 'bleed expands only the viewport, preserving all four content padding edges');
  await evaluate(`document.querySelector('#scroll-area-rail-card a').focus()`);
  const pressKey = async (key, code) => {
    const event = {key, code: key, windowsVirtualKeyCode: code};
    await send('Input.dispatchKeyEvent', {type: 'rawKeyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  await pressKey('Tab', 9);
  assert.equal(await evaluate(`document.activeElement === ${get('inline')}`), true);
  await pressKey('ArrowRight', 39);
  await waitFor(`${get('inline')}.scrollLeft > 0`);
  const {viewportType, contentType, supportsScrollState} = await evaluate(`(() => {
    const viewport = ${get('both')};
    const content = viewport.querySelector(':scope > [data-scroll-content]');
    const containerType = el => getComputedStyle(el).getPropertyValue('container-type') || 'normal';
    return {
      viewportType: containerType(viewport),
      contentType: containerType(content),
      supportsScrollState: CSS.supports('container-type', 'scroll-state'),
    };
  })()`);
  assert.equal(viewportType, supportsScrollState ? 'scroll-state' : 'normal');
  assert.equal(contentType, 'normal');
  await evaluate(`${get('both')}.scrollTo(10000, 10000)`);
  await waitFor(`${get('both')}.dataset.scrollBlockEnd === 'true' && ${get('both')}.dataset.scrollInlineEnd === 'true'`);
  assert.equal(await evaluate(`${get('inline')}.getAttribute('aria-label')`), 'Recently opened files');
  assert.equal(await evaluate(`${get('pass')}.getAttribute('aria-label')`), null);
  assert.equal(await evaluate(`${get('hold')}.getAttribute('aria-label')`), null);
  assert.equal(await evaluate(`${get('change')}.getAttribute('aria-label')`), 'Changing files');
  // Viewport styling must not defeat the configured policy or contain an inactive axis.
  await evaluate(`${get('allow')}.style.overscrollBehavior = 'contain'; ${get('change')}.style.overscrollBehavior = 'none'`);
  const overscroll = viewport => evaluate(`(() => {
    const css = getComputedStyle(${get(viewport)});
    return [css.overscrollBehaviorX, css.overscrollBehaviorY];
  })()`);
  assert.deepEqual(await overscroll('allow'), ['auto', 'auto']);
  assert.deepEqual(await overscroll('change'), ['auto', 'contain']);
  await evaluate(`${get('change')}.focus(); document.getElementById('scroll-area-toggle').click()`);
  await waitFor(`${get('change')}.getAttribute('tabindex') === '-1'`);
  assert.equal(await evaluate(`document.activeElement === ${get('change')}`), true);
  assert.equal(await evaluate(`${get('change')}.getAttribute('aria-label')`), null);
  assert.deepEqual(await overscroll('change'), ['auto', 'auto']);
  await evaluate(`${get('change')}.blur()`);
  await waitFor(`!${get('change')}.hasAttribute('tabindex')`);
  await evaluate(`${get('inline')}.setAttribute('dir', 'rtl'); ${get('inline')}.scrollLeft = -100000`);
  await waitFor(`${get('inline')}.dataset.scrollInlineEnd === 'true' && ${get('inline')}.scrollLeft < 0`);
  await evaluate(`(() => {
    const el = ${get('change')};
    el.style.writingMode = 'vertical-rl';
    el.querySelector('[data-scroll-content] > div').style.width = '480px';
  })()`);
  await waitFor(`${get('change')}.dataset.scrollableBlock === 'true' && getComputedStyle(${get('change')}).overflowX === 'auto'`);
  assert.equal(await evaluate(`getComputedStyle(${get('change')}).overflowY`), 'hidden');
  assert.equal(await evaluate(`${get('change')}.getAttribute('aria-label')`), 'Changing files');
  assert.deepEqual(await overscroll('change'), ['contain', 'auto']);

  await waitFor(`${get('catalog-board')}?.dataset.scrollableBlock === 'true' && ${get('catalog-board')}.dataset.scrollableInline === 'true'`);
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${get('catalog-board')};
    const heading = viewport.querySelector('h3');
    const before = heading.getBoundingClientRect();
    viewport.scrollTo(10000, 10000);
    const after = heading.getBoundingClientRect();
    return [viewport.scrollLeft > 0, viewport.scrollTop > 0, after.left < before.left, after.top < before.top];
  })()`), [true, true, true, true]);

  await waitFor(`${get('catalog-sticky')}?.dataset.scrollableBlock === 'true' &&
    ${get('catalog-passthrough')}?.dataset.scrollableBlock === 'true' &&
    ${get('catalog-hold')}?.dataset.overflowY === 'auto'`);
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${get('catalog-sticky')};
    const first = viewport.querySelector('section');
    const label = first.firstElementChild;
    const top = viewport.getBoundingClientRect().top;
    viewport.scrollTop = label.getBoundingClientRect().top - top + 16;
    const pins = Math.abs(label.getBoundingClientRect().top - top) <= 1;
    viewport.scrollTop += first.getBoundingClientRect().bottom - top - label.offsetHeight + 12;
    return [pins, label.getBoundingClientRect().top < top - 1];
  })()`), [true, true], 'first section label pins, then leaves with its section');
  assert.deepEqual(await evaluate(`(() => {
    const viewport = ${get('catalog-passthrough')};
    const pass = ${get('catalog-pass')};
    const hold = ${get('catalog-hold')};
    const label = area => area.querySelector('[data-scroll-content]').firstElementChild;
    const top = viewport.getBoundingClientRect().top;
    viewport.scrollTop = pass.getBoundingClientRect().top - top + 16;
    const passes = Math.abs(label(pass).getBoundingClientRect().top - top) <= 1;
    viewport.scrollTop += hold.getBoundingClientRect().top - top + 16;
    const holds = label(hold).getBoundingClientRect().top < top - 1 &&
      Math.abs(label(hold).getBoundingClientRect().top - hold.getBoundingClientRect().top) <= 1;
    return [passes, holds];
  })()`), [true, true], 'fitting inner sections differ in sticky ownership');
  assert.deepEqual(exceptions, []);
  console.log('ScrollableArea: native scrolling, logical edges, focus, bleed, overscroll CSS, and sticky geometry passed');
});
