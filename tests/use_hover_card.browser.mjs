import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, pause, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8266'});
  await send('Page.bringToFront');
  const entity = "document.getElementById('hover-card-entity-example')";
  const card = `${entity}.querySelector('.project-preview')`;
  const trigger = `${entity}.querySelector('[id$="-interaction"]')`;
  const position = `${entity}.querySelector('[id$="-position"]')`;
  const control = name => `document.getElementById('entity-summary-${name}')`;
  const visible = `${card}?.matches(':popover-open')`;
  const events = (shown, hidden) => `${control('events')}.textContent === 'Shown: ${shown}; hidden: ${hidden}'`;
  const pointer = (target, kind) => `${target}.dispatchEvent(new PointerEvent('pointer${kind}', {pointerType:'mouse'}))`;
  const setMode = value => evaluate(`${control('mode')}.value = '${value}';
    ${control('mode')}.dispatchEvent(new Event('change', {bubbles:true}));`);
  await waitFor(`document.hasFocus() && ${entity} && ${card} && ${position}.style.getPropertyValue('anchor-name')`);

  assert.ok(await evaluate(`!${visible}`));
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-describedby')`),
    `entity-summary-hint ${await evaluate(`${card}.id`)}`);
  assert.equal(await evaluate(`${card}.getAttribute('role')`), 'group');
  assert.equal(await evaluate(`${card}.getAttribute('aria-label')`), null);
  assert.deepEqual(await evaluate(`Array.from(${card}.querySelectorAll('strong, dt, dd'), node => node.textContent)`),
    ['Project Orion', 'Status', 'In review', 'Milestone', 'Design handoff']);
  assert.equal(await evaluate(`${card}.style.minInlineSize`), '12rem');
  await evaluate(`Object.assign(${position}.style, {position:'fixed', left:'500px', top:'650px'});`);
  await evaluate(pointer(position, 'enter'));
  await pause(750);
  assert.ok(await evaluate(`!${visible} && ${events(0, 0)}`), 'position ref does not react to hover');
  await evaluate(pointer(position, 'leave'));

  await evaluate(`${pointer(trigger, 'enter')}; ${control('hide')}.click()`);
  await pause(750);
  assert.ok(await evaluate(`!${visible} && ${events(0, 0)}`), 'hide cancels a pending hover show');
  await evaluate(pointer(trigger, 'leave'));
  await evaluate(`${control('show')}.click(); ${control('show')}.click()`);
  await waitFor(`${visible} && ${events(1, 0)}`);
  assert.ok(await evaluate(`(() => {
    const anchor = ${position}.getBoundingClientRect();
    const preview = ${card}.getBoundingClientRect();
    return getComputedStyle(${card}).direction === 'rtl' && preview.left >= anchor.right &&
      Math.abs(preview.top - anchor.top) < 2 && !${trigger}.style.getPropertyValue('anchor-name');
  })()`), 'split positioning follows the RTL anchor rather than the interaction target');
  await evaluate(`${pointer(trigger, 'enter')}; ${pointer(trigger, 'leave')}; ${pointer(card, 'enter')}`);
  await pause(750);
  assert.ok(await evaluate(`${visible} && ${events(1, 0)}`),
    'pointer transfer into rich content cancels pending exit without another show');
  await evaluate(`${pointer(card, 'leave')}; ${pointer(trigger, 'enter')}`);
  await pause(750);
  assert.ok(await evaluate(`${visible} && ${events(1, 0)}`),
    'pointer return to the interaction target cancels content exit');
  await evaluate(`${pointer(trigger, 'leave')}; ${pointer(card, 'enter')}; ${control('hide')}.click(); ${control('hide')}.click()`);
  await waitFor(`!${visible} && ${events(1, 1)}`);

  // Focus inside a roving item only counts once its current tab stop is enabled.
  const child = `${trigger}.querySelector('span')`;
  await evaluate(`${trigger}.tabIndex = -1; ${child}.tabIndex = -1; ${child}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${child}`));
  await pause(100);
  assert.ok(await evaluate(`!${visible}`));
  await evaluate(`${child}.blur(); ${trigger}.tabIndex = 0; ${child}.focus()`);
  await waitFor(`${visible} && ${events(2, 1)}`);
  const content = `${card}.querySelector('dd')`;
  await evaluate(`${content}.tabIndex = -1; ${content}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${content}`));
  await pause(500);
  assert.ok(await evaluate(`${visible}`), 'focus transfer into the preview keeps it open');
  assert.ok(await evaluate(`${content}.blur(); ${visible}`), 'focus departure is delayed');
  await waitFor(`!${visible} && ${events(2, 2)}`);

  await setMode('open');
  await waitFor(`${visible} && ${events(3, 2)}`);
  await evaluate(`${control('hide')}.click(); ${pointer(trigger, 'enter')}; ${pointer(trigger, 'leave')}`);
  await pause(750);
  assert.ok(await evaluate(`${visible} && ${events(3, 2)}`),
    'controlled true ignores imperative hide and hover departure without duplicate notifications');
  await setMode('closed');
  await waitFor(`!${visible} && ${events(3, 3)}`);
  await evaluate(`${control('show')}.click(); ${child}.focus(); ${pointer(trigger, 'enter')}`);
  await pause(750);
  assert.ok(await evaluate(`!${visible} && ${events(3, 3)}`));
  await evaluate(`${child}.blur(); ${pointer(trigger, 'leave')}`);

  // The combined binding owns both native focus intent and CSS anchoring.
  const profile = "document.querySelector('.astryx-hover-card[aria-label=\"Alex Morgan\"]')";
  const profileTrigger = `document.getElementById(${profile}.id + '-trigger')`;
  await waitFor(`${profile} && ${profileTrigger}`);
  await evaluate(`${profileTrigger}.focus()`);
  await waitFor(`${profile}.matches(':popover-open')`);
  assert.equal(await evaluate(`${profile}.getAttribute('role')`), 'dialog');
  assert.equal(await evaluate(`${profile}.getAttribute('aria-label')`), 'Alex Morgan');
  assert.deepEqual(await evaluate(`Array.from(${profile}.children, node => node.textContent)`),
    ['Alex Morgan', 'Staff designer · Product systems',
      'Owns interaction patterns for overlays and navigation.']);
  assert.equal(await evaluate(`${profileTrigger}.style.getPropertyValue('anchor-name')`),
    await evaluate(`${profile}.style.getPropertyValue('position-anchor')`));
  await evaluate(`${profileTrigger}.dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true}))`);
  await waitFor(`!${profile}.matches(':popover-open')`);

  const linkExample = "document.getElementById('hover-card-hook-link-example')";
  const link = `${linkExample}.querySelector('a')`;
  const linkCard = `${linkExample}.querySelector('.astryx-hover-card')`;
  await evaluate(`Object.assign(${link}.style, {position:'fixed', top:'650px', left:'500px'}); ${link}.focus()`);
  await waitFor(`${linkCard}.matches(':popover-open')`);
  assert.equal(await evaluate(`${link}.getAttribute('aria-describedby')`), await evaluate(`${linkCard}.id`));
  assert.equal(await evaluate(`${linkCard}.getAttribute('role')`), 'group');
  assert.equal(await evaluate(`${linkCard}.getAttribute('aria-label')`), null);
  assert.deepEqual(await evaluate(`Array.from(${linkCard}.children, node => node.textContent)`),
    ['Project documentation', 'Browse team practices, release notes, and onboarding resources.']);
  assert.equal(await evaluate(`${linkCard}.querySelectorAll('a,button,input,select,textarea,[contenteditable="true"]').length`),
    0, 'link preview is supplementary rich content, not a required workflow');
  assert.ok(await evaluate(`(() => {
    const anchor = ${link}.getBoundingClientRect();
    const preview = ${linkCard}.getBoundingClientRect();
    return preview.top >= anchor.bottom && Math.abs(preview.left + preview.right - anchor.left - anchor.right) < 2 &&
      ${link}.style.getPropertyValue('anchor-name') === ${linkCard}.style.getPropertyValue('position-anchor');
  })()`), 'manual anchor name positions the link preview');
  assert.deepEqual(exceptions, []);
});
