import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8292'});
  const trigger = `document.querySelector('#popover-examples [aria-haspopup=dialog]')`;
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  await waitFor(`${trigger}?.getAttribute('aria-expanded') === 'false'`);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${panel}.matches(':popover-open')`);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'true');
  assert.ok(await evaluate(`Math.abs(${panel}.getBoundingClientRect().top - ${trigger}.getBoundingClientRect().bottom - 4) < 1`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Settings'));
  await evaluate(`${panel}.querySelector('button').focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Escape', code:'Escape', windowsVirtualKeyCode:27});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Escape', code:'Escape', windowsVirtualKeyCode:27});
  await waitFor(`!${panel}.matches(':popover-open') && document.activeElement === ${trigger}`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${panel}.matches(':popover-open')`);
  await evaluate(`document.getElementById('popover-preview-outside').click()`);
  await waitFor(`!${panel}.matches(':popover-open')`);
  // Use a fresh anchor for the viewport cases so the browser has no prior
  // anchor-scroll adjustment from the normal in-flow example.
  await send('Page.navigate', {url: new URL('?fixture=popover-flips', process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8292').href});
  await waitFor(`location.search === '?fixture=popover-flips' && ${trigger}?.getAttribute('aria-expanded') === 'false'`);
  // Give this fixture a preferred side on each axis. Leave Popover's fallback list intact.
  const cornerCases = [
    {name: 'room on both axes', inset: '40vh auto auto 40vw', flipBlock: false, flipInline: false},
    {name: 'bottom edge', inset: 'auto auto 4px 40vw', flipBlock: true, flipInline: false},
    {name: 'right edge', inset: '40vh 4px auto auto', flipBlock: false, flipInline: true},
    {name: 'bottom-right corner', inset: 'auto 4px 4px auto', flipBlock: true, flipInline: true},
  ];
  for (const {name, inset, flipBlock, flipInline} of cornerCases) {
    await evaluate(`
      Object.assign(${trigger}.style, {position:'fixed', inset:${JSON.stringify(inset)}});
      ${panel}.style.positionArea = 'block-end inline-end';
      ${trigger}.click();
    `);
    await waitFor(`${panel}.matches(':popover-open')`);
    const {anchor, surface, viewport} = await evaluate(`({
      anchor: ${trigger}.getBoundingClientRect().toJSON(),
      surface: ${panel}.getBoundingClientRect().toJSON(),
      viewport: {width: document.documentElement.clientWidth, height: document.documentElement.clientHeight},
    })`);
    const blockGap = flipBlock ? anchor.top - surface.bottom : surface.top - anchor.bottom;
    const inlineGap = flipInline ? anchor.left - surface.right : surface.left - anchor.right;
    assert.ok(Math.abs(blockGap - 4) < 1, `${name}: expected 4px block gap, got ${blockGap}px`);
    assert.ok(Math.abs(inlineGap) < 1, `${name}: expected adjacent inline edges, got ${inlineGap}px`);
    assert.ok(Math.abs(surface.width - 280) < 1, `${name}: expected 280px width, got ${surface.width}px`);
    assert.ok(
      surface.top >= 0 && surface.left >= 0 &&
        surface.bottom <= viewport.height && surface.right <= viewport.width,
      `${name}: surface outside viewport: ${JSON.stringify(surface)}`,
    );
    await evaluate(`${trigger}.click()`);
    await waitFor(`!${panel}.matches(':popover-open')`);
  }

  // With room on both sides, changing direction while open must mirror a
  // logical side without losing centered alignment or closing the surface.
  await evaluate(`
    ${panel}.style.removeProperty('position-area');
    ${panel}.dataset.placement = 'start';
    ${panel}.dataset.alignment = 'center';
    Object.assign(${trigger}.style, {position:'fixed', inset:'40vh auto auto 50vw'});
    ${trigger}.click();
  `);
  await waitFor(`${panel}.matches(':popover-open')`);
  const centeredGap = await evaluate(`(() => {
    const anchor = ${trigger}.getBoundingClientRect();
    const surface = ${panel}.getBoundingClientRect();
    return {gap: anchor.left - surface.right, centerDelta: (anchor.top + anchor.bottom - surface.top - surface.bottom) / 2};
  })()`);
  assert.ok(Math.abs(centeredGap.gap - 4) < 1, 'inline start opens to the left in LTR');
  assert.ok(Math.abs(centeredGap.centerDelta) < 1, 'center alignment shares the block-axis midpoint');
  await evaluate(`document.getElementById('popover-examples').dir = 'rtl'`);
  await waitFor(`${panel}.matches(':popover-open') && Math.abs(${panel}.getBoundingClientRect().left - ${trigger}.getBoundingClientRect().right - 4) < 1`);
  await evaluate(`${trigger}.click(); document.getElementById('popover-examples').removeAttribute('dir')`);
  await waitFor(`!${panel}.matches(':popover-open')`);

  const autoTrigger = `document.querySelector('#popover-auto-width-example [aria-haspopup=dialog]')`;
  const autoPanel = `document.getElementById(${autoTrigger}.getAttribute('aria-controls'))`;
  const rect = selector => `${selector}.getBoundingClientRect()`;
  await evaluate(`${autoTrigger}.scrollIntoView({block:'center'}); ${autoTrigger}.click()`);
  await waitFor(`${autoPanel}.matches(':popover-open')`);
  assert.ok(await evaluate(`Math.abs(${rect(autoPanel)}.width - ${rect(autoTrigger)}.width) < 1`));
  await evaluate(`Object.assign(${autoTrigger}.style, {position:'fixed', bottom:'4px', left:'35vw', inlineSize:'300px'})`);
  await waitFor(`${rect(autoPanel)}.bottom < ${rect(autoTrigger)}.top && Math.abs(${rect(autoPanel)}.width - 300) < 1`);
  await evaluate(`${autoTrigger}.click()`);
  await waitFor(`!${autoPanel}.matches(':popover-open')`);

  const form = `document.querySelector('#popover-examples [aria-label="Save search"].astryx-popover')`;
  const saveSearch = `document.querySelector('[aria-controls="' + ${form}.id + '"]')`;
  await waitFor(saveSearch);
  await evaluate(`${saveSearch}.scrollIntoView({block:'center'}); ${saveSearch}.focus(); ${saveSearch}.click()`);
  await waitFor(`${form}.matches(':popover-open') && document.activeElement === ${form}.querySelector('input')`);
  const close = `${form}.querySelector('.astryx-popover__close')`;
  assert.equal(await evaluate(`getComputedStyle(${close}).clipPath`), 'inset(50%)');
  const tab = async () => {
    const key = {key:'Tab', code:'Tab', windowsVirtualKeyCode:9};
    await send('Input.dispatchKeyEvent', {type:'keyDown', ...key});
    await send('Input.dispatchKeyEvent', {type:'keyUp', ...key});
  };
  await tab();
  await waitFor(`document.activeElement === ${form}.querySelector('[type="submit"]')`);
  await tab();
  await waitFor(`document.activeElement === ${close} && getComputedStyle(${close}).clipPath === 'none'`);
  await tab();
  await waitFor(`document.activeElement === ${form}.querySelector('input')`);
  await evaluate(`${close}.focus(); ${close}.click()`);
  await waitFor(`!${form}.matches(':popover-open') && document.activeElement === ${saveSearch}`);

  const filter = `document.querySelector('#popover-examples [aria-label="Filter"].astryx-popover')`;
  const filterTrigger = `document.querySelector('[aria-controls="' + ${filter}.id + '"]')`;
  const filterInputs = `${filter}.querySelectorAll('input[type="checkbox"]')`;
  const filterState = `[...${filterInputs}].map(input => input.checked)`;
  await waitFor(filterTrigger);
  await evaluate(`${filterTrigger}.scrollIntoView({block:'center'}); ${filterTrigger}.click()`);
  await waitFor(`${filter}.matches(':popover-open')`);
  assert.deepEqual(await evaluate(filterState), [true, false, true, false]);
  await evaluate(`${filterInputs}[0].click()`);
  await waitFor(`!${filterInputs}[0].checked`);
  const action = label => `[...${filter}.querySelectorAll('button')].find(button => button.textContent.trim() === '${label}')`;
  await evaluate(`${action('Reset')}.click()`);
  await waitFor(`${filterInputs}[0].checked`);
  await evaluate(`${action('Apply')}.click()`);
  await waitFor(`!${filter}.matches(':popover-open')`);

  assert.deepEqual(exceptions, []);
  console.log('Popover: placement, flips, live RTL, accessible name, dismissal, focus entry and keyboard containment passed');
});
