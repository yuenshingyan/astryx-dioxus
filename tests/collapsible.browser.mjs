import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8213'});
  const trigger = id => `document.querySelector('#${id} > button')`;
  const panel = t => `document.getElementById(${t}.getAttribute('aria-controls'))`;
  const deployment = trigger('deployment-disclosure');
  const controlled = trigger('controlled-disclosure');
  const disabled = trigger('rollback-disclosure');
  const environment = trigger('environment-disclosure');
  const chevron = t => `${t}.querySelector('.astryx-collapsible-chevron')`;
  const rotation = t => `getComputedStyle(${chevron(t)}).rotate`;
  const reported = id => `document.getElementById('${id}').textContent`;
  await waitFor(`${deployment}?.getAttribute('aria-expanded') === 'true'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${deployment}.hasAttribute('aria-disabled')`), false);
  assert.equal(await evaluate(rotation(deployment)), '180deg');
  assert.equal(await evaluate(rotation(controlled)), '-90deg');
  // Exercise both logical positions in both directions, not just the RTL
  // leading fixture. Direction changes presentation, never state ownership.
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${controlled}.parentElement.parentElement.dir = '${direction}'; ${deployment}.parentElement.dir = '${direction}'`);
    for (const [button, position, glyph] of [
      [controlled, 'start', 'M9 18l6-6-6-6'],
      [deployment, 'end', 'M6 9l6 6 6-6'],
    ]) {
      assert.equal(await evaluate(`${button}.dataset.chevronPosition`), position);
      assert.equal(await evaluate(`${chevron(button)}.querySelector('path').getAttribute('d')`), glyph);
      const expectedOpenRotation = position === 'end' ? '180deg' : direction === 'rtl' ? '-90deg' : '90deg';
      assert.equal(await evaluate(rotation(button)), expectedOpenRotation);
      assert.ok(await evaluate(`(() => {
        const button = ${button};
        const arrow = button.querySelector('.astryx-collapsible-chevron').getBoundingClientRect();
        const label = button.querySelector('.astryx-collapsible-trigger__label').getBoundingClientRect();
        return (arrow.left + arrow.width / 2 < label.left + label.width / 2) === ${position === 'start' ? direction === 'ltr' : direction === 'rtl'};
      })()`), `${position} placement in ${direction}`);
      await evaluate(`${button}.click()`);
      await waitFor(`${panel(button)}.hidden`);
      assert.equal(await evaluate(`${button}.getAttribute('aria-expanded')`), 'false');
      assert.ok(['0deg', 'none'].includes(await evaluate(rotation(button))));
      const scale = await evaluate(`getComputedStyle(${chevron(button)}.querySelector('svg')).scale`);
      assert.equal(scale, position === 'start' && direction === 'rtl' ? '-1 1' : 'none');
      assert.ok(await evaluate(`${button}.getBoundingClientRect().height > 0 && getComputedStyle(${button}).visibility === 'visible'`));
      await evaluate(`${button}.click()`);
      await waitFor(`!${panel(button)}.hidden`);
      assert.equal(await evaluate(rotation(button)), expectedOpenRotation);
    }
  }
  await evaluate(`${controlled}.parentElement.parentElement.dir = 'rtl'; ${deployment}.parentElement.removeAttribute('dir')`);
  await evaluate(`${panel(deployment)}.querySelector('input').value = 'retained'; ${deployment}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${panel(deployment)}.hidden && ${reported('standalone-disclosure-change')} === 'false'`);
  assert.equal(await evaluate(`${deployment}.getAttribute('aria-expanded')`), 'false');
  assert.ok(['0deg', 'none'].includes(await evaluate(rotation(deployment))));
  await evaluate(`${deployment}.click()`);
  await waitFor(`!${panel(deployment)}.hidden && ${reported('standalone-disclosure-change')} === 'true'`);
  assert.equal(await evaluate(`${panel(deployment)}.querySelector('input').value`), 'retained');
  await evaluate(`${disabled}.click()`);
  assert.deepEqual(await evaluate(`[
    ${disabled}.getAttribute('aria-disabled'), ${disabled}.disabled,
    ${disabled}.tabIndex, getComputedStyle(${disabled}).opacity, ${panel(disabled)}.hidden
  ]`), ['true', false, -1, '0.5', false]);
  await evaluate(`${environment}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  assert.ok(await evaluate(`document.activeElement === ${trigger('accordion-general')}`));
  assert.equal(await evaluate(`${panel(disabled)}.hidden`), false);

  const general = trigger('accordion-general');
  const privacy = trigger('accordion-privacy');
  assert.equal(await evaluate(`${panel(general)}.hidden || !${panel(privacy)}.hidden`), false);
  await evaluate(`${privacy}.click()`);
  await waitFor(`${panel(general)}.hidden && !${panel(privacy)}.hidden && ${reported('group-disclosure-change')} === 'privacy'`);
  assert.equal(await evaluate(reported('grouped-standalone-disclosure-change')), 'false');

  const input = `${panel(controlled)}.querySelector('input')`;
  const close = `${panel(controlled)}.querySelector('button')`;
  // The owner closes the panel even if the focused child consumes focusin.
  await evaluate(`
    ${input}.addEventListener('focusin', event => event.stopPropagation(), {once: true});
    ${controlled}.addEventListener('focus', () => {
      ${controlled}.dataset.wasHiddenOnFocus = String(${panel(controlled)}.hidden);
    }, {once: true});
    ${input}.focus();
  `);
  assert.equal(await evaluate(`document.activeElement === ${input}`), true);
  await evaluate(`${close}.click()`);
  await waitFor(`${panel(controlled)}.hidden && document.activeElement === ${controlled}`);
  assert.equal(await evaluate(`${controlled}.dataset.wasHiddenOnFocus`), 'true');

  // Opening and an owner-set close leave an outside control alone, even if
  // the panel's last focused child consumed the outgoing focus event.
  await evaluate(`${deployment}.focus(); ${controlled}.click()`);
  await waitFor(`!${panel(controlled)}.hidden`);
  assert.equal(await evaluate(`document.activeElement === ${deployment}`), true);
  await evaluate(`
    ${input}.focus();
    ${input}.addEventListener('focusout', event => event.stopPropagation(), {once: true});
    ${deployment}.focus();
  `);
  assert.equal(await evaluate(`document.activeElement === ${deployment}`), true);
  await evaluate(`${close}.click()`);
  await waitFor(`${panel(controlled)}.hidden`);
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(`document.activeElement === ${deployment}`), true);
  assert.ok(['0deg', 'none'].includes(await evaluate(rotation(controlled))));
  assert.equal(await evaluate(`getComputedStyle(${chevron(controlled)}.querySelector('svg')).scale`), '-1 1');
  assert.equal(await evaluate(`getComputedStyle(${chevron(controlled)}).transitionDuration`), '0s');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Deployment details'));
  assert.ok(!nodes.some(node => !node.ignored && node.name?.value === 'Deployment reference'));
  const sample = name => `document.getElementById('collapsible-catalog-${name}')`;
  const rows = name => `Array.from(${sample(name)}.querySelectorAll('.astryx-collapsible-trigger'))`;
  const states = name => `${rows(name)}.map(button => button.getAttribute('aria-expanded')).join(',')`;
  const activate = (name, index) => evaluate(`${rows(name)}[${index}].click()`);
  for (const [name, initial] of [
    ['showcase', 'false,true,false'], ['controlled', 'true,false,false'],
    ['faq', 'true,false,false,false'], ['multiple', 'true,true,false'],
    ['single', 'true,false,false'], ['with-dividers', 'true,true,true'],
  ]) {
    assert.equal(await evaluate(states(name)), initial, name);
  }
  assert.equal(await evaluate(`${rows('showcase')}.filter(button => button.closest('.astryx-card') === ${sample('showcase')}).length`), 3);
  await activate('showcase', 2);
  await waitFor(`${states('showcase')} === 'false,false,true'`);

  const controls = label => `Array.from(${sample('controlled')}.querySelectorAll('button')).find(button => button.textContent.trim() === '${label}')`;
  assert.equal(await evaluate(`${controls('Previous')}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${controls('Next')}.click()`);
  await waitFor(`${states('controlled')} === 'false,true,false'`);
  assert.ok(await evaluate(`${sample('controlled')}.textContent.includes('Step 2 of 3')`));
  await activate('controlled', 2);
  await waitFor(`${states('controlled')} === 'false,false,true'`);
  assert.equal(await evaluate(`${controls('Next')}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${controls('Previous')}.click()`);
  await waitFor(`${states('controlled')} === 'false,true,false'`);

  const faq = `${rows('faq')}[0]`;
  assert.equal(await evaluate(`${faq}.closest('.astryx-collapsible-group').dataset.density`), 'balanced');
  assert.equal(await evaluate(`getComputedStyle(${rows('faq')}[1].parentElement).borderBlockStartStyle`), 'solid');
  const question = `${faq}.querySelector('[data-type="body"]')`;
  const answer = `${panel(faq)}.querySelector('[data-type="body"]')`;
  assert.ok(await evaluate(`getComputedStyle(${question}).fontSize === getComputedStyle(${answer}).fontSize`));
  assert.ok(await evaluate(`Number(getComputedStyle(${question}).fontWeight) > Number(getComputedStyle(${answer}).fontWeight)`));

  assert.equal(await evaluate(`new Set(${rows('multiple')}.map(button => button.closest('.astryx-card'))).size`), 3);
  await activate('multiple', 2);
  await waitFor(`${states('multiple')} === 'true,true,true'`);
  assert.equal(await evaluate(`new Set(${rows('single')}.map(button => button.closest('.astryx-section'))).size`), 3);
  await activate('single', 1);
  await waitFor(`${states('single')} === 'false,true,false'`);

  const flat = sample('with-dividers');
  assert.equal(await evaluate(`${flat}.querySelectorAll('.astryx-divider').length`), 2);
  assert.equal(await evaluate(`${flat}.querySelectorAll('.astryx-collapsible-content [data-type="supporting"]').length`), 3);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  const following = `${rows('with-dividers')}[1]`;
  const before = await evaluate(`${following}.getBoundingClientRect().top + window.scrollY`);
  const first = `${rows('with-dividers')}[0]`;
  await activate('with-dividers', 0);
  await waitFor(`${panel(first)}.hidden`);
  assert.ok(await evaluate(`${following}.getBoundingClientRect().top + window.scrollY`) < before);
  assert.equal(await evaluate(`${following}.parentElement.getAnimations().length`), 0);
  // Observe the hidden-attribute commit itself, before the next paint. Waiting
  // until a final position alone would also pass for an unwanted transition.
  for (const shouldOpen of [true, false]) {
    const committed = await evaluate(`new Promise(resolve => {
      const button = ${first};
      const content = ${panel(first)};
      const following = ${following};
      const top = () => following.getBoundingClientRect().top + window.scrollY;
      const before = top();
      const observer = new MutationObserver(() => {
        if (content.hidden === ${!shouldOpen}) {
          observer.disconnect();
          const immediate = top();
          const activeAnimations = button.parentElement.parentElement.getAnimations({subtree: true})
            .filter(animation => animation.playState === 'running' && animation.effect?.target !== button.querySelector('.astryx-collapsible-chevron')).length;
          requestAnimationFrame(() => requestAnimationFrame(() => resolve({
            before, immediate, settled: top(), activeAnimations,
            triggerVisible: button.getBoundingClientRect().height > 0,
            hidden: content.hidden,
          })));
        }
      });
      observer.observe(content, {attributes: true, attributeFilter: ['hidden']});
      button.click();
    })`);
    assert.equal(committed.hidden, !shouldOpen);
    assert.equal(committed.triggerVisible, true);
    assert.equal(committed.activeAnimations, 0);
    assert.ok(shouldOpen ? committed.immediate > committed.before : committed.immediate < committed.before);
    assert.ok(Math.abs(committed.immediate - committed.settled) < 0.5, 'following row reaches its final position at the visibility commit');
  }

  assert.deepEqual(exceptions, []);
  console.log('Collapsible: disclosure states, focus, RTL, immediate layout, and six catalog arrangements passed');
});
