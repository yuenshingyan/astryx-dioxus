import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8305'});
  const workflow = `document.querySelector('#carousel-examples [aria-label="Workflow steps"][role="region"]')`;
  const scroller = `${workflow}?.querySelector('.astryx-carousel__scroller')`;
  const navigation = `document.querySelector('#carousel-examples [aria-label="Navigation example"][role="region"]')`;
  const navScroll = `${navigation}?.querySelector('.astryx-carousel__scroller')`;
  const next = `${navigation}?.querySelector('[data-carousel-step=next]')`;
  const previous = `${navigation}?.querySelector('[data-carousel-step=previous]')`;
  await waitFor(`${scroller}?.tabIndex === 0 && ${next}?.hidden === false`);
  assert.equal(await evaluate(`getComputedStyle(${scroller}).scrollSnapType`), 'inline mandatory');
  assert.equal(await evaluate(`${workflow}.querySelectorAll('button').length`), 0);
  const mask = target => `getComputedStyle(${target}).maskImage`;
  const noFade = `document.querySelector('[aria-label="No fade example"] .astryx-carousel__scroller')`;
  await waitFor(`${noFade}.tabIndex === 0 && ${mask(scroller)}.startsWith('linear-gradient(to left')`);
  assert.match(await evaluate(mask(navScroll)), /^linear-gradient\(to right/);
  assert.equal(await evaluate(mask(noFade)), 'none');
  assert.equal(await evaluate(`getComputedStyle(${noFade}).scrollSnapType`), 'none');
  await send('Emulation.setEmulatedMedia', {features: [{name:'forced-colors', value:'active'}, {name:'prefers-reduced-motion', value:'reduce'}]});
  await waitFor(`${mask(scroller)} === 'none'`);
  await send('Emulation.setEmulatedMedia', {features: [{name:'prefers-reduced-motion', value:'reduce'}]});
  await waitFor(`${mask(scroller)} !== 'none'`);
  for (const [label, first, last] of [
    ['Workflow steps', 'Design', 'Monitor'],
    ['Feature cards', 'Design System', 'Contributing'],
    ['Team members', 'Alice Chen', 'Gina Wilson'],
  ]) {
    const row = `document.querySelector('#carousel-examples [role="region"][aria-label="${label}"]')`;
    const strip = `${row}.querySelector('.astryx-carousel__scroller')`;
    assert.deepEqual(await evaluate(`Array.from(${strip}.children, item => item.getAttribute('aria-label'))`),
      Array.from({length: 5}, (_, index) => `Slide ${index + 1} of 5`));
    assert.ok((await evaluate(`${strip}.firstElementChild.textContent`)).includes(first));
    assert.ok((await evaluate(`${strip}.lastElementChild.textContent`)).includes(last));
    assert.equal(await evaluate(`getComputedStyle(${strip}).scrollSnapType`), 'inline mandatory');
    assert.equal(await evaluate(`getComputedStyle(${strip}.firstElementChild).scrollSnapAlign`), 'start');
    if (label !== 'Workflow steps') {
      await waitFor(`!${row}.querySelector('[data-carousel-step=next]').hidden && ${mask(strip)} !== 'none'`);
    }
    if (label === 'Team members') {
      const offset = `${strip}.children[1].getBoundingClientRect().left - ${strip}.getBoundingClientRect().left`;
      await evaluate(`${strip}.scrollBy({left: ${offset} + 12, behavior: 'instant'})`);
      await waitFor(`Math.abs(${offset}) <= 1`);
    }
  }

  // SSR covers prop-to-token mapping; this checks the mounted CSS geometry and actual
  // native snap settling for every documented padding, independently of the handle.
  const spacing = [['0', 0], ['0-5', 2], ['1', 4], ['1-5', 6], ['2', 8],
    ['3', 12], ['4', 16], ['5', 20], ['6', 24], ['8', 32], ['10', 40]];
  const savedStyle = await evaluate(`${workflow}.getAttribute('style')`);
  for (const [token, pixels] of spacing.slice(0, 7)) {
    await evaluate(`${workflow}.style.setProperty('--_carousel-gap', 'var(--spacing-${token})')`);
    assert.equal(await evaluate(`getComputedStyle(${scroller}).columnGap`), `${pixels}px`);
    const geometry = await evaluate(`(() => {
      const [a, b] = ${scroller}.children;
      const first = a.getBoundingClientRect(), second = b.getBoundingClientRect();
      return {gap: second.left - first.right, top: second.top - first.top};
    })()`);
    assert.ok(Math.abs(geometry.gap - pixels) <= 1, `horizontal gap ${token}: ${JSON.stringify(geometry)}`);
    assert.equal(geometry.top, 0, `horizontal row ${token}`);
  }
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${workflow}.dir = '${direction}'`);
    for (const [token, pixels] of spacing) {
      await evaluate(`${workflow}.style.setProperty('--_carousel-padding', 'var(--spacing-${token})')`);
      for (const property of ['paddingInlineStart', 'paddingInlineEnd', 'scrollPaddingInlineStart', 'scrollPaddingInlineEnd']) {
        assert.equal(await evaluate(`getComputedStyle(${scroller})['${property}']`), `${pixels}px`, `${direction} ${token} ${property}`);
      }
      // Start each case at the inline start: changing padding can re-snap the
      // previously selected slide, so cases must not inherit its scroll position.
      await evaluate(`${scroller}.scrollTo({left: 0, behavior: 'instant'})`);
      await waitFor(`Math.abs(${scroller}.scrollLeft) <= 1`);
      const alignment = `(() => {
        const row = ${scroller}, item = row.children[1].getBoundingClientRect();
        const viewport = row.getBoundingClientRect();
        return ${direction === 'rtl' ? 'viewport.right - item.right' : 'item.left - viewport.left'};
      })()`;
      await evaluate(`(() => {
        const row = ${scroller};
        const delta = (${alignment} - ${pixels}) * ${direction === 'rtl' ? -1 : 1};
        // Use an intended end position, not scrollBy's intended direction. A
        // directional request from an already selected stop can skip that stop.
        // Native snap must correct this off-stop target to the padded start.
        row.scrollTo({left: row.scrollLeft + delta + ${direction === 'rtl' ? -11 : 11}, behavior: 'instant'});
      })()`);
      await waitFor(`Math.abs(${alignment} - ${pixels}) <= 1`);
    }
  }
  await evaluate(`${workflow}.removeAttribute('dir'); ${workflow}.setAttribute('style', ${JSON.stringify(savedStyle)}); ${scroller}.scrollTo({left: 0, behavior: 'instant'})`);
  await waitFor(`Math.abs(${scroller}.scrollLeft) <= 1`);

  const loop = `document.querySelector('#carousel-loop-example [role="region"]')`;
  const loopScroll = `${loop}.querySelector('.astryx-carousel__scroller')`;
  const loopNext = `${loop}.querySelector('[data-carousel-step=next]')`;
  const loopPrevious = `${loop}.querySelector('[data-carousel-step=previous]')`;
  const jump = `document.querySelector('#carousel-loop-example > button')`;
  await waitFor(`!${jump}.disabled && !${loopPrevious}.hidden && !${loopNext}.hidden`);
  assert.equal(await evaluate(`getComputedStyle(${loopScroll}).columnGap`), '4px');
  assert.equal(await evaluate(`getComputedStyle(${loopScroll}).paddingInlineStart`), '8px');
  assert.equal(await evaluate(`getComputedStyle(${loopScroll}).scrollPaddingInlineStart`), '8px');
  await evaluate(`${loopPrevious}.click()`);
  await waitFor(`Math.abs(${loopScroll}.scrollWidth - ${loopScroll}.clientWidth - ${loopScroll}.scrollLeft) <= 1`);
  assert.equal(await evaluate(`${loopPrevious}.hidden || ${loopNext}.hidden`), false);
  await evaluate(`${loopNext}.click()`);
  await waitFor(`Math.abs(${loopScroll}.scrollLeft) <= 1`);
  await evaluate(`${jump}.click()`);
  await waitFor(`Math.abs(${loopScroll}.children[1].getBoundingClientRect().left - ${loopScroll}.getBoundingClientRect().left - 8) <= 1`);
  assert.equal(await evaluate(`${loopPrevious}.hidden || ${loopNext}.hidden`), false);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'region' && node.name?.value === 'Carousel'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'region' && node.name?.value === 'Workflow steps'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Slide 5 of 5'));
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${jump}.focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Tab', code:'Tab', windowsVirtualKeyCode:9});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Tab', code:'Tab', windowsVirtualKeyCode:9});
  assert.equal(await evaluate(`document.activeElement === ${loopScroll}`), true);
  await evaluate(`${scroller}.focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:'ArrowRight', code:'ArrowRight', windowsVirtualKeyCode:39});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:'ArrowRight', code:'ArrowRight', windowsVirtualKeyCode:39});
  await waitFor(`${scroller}.scrollLeft > 1 && ${scroller}.hasAttribute('data-overflow-start')`);
  assert.match(await evaluate(mask(scroller)), /100%/);
  assert.equal(await evaluate(`getComputedStyle(${workflow}).outlineStyle`), 'solid');
  assert.equal(await evaluate(`${previous}.hidden`), true);
  await evaluate(`${next}.focus(); ${next}.click()`);
  await waitFor(`${navScroll}.scrollLeft < 0 && !${previous}.hidden`);
  await evaluate(`${next}.click(); ${next}.click()`);
  await waitFor(`${next}.hidden && document.activeElement === ${navScroll}`);
  assert.match(await evaluate(mask(navScroll)), /^linear-gradient\(to left/);
  await evaluate(`${navigation}.parentElement.style.width = '720px'`);
  await waitFor(`${navScroll}.tabIndex === -1 && ${previous}.hidden && ${next}.hidden`);
  assert.equal(await evaluate(mask(navScroll)), 'none');
  assert.deepEqual(exceptions, []);
  console.log('Carousel: named arrangements, padded snap, looped and indexed navigation, keyboard access, RTL controls, fades and resize passed');
});
