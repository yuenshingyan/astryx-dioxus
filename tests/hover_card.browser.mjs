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
  assert.equal(await evaluate(`${trigger}.tagName`), 'BUTTON', 'Showcase uses a button trigger');
  assert.equal(await evaluate(`${trigger}.textContent.trim()`), '@janedoe');
  assert.equal(await evaluate(`${card}.dataset.placement`), 'above');
  assert.equal(await evaluate(`${card}.querySelectorAll('.astryx-avatar').length`), 1,
    'Initially open Showcase includes the profile avatar');
  assert.equal(await evaluate(`${card}.querySelector('h5').textContent`), 'Jane Doe');
  assert.ok(await evaluate(`[...${card}.querySelectorAll('span')].some(node => node.textContent === 'Software Engineer')`));
  assert.equal(await evaluate(`${card}.querySelector('p').textContent`),
    'Building great products with great people.');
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
  assert.equal(await evaluate(`${hookCard}.getAttribute('data-placement')`), 'below');
  assert.equal(await evaluate(`${hookCard}.getAttribute('data-alignment')`), 'center');
  assert.match(await evaluate(`${hookCard}.textContent`), /Alex Morgan.*Staff designer · Product systems.*Owns interaction patterns for overlays and navigation\./);
  await evaluate(`${hookTrigger}.focus()`);
  await escape();
  await waitFor(`!${hookCard}.matches(':popover-open') && ${hookTrigger}.getAttribute('aria-expanded') === 'false'`);

  assert.equal(await evaluate(`${hookTrigger}.hasAttribute('aria-controls')`), false);
  await evaluate(`${hookTrigger}.blur(); ${hookTrigger}.focus()`);
  await waitFor(`${hookCard}.matches(':popover-open') && ${hookTrigger}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`${hookTrigger}.getAttribute('aria-controls') === ${hookCard}.id`), true);
  await escape();
  await waitFor(`!${hookCard}.matches(':popover-open')`);
  await evaluate(`${hookTrigger}.blur()`);

  const definitions = example('HoverCard — Definition');
  assert.equal(await evaluate(`${definitions}.querySelector('p').textContent`),
    'The component uses a focus trap to keep keyboard navigation inside the modal dialog.');
  for (const [index, title, summary] of [
    [0, 'Focus trap', 'A pattern that keeps keyboard focus inside a container'],
    [1, 'Modal dialog', 'An overlay that blocks interaction with the rest of the page'],
  ]) {
    const term = `${definitions}.querySelectorAll('p [data-hover-text]')[${index}]`;
    const definition = `([...${definitions}.querySelectorAll('.astryx-hover-card')]
      .find(surface => surface.querySelector('strong')?.textContent === ${JSON.stringify(title)}))`;
    assert.equal(await evaluate(`${term}.tabIndex`), 0);
    assert.equal(await evaluate(`getComputedStyle(${term}).textDecorationStyle`), 'dashed');
    await evaluate(`${term}.focus()`);
    await waitFor(`${definition}?.matches(':popover-open')`);
    assert.equal(await evaluate(`${definition}.parentElement === ${term}.closest('p').parentElement`), true);
    assert.equal(await evaluate(`${definition}.textContent.includes(${JSON.stringify(summary)})`), true);
    assert.equal(await evaluate(`${definition}.dataset.placement`), 'above');
    await escape();
    await waitFor(`!${definition}.matches(':popover-open')`);
    await evaluate(`${term}.blur()`);
  }

  // These are actual Dioxus-rendered contexts, not DOM-reparented test doubles.
  // The rich surface stays in the owning root, outside the outermost phrasing
  // ancestor; the preferred block context needs no corrective relocation.
  for (const [name, ancestor] of [
    ['block', null], ['paragraph', 'p'], ['heading', 'h4'], ['link', 'a'], ['nested', 'p'],
  ]) {
    const root = `document.getElementById('hover-context-${name}')`;
    const contextTrigger = `${root}.querySelector('[data-hover-text]')`;
    const contextCard = `${root}.querySelector('.astryx-hover-card')`;
    await waitFor(`${contextCard} && ${contextCard}.parentElement === ${root}`);
    if (ancestor) {
      assert.equal(await evaluate(`${contextTrigger}.closest('${ancestor}').nextElementSibling === ${contextCard}`), true, name);
    } else {
      assert.equal(await evaluate(`${contextTrigger}.nextElementSibling === ${contextCard}`), true, name);
    }
    assert.equal(await evaluate(`${contextCard}.closest('p,h1,h2,h3,h4,h5,h6,a,strong,span')`), null, name);
    await evaluate(`${contextTrigger}.focus()`);
    await waitFor(`${contextCard}.matches(':popover-open')`);
    await escape();
    await waitFor(`!${contextCard}.matches(':popover-open')`);
    await evaluate(`${contextTrigger}.blur()`);
  }

  const profile = example('HoverCard — Profile Preview');
  const profileTrigger = `${profile}.querySelector('button')`;
  const profileCard = `${profile}.querySelector('.astryx-hover-card')`;
  assert.equal(await evaluate(`${profileTrigger}.tagName`), 'BUTTON');
  assert.equal(await evaluate(`${profileTrigger}.textContent.trim()`), '@janedoe');
  assert.equal(await evaluate(`${profileCard}.matches(':popover-open')`), false,
    'Profile Preview starts closed, unlike Showcase');
  await evaluate(`${profileTrigger}.scrollIntoView({block:'center'})`);
  await moveTo(profileTrigger);
  await waitFor(`${profileCard}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${profileCard}.dataset.placement`), 'below');
  assert.equal(await evaluate(`${profileCard}.querySelectorAll('.astryx-avatar').length`), 1);
  assert.equal(await evaluate(`${profileCard}.querySelector('strong').textContent`), 'Jane Doe');
  for (const text of [
    'Design Systems Engineer',
    'Crafting accessible, scalable design systems for modern teams.',
  ]) {
    assert.ok(await evaluate(`[...${profileCard}.querySelectorAll('div')].some(node => node.textContent === ${JSON.stringify(text)})`), text);
  }
  assert.equal(await evaluate(`${profileCard}.querySelector('small').textContent`), 'March 2024');
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:1, y:1});
  await waitFor(`!${profileCard}.matches(':popover-open')`);
  await evaluate(`${profileTrigger}.focus()`);
  await waitFor(`${profileCard}.matches(':popover-open')`);
  await escape();
  await waitFor(`!${profileCard}.matches(':popover-open')`);

  const linkExample = example('HoverCard — Link Preview');
  const link = `${linkExample}.querySelector('a')`;
  const decoration = `${link}.querySelector('span')`;
  const linkCard = `${linkExample}.querySelector('.astryx-hover-card')`;
  assert.equal(await evaluate(`${linkCard}.querySelector('strong').textContent`), 'Getting Started Guide');
  assert.equal(await evaluate(`${linkCard}.querySelector('small').textContent`), 'docs.example.com/getting-started');
  assert.ok(await evaluate(`${linkCard}.textContent.includes('Learn how to set up your first project, invite team members, and configure your workspace.')`));
  assert.equal(await evaluate(`${linkCard}.querySelectorAll('button,a,input,select,textarea,[contenteditable],[tabindex]').length`), 0,
    'Link Preview contains supplementary summary, not required interactive content');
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
