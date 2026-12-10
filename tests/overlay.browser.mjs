import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8176'});
  await waitFor(`document.querySelectorAll('#overlay-examples img').length === 4 && [...document.querySelectorAll('#overlay-examples img')].every(img => img.naturalWidth > 0)`);
  const root = id => `document.getElementById('overlay-${id}')`;
  const scrim = id => `${root(id)}.querySelector(':scope > .astryx-overlay-scrim')`;
  const visibility = id => `getComputedStyle(${scrim(id)}).visibility`;
  const waitForVisibility = (id, value) => waitFor(`${visibility(id)} === '${value}'`);
  const pressControl = id => evaluate(`${root(id)}.click()`);
  const point = (selector, y = 0.5) => evaluate(`(() => {
    const target = ${selector};
    target.scrollIntoView({block: 'center', inline: 'nearest'});
    const rect = target.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height * ${y}};
  })()`);
  const move = at => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...at});
  const tap = async at => {
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [at]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  };

  assert.deepEqual(await evaluate(`[...${root('examples')}.querySelectorAll('h3')].slice(0, 3).map(h => h.textContent)`),
    ['Overlay', 'Overlay — Bottom Strip', 'Overlay — Hover Reveal']);
  assert.deepEqual(await evaluate(`(() => {
    const fill = ${scrim('showcase')};
    const strip = ${scrim('strip')};
    return [fill.offsetHeight === fill.parentElement.clientHeight,
      strip.offsetHeight < strip.parentElement.clientHeight,
      strip.getBoundingClientRect().bottom === strip.parentElement.getBoundingClientRect().bottom,
      fill.querySelector('[data-astryx-media]').dataset.astryxMedia,
      getComputedStyle(fill).transitionDuration];
  })()`), [true, true, true, 'dark', '0s']);
  assert.deepEqual(await evaluate(`['showcase', 'strip', 'focus'].map(id => {
    const root = document.getElementById('overlay-' + id);
    const scrim = root.querySelector(':scope > .astryx-overlay-scrim');
    const hostStyle = getComputedStyle(root);
    const scrimStyle = getComputedStyle(scrim);
    // Chrome versions serialize flex-start/end as either flex-* or flow-*.
    // Canonicalize only those equivalents, and require a flex container below.
    const flexAlignment = value => value === 'flow-start' ? 'flex-start'
      : value === 'flow-end' ? 'flex-end' : value;
    return [hostStyle.position, hostStyle.overflow, scrimStyle.position, scrimStyle.display,
      flexAlignment(scrimStyle.alignItems), flexAlignment(scrimStyle.justifyContent),
      scrim.parentElement === root];
  })`), [
    ['relative', 'clip', 'absolute', 'flex', 'center', 'center', true],
    ['relative', 'clip', 'absolute', 'flex', 'flex-start', 'flex-start', true],
    ['relative', 'clip', 'absolute', 'flex', 'flex-end', 'flex-start', true],
  ], 'bounded root positioning and all three alignment contracts (not a visual parity assertion)');
  assert.deepEqual(await evaluate(`['showcase', 'strip'].map(id => {
    const root = document.getElementById('overlay-' + id);
    const scrim = root.querySelector(':scope > .astryx-overlay-scrim');
    const host = root.getBoundingClientRect();
    const bounds = scrim.getBoundingClientRect();
    return [scrim.offsetParent === root,
      bounds.left >= host.left && bounds.right <= host.right,
      bounds.top >= host.top && bounds.bottom <= host.bottom,
      !!root.querySelector(':scope > :first-child img'),
      root.hasAttribute('popover'), scrim.getAttribute('role')];
  })`), [
    [true, true, true, true, false, null],
    [true, true, true, true, false, null],
  ], 'visible fill and bottom strip remain inside their media host, without popover/dialog semantics');
  assert.equal(await evaluate(visibility('hover')), 'hidden');
  await move(await point(root('hover')));
  await waitForVisibility('hover', 'visible');
  await move({x: 1, y: 1});
  await waitForVisibility('hover', 'hidden');
  await evaluate(`${root('hover')}.focus()`);
  await waitForVisibility('hover', 'visible');

  // A focusable base child (not the container itself) must reveal both aliases.
  // Keep it outside the hidden scrim, as required by the upstream hook docs.
  for (const id of ['hover', 'controlled', 'focus']) {
    await evaluate(`(() => {
      const base = document.createElement('button');
      base.id = 'overlay-${id}-base-focus';
      base.textContent = 'Base focus target';
      ${root(id)}.prepend(base);
    })()`);
  }
  await evaluate(`document.getElementById('overlay-hover-base-focus').focus()`);
  await waitForVisibility('hover', 'visible');
  assert.equal(await evaluate(`${root('hover')}.matches(':focus')`), false,
    'hover reveals from descendant focus, not just root focus');
  await evaluate(`document.activeElement.blur()`);
  await waitForVisibility('hover', 'hidden');

  await move(await point(root('focus')));
  assert.equal(await evaluate(visibility('focus')), 'hidden', 'focus-only ignores hover');
  await evaluate(`document.getElementById('overlay-focus-base-focus').focus()`);
  await waitForVisibility('focus', 'visible');
  assert.equal(await evaluate(`${root('focus')}.matches(':focus')`), false,
    'focus policy reveals from descendant focus');
  assert.deepEqual(await evaluate(`[
    getComputedStyle(${scrim('focus')}).backgroundColor,
    !!${scrim('focus')}.querySelector('[data-astryx-media]')
  ]`), ['rgba(0, 0, 0, 0)', false]);

  await waitFor(`${root('root-events')}.textContent === 'Root mounted: true; clicks: 0'`);
  assert.deepEqual(await evaluate(`[
    ${root('controlled')}.getAttribute('aria-label'), ${root('controlled')}.dataset.preview,
    ${root('controlled')}.classList.contains('overlay-demo-media')
  ]`), ['Landscape preview', 'landscape', true]);
  await move(await point(root('controlled')));
  await evaluate(`${root('controlled')}.focus()`);
  assert.equal(await evaluate(`${scrim('controlled')}.inert`), true);
  assert.equal(await evaluate(visibility('controlled')), 'hidden', 'explicit close overrides hover and focus');
  await move({x: 1, y: 1});
  await evaluate(`${root('controlled')}.blur()`);
  await pressControl('control');
  await waitForVisibility('controlled', 'visible');
  assert.deepEqual(await evaluate(`(() => {
    const top = ${scrim('controlled')};
    return [top.inert, top.getBoundingClientRect().top === top.parentElement.getBoundingClientRect().top,
      top.offsetHeight < top.parentElement.clientHeight,
      top.querySelector('[data-astryx-media]').dataset.astryxMedia];
  })()`), [false, true, true, 'light']);
  await pressControl('control');
  await waitForVisibility('controlled', 'hidden');

  await pressControl('auto');
  await waitFor(`!${scrim('controlled')}.inert`);
  await move(await point(root('controlled')));
  await waitForVisibility('controlled', 'visible');
  await move({x: 1, y: 1});
  await waitForVisibility('controlled', 'hidden');
  await evaluate(`document.getElementById('overlay-controlled-base-focus').focus()`);
  await waitForVisibility('controlled', 'visible');
  assert.equal(await evaluate(`${root('controlled')}.matches(':focus')`), false,
    'hover-or-focus alias reveals from descendant focus');
  await evaluate(`document.activeElement.blur()`);
  // Remove test-only base controls before the native touch hit-testing checks.
  await evaluate(`document.querySelectorAll('[id$="-base-focus"]').forEach(node => node.remove())`);

  assert.deepEqual(await evaluate(`(() => {
    const dark = ${scrim('showcase')};
    const light = ${scrim('controlled')};
    const probe = document.createElement('div');
    probe.style.backgroundColor = 'var(--color-overlay)';
    dark.append(probe);
    const matchesDarkToken = getComputedStyle(dark).backgroundColor === getComputedStyle(probe).backgroundColor;
    probe.style.backgroundColor = 'color-mix(in srgb, white 60%, transparent)';
    const matchesLightPaint = getComputedStyle(light).backgroundColor === getComputedStyle(probe).backgroundColor;
    probe.remove();
    return [matchesDarkToken, matchesLightPaint, getComputedStyle(dark).visibility];
  })()`), [true, true, 'visible'], 'scrim paint contracts and default always policy');

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(hover: none)').matches`);
  await waitForVisibility('controlled', 'hidden');
  const tapBase = async () => tap(await point(root('controlled'), 0.8));
  await tapBase();
  await waitForVisibility('controlled', 'visible');
  await waitFor(`${root('root-events')}.textContent === 'Root mounted: true; clicks: 1'`);
  await tap(await point(`${scrim('controlled')}.querySelector('button')`));
  await waitFor(`${root('root-events')}.textContent === 'Root mounted: true; clicks: 2'`);
  assert.equal(await evaluate(visibility('controlled')), 'visible', 'nested action does not toggle the scrim');
  await tapBase();
  await waitForVisibility('controlled', 'hidden');

  await pressControl('control');
  await waitFor(`${scrim('controlled')}.inert`);
  await tapBase();
  await waitFor(`${root('root-events')}.textContent === 'Root mounted: true; clicks: 4'`);
  assert.equal(await evaluate(visibility('controlled')), 'hidden', 'explicit close ignores taps');
  await pressControl('control');
  await waitForVisibility('controlled', 'visible');
  await tapBase();
  await waitFor(`${root('root-events')}.textContent === 'Root mounted: true; clicks: 5'`);
  assert.equal(await evaluate(visibility('controlled')), 'visible', 'explicit open ignores taps');
  await pressControl('auto');
  await evaluate(`document.activeElement.blur()`);
  await waitForVisibility('controlled', 'hidden');

  const hoverPoint = await point(root('hover'), 0.2);
  await tap(hoverPoint);
  await waitForVisibility('hover', 'visible');
  await tap(hoverPoint);
  await waitForVisibility('hover', 'hidden');

  assert.deepEqual(exceptions, []);
  console.log('Overlay: named component examples, scrim geometry, reveal modes, touch, and root events passed');
});
