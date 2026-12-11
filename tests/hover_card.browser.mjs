import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8266'});
  const trigger = "document.getElementById('hover-card-trigger')";
  const card = "document.querySelector('#hover-card-examples .astryx-hover-card')";
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await waitFor(`${card}?.matches(':popover-open')`);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  assert.equal(await evaluate(`${card}.getAttribute('role')`), 'group');
  assert.match(await evaluate(`${card}.textContent`), /Jane Doe.*Software Engineer/);
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key:'Escape', code:'Escape', windowsVirtualKeyCode:27});
    }
  };
  await escape();
  await waitFor(`!${card}.matches(':popover-open') && document.activeElement === ${trigger}`);
  await evaluate(`${trigger}.blur()`);
  const pointFor = selector => evaluate(`(() => {
    const r = ${selector}.getBoundingClientRect();
    return {x: r.left + r.width / 2, y: r.top + r.height / 2};
  })()`);
  const moveTo = async selector => send('Input.dispatchMouseEvent', {
    type: 'mouseMoved', ...await pointFor(selector),
  });
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
  await moveTo(trigger);
  await waitFor(`${card}.matches(':popover-open')`);
  await moveTo(card);
  await new Promise(resolve => setTimeout(resolve, 350));
  assert.ok(await evaluate(`${card}.matches(':popover-open')`));
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
  await waitFor(`!${card}.matches(':popover-open')`);
  const controlled = "document.querySelector('#controlled-hover-card-example .astryx-hover-card')";
  const controlledTrigger = "document.getElementById('controlled-hover-card-trigger')";
  const show = "document.getElementById('controlled-hover-card-show')";
  const close = "document.getElementById('controlled-hover-card-close')";
  const requests = "document.getElementById('controlled-hover-card-requests').textContent";
  const allowDelays = () => new Promise(resolve => setTimeout(resolve, 400));
  await evaluate(`${controlledTrigger}.scrollIntoView({block:'center'})`);
  await moveTo(controlledTrigger);
  await allowDelays();
  assert.ok(await evaluate(`!${controlled}.matches(':popover-open')`));
  assert.equal(await evaluate(requests), 'Visibility requests: 0');

  await evaluate(`${show}.click()`);
  await waitFor(`${controlled}.matches(':popover-open')`);
  await evaluate(`${close}.focus()`);
  await escape();
  await waitFor(`${requests} === 'Visibility requests: 1 (close)'`);
  assert.ok(await evaluate(`${controlled}.matches(':popover-open') && document.activeElement === ${close}`));

  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
  await evaluate(`${show}.focus()`);
  await allowDelays();
  assert.ok(await evaluate(`${controlled}.matches(':popover-open')`));
  assert.equal(await evaluate(requests), 'Visibility requests: 1 (close)');

  // Keep both sides in view so the viewport fallback cannot mask direction.
  // The document stays LTR; only the live trigger's direction changes.
  await evaluate(`Object.assign(${controlledTrigger}.style, {position:'fixed', left:'500px', top:'650px'});
    ${controlled}.style.inlineSize = '240px'`);
  for (const dir of ['ltr', 'rtl']) {
    await evaluate(`${controlledTrigger}.dir = '${dir}'`);
    await waitFor(`getComputedStyle(${controlled}).direction === '${dir}'`);
    for (const placement of ['above', 'below', 'start', 'end']) {
      for (const alignment of ['start', 'center', 'end']) {
        const {triggerBox: t, cardBox: c} = await evaluate(`(async () => {
          const trigger = ${controlledTrigger};
          const card = ${controlled};
          Object.assign(card.dataset, {placement:'${placement}', alignment:'${alignment}'});
          // Anchor positioning retains a last-successful fallback across layouts.
          // Cross a rendered frame before sampling the new placement, rather
          // than measuring the previous fallback in the mutation's own task.
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          return {triggerBox:trigger.getBoundingClientRect().toJSON(), cardBox:card.getBoundingClientRect().toJSON()};
        })()`);
        const context = `${dir}: ${placement}/${alignment}`;
        const near = (a, b) => assert.ok(Math.abs(a - b) < 2, `${context}: ${a} ≉ ${b}`);
        if (placement === 'above' || placement === 'below') {
          assert.ok(placement === 'above' ? c.bottom <= t.top : c.top >= t.bottom, context);
          if (alignment === 'center') near(c.left + c.width / 2, t.left + t.width / 2);
          else if ((alignment === 'start') === (dir === 'ltr')) near(c.left, t.left);
          else near(c.right, t.right);
        } else {
          const isLeft = (placement === 'start') === (dir === 'ltr');
          assert.ok(isLeft ? c.right <= t.left : c.left >= t.right, context);
          if (alignment === 'center') near(c.top + c.height / 2, t.top + t.height / 2);
          else if (alignment === 'start') near(c.top, t.top);
          else near(c.bottom, t.bottom);
        }
      }
    }
  }
  await evaluate(`${close}.focus(); ${close}.click()`);
  await waitFor(`!${controlled}.matches(':popover-open') && document.activeElement === ${controlledTrigger}`);
  await evaluate(`${controlledTrigger}.blur(); ${controlledTrigger}.focus()`);
  await allowDelays();
  assert.ok(await evaluate(`!${controlled}.matches(':popover-open')`));
  assert.equal(await evaluate(requests), 'Visibility requests: 1 (close)');
  const example = title => `([...document.querySelectorAll('#hover-card-examples h3')]
    .find(heading => heading.textContent === ${JSON.stringify(title)}).parentElement)`;
  const hook = example('useHoverCard — Profile Preview');
  const hookTrigger = `${hook}.querySelector('button')`;
  const hookCard = `${hook}.querySelector('.astryx-hover-card')`;
  await waitFor(`${hookCard}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-controls') === ${hookCard}.id`), true);
  assert.equal(await evaluate(`${hookCard}.getAttribute('aria-label')`), 'Alex Morgan');
  await evaluate(`${hookTrigger}.focus()`);
  await escape();
  await waitFor(`!${hookCard}.matches(':popover-open') && ${hookTrigger}.getAttribute('aria-expanded') === 'false'`);

  const definitions = example('HoverCard — Definition');
  const term = `${definitions}.querySelector('p [data-hover-text]')`;
  const definition = `([...${definitions}.querySelectorAll('.astryx-hover-card')]
    .find(surface => surface.textContent.includes('Focus trap')))`;
  assert.equal(await evaluate(`${term}.tabIndex`), 0);
  assert.equal(await evaluate(`getComputedStyle(${term}).textDecorationStyle`), 'dashed');
  await evaluate(`${term}.focus()`);
  await waitFor(`${definition}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${definition}.parentElement === ${term}.closest('p').parentElement`), true);
  await escape();
  await waitFor(`!${definition}.matches(':popover-open')`);
  await evaluate(`${term}.blur()`);

  const profile = example('HoverCard — Profile Preview');
  const profileTrigger = `${profile}.querySelector('button')`;
  const profileCard = `${profile}.querySelector('.astryx-hover-card')`;
  await evaluate(`${profileTrigger}.focus()`);
  await waitFor(`${profileCard}?.matches(':popover-open')`);
  assert.match(await evaluate(`${profileCard}.textContent`), /Jane Doe.*Design Systems Engineer.*Crafting accessible/);
  await escape();
  await waitFor(`!${profileCard}.matches(':popover-open')`);

  const linkExample = example('HoverCard — Link Preview');
  const link = `${linkExample}.querySelector('a')`;
  const decoration = `${link}.querySelector('span')`;
  const linkCard = `${linkExample}.querySelector('.astryx-hover-card')`;
  await evaluate(`(() => {
    const link = ${link};
    const span = document.createElement('span');
    span.setAttribute('role', 'presentation');
    span.append(...link.childNodes);
    link.append(span);
    link.addEventListener('click', event => {
      event.preventDefault(); // Stay on the showcase, but verify the tap reached the link.
      if (link.getAttribute('aria-disabled') !== 'true') link.dataset.tapped = 'true';
    });
    link.scrollIntoView({block:'center'});
  })()`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  const tap = async point => {
    await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[{...point, id:1}]});
    await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  };
  await tap(await pointFor(decoration));
  await waitFor(`${link}.dataset.tapped === 'true'`);
  await allowDelays();
  assert.ok(await evaluate(`!${linkCard}.matches(':popover-open')`));
  await evaluate(`${link}.setAttribute('aria-disabled', 'true')`);
  await tap(await pointFor(decoration));
  await waitFor(`${linkCard}.matches(':popover-open')`);
  assert.match(await evaluate(`${linkCard}.textContent`), /Getting Started Guide.*docs\.example\.com\/getting-started/);
  await tap({x:1, y:1});
  await waitFor(`!${linkCard}.matches(':popover-open')`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  assert.deepEqual(exceptions, []);
  console.log('HoverCard: desktop, controlled visibility, logical positioning, previews, and tap policies passed');
});
