import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8305'});
  const fixture = `document.querySelector('#carousel-handle-example')`;
  const row = `${fixture}.querySelector('[role=region]')`;
  const strip = `${row}.querySelector('.astryx-carousel__scroller')`;
  const action = name => `${fixture}.querySelector('[data-action="${name}"]')`;
  const click = async name => { await evaluate(`${action(name)}.click()`); };
  const query = async (previous, next) => {
    const count = await evaluate(`Number(${fixture}.querySelector('output').dataset.queryCount)`);
    await click('query');
    await waitFor(`Number(${fixture}.querySelector('output').dataset.queryCount) === ${count + 1}`);
    assert.equal(await evaluate(`${fixture}.querySelector('output').textContent`), `previous=${previous};next=${next}`);
  };
  await waitFor(`document.querySelector('#carousel-handle-example [data-action=query]')`);
  await waitFor(`!${action('query')}.disabled && ${strip}.tabIndex === 0`);

  // These controls call the public Rust handle, not a synthetic request event.
  for (const direction of ['ltr', 'rtl']) {
    const sign = direction === 'ltr' ? 1 : -1;
    await evaluate(`${row}.dir = '${direction}'; ${strip}.scrollTo({left: 0, behavior: 'instant'})`);
    await waitFor(`Math.abs(${strip}.scrollLeft) <= 1`);
    await query(false, true);
    await click('next');
    await waitFor(`${strip}.scrollLeft * ${sign} > 1`);
    await query(true, true);
    await click('previous');
    await waitFor(`Math.abs(${strip}.scrollLeft) <= 1`);
    await query(false, true);
    const pageBefore = await evaluate('[scrollX, scrollY]');
    await click('index');
    const alignment = direction === 'ltr'
      ? `${strip}.children[1].getBoundingClientRect().left - ${strip}.getBoundingClientRect().left`
      : `${strip}.getBoundingClientRect().right - ${strip}.children[1].getBoundingClientRect().right`;
    await waitFor(`Math.abs((${alignment}) - 8) <= 1`);
    assert.deepEqual(await evaluate('[scrollX, scrollY]'), pageBefore, 'indexed navigation leaves the page fixed');
    await click('last');
    await waitFor(`Math.abs(Math.abs(${strip}.scrollLeft) - (${strip}.scrollWidth - ${strip}.clientWidth)) <= 1`);
    await query(true, false);

    // CDP wheel input exercises native defaults (unlike dispatchEvent). This is
    // automated horizontal-wheel/trackpad-like input, not a physical-device audit.
    await evaluate(`${strip}.scrollIntoView({block: 'center'}); ${strip}.scrollTo({left: 0, behavior: 'instant'})`);
    await waitFor(`Math.abs(${strip}.scrollLeft) <= 1`);
    const point = await evaluate(`(() => {const b = ${strip}.getBoundingClientRect(); return {x:b.left+b.width/2, y:b.top+b.height/2};})()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseWheel', ...point, deltaX: 60 * sign, deltaY: 0});
    await waitFor(`${strip}.scrollLeft * ${sign} > 1`);
    await evaluate(`${strip}.scrollTo({left: 0, behavior: 'instant'})`);
    await waitFor(`Math.abs(${strip}.scrollLeft) <= 1`);
    await send('Input.dispatchMouseEvent', {type: 'mouseWheel', ...point, modifiers: 8, deltaX: 0, deltaY: 60 * sign});
    await waitFor(`${strip}.scrollLeft * ${sign} > 1`);
  }

  const cards = `document.querySelector('#carousel-examples [aria-label="Feature cards"][role=region]')`;
  const cardsStrip = `${cards}.querySelector('.astryx-carousel__scroller')`;
  const previous = `${cards}.querySelector('[data-carousel-step=previous]')`;
  const next = `${cards}.querySelector('[data-carousel-step=next]')`;
  const mask = `getComputedStyle(${cardsStrip}).maskImage`;
  await waitFor(`${cardsStrip}.tabIndex === 0 && ${previous}.hidden && !${next}.hidden`);
  assert.deepEqual(await evaluate(`Array.from(${cardsStrip}.children, item => item.textContent.trim())`), [
    'Design SystemTokens, components, and patterns',
    'DocumentationAPI reference and usage guides',
    'SandboxVisual testing and previews',
    'LibraryComponent and hook information',
    'ContributingOpen source development',
  ], 'all five pinned Cards titles and descriptions in order');
  assert.equal(await evaluate(`getComputedStyle(${cardsStrip}).scrollSnapType`), 'inline mandatory');
  assert.match(await evaluate(mask), /^linear-gradient\(to left/);
  await evaluate(`${cardsStrip}.scrollTo({left: 219, behavior: 'instant'})`);
  await waitFor(`Math.abs(${cardsStrip}.children[1].getBoundingClientRect().left - ${cardsStrip}.getBoundingClientRect().left) <= 1 && !${previous}.hidden && !${next}.hidden`);
  assert.match(await evaluate(mask), /calc\(100% -/);
  await evaluate(`${cardsStrip}.scrollTo({left: ${cardsStrip}.scrollWidth, behavior: 'instant'})`);
  await waitFor(`${next}.hidden && !${previous}.hidden`);
  assert.match(await evaluate(mask), /^linear-gradient\(to right/);
  // A bounded idle observation catches unintended rotation; it is not a claim
  // about elapsed time on physical devices.
  const position = await evaluate(`${cardsStrip}.scrollLeft`);
  await pause(1200);
  assert.equal(await evaluate(`${cardsStrip}.scrollLeft`), position, 'Cards does not advance while idle');
  await evaluate(`${cards}.parentElement.style.maxWidth = 'none'; ${cards}.parentElement.style.width = '1100px'`);
  await waitFor(`${cardsStrip}.tabIndex === -1 && ${previous}.hidden && ${next}.hidden`);
  assert.equal(await evaluate(mask), 'none');

  await evaluate(`${strip}.parentElement.parentElement.style.width = '720px'`);
  await waitFor(`${strip}.tabIndex === -1`);
  await query(false, false);

  // The retained Rust handle must be harmless after its component is removed.
  await click('remove');
  await waitFor(`${fixture}.querySelector('[role=region]') === null`);
  await query(false, false);
  for (const name of ['next', 'previous', 'index', 'last']) await click(name);
  await query(false, false);
  assert.deepEqual(exceptions, []);
  console.log('Carousel closure: mounted handle lifecycle, native wheel defaults, Cards snap/edges/idle/fit passed');
});
