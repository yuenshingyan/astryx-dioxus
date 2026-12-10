import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8260'});
  const checkout = `document.querySelector('#stepper-examples ol[aria-label="Checkout progress"]')`;
  const setup = `document.querySelector('#step-examples ol[aria-label="Setup progress"]')`;
  const current = `${checkout}.querySelector('[aria-current="step"] .astryx-step__label').textContent`;
  await waitFor(checkout);
  assert.equal(await evaluate(current), 'Payment');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'list' && node.name?.value === 'Checkout progress'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && /Shipping.*Completed/.test(node.name?.value ?? '')));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Review Optional'));
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const review = `${checkout}.querySelectorAll('button')[3]`;
  await evaluate(`${review}.focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Enter', code:'Enter', windowsVirtualKeyCode:13, text:'\r'});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Enter', code:'Enter', windowsVirtualKeyCode:13});
  await waitFor(`${current} === 'Review'`);
  const disabled = `${checkout}.querySelectorAll('button')[4]`;
  assert.equal(await evaluate(`${disabled}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${disabled}.focus(); ${disabled}.click()`);
  assert.equal(await evaluate(current), 'Review');
  assert.equal(await evaluate(`document.activeElement === ${disabled}`), true);
  for (const [key, code, virtualKey, text] of [
    ['Enter', 'Enter', 13, '\r'], [' ', 'Space', 32, ' '],
  ]) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode: virtualKey, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode: virtualKey});
    assert.equal(await evaluate(current), 'Review', `disabled activation with ${code}`);
    assert.equal(await evaluate(`document.activeElement === ${disabled}`), true);
  }
  const disabledAX = await send('Accessibility.getFullAXTree');
  assert.ok(disabledAX.nodes.some(node => !node.ignored && node.role?.value === 'button'
    && node.name?.value === 'Confirm'
    && node.properties?.some(property => property.name === 'disabled' && property.value?.value === true)));
  assert.equal(await evaluate(`${checkout}.querySelectorAll('[aria-current=step]').length`), 1);
  assert.equal(await evaluate(`getComputedStyle(${setup}).flexDirection`), 'column');
  assert.equal(await evaluate(`${setup}.querySelectorAll('button').length`), 0);
  assert.match(await evaluate(`${setup}.textContent`), /Connect a repository.*Optional.*2 min.*Astryx reads/);

  const panel = title => `[...document.querySelectorAll('#stepper-examples h3')].find(h => h.textContent === 'Stepper — ${title}').nextElementSibling`;
  const list = title => `(${panel(title)}).querySelector('ol')`;
  const stepButton = (root, index) => `${root}.querySelectorAll('button.astryx-step__summary')[${index}]`;
  const activeLabel = root => `${root}.querySelector('[aria-current="step"] .astryx-step__label').textContent`;
  const compactSummary = root => `${root}.nextElementSibling`;
  const control = (root, label) => `${compactSummary(root)}.querySelector('button[aria-label="${label} step"]')`;

  // The breakpoint uses the whole measured list, not the viewport or label widths.
  await evaluate(`${checkout}.parentElement.parentElement.style.width = '560px'`);
  await waitFor(`${checkout}.clientWidth === 560 && !${checkout}.hasAttribute('data-collapsed')`);
  const widths = await evaluate(`Array.from(${checkout}.querySelectorAll('.astryx-step__connector'), e => e.getBoundingClientRect().width)`);
  assert.ok(Math.max(...widths) - Math.min(...widths) <= 1, `unequal segment widths: ${widths}`);
  await evaluate(`${checkout}.parentElement.parentElement.style.width = '559px'`);
  await waitFor(`${checkout}.hasAttribute('data-collapsed') && !!${control(checkout, 'Next')}`);
  assert.equal(await evaluate(`${checkout}.querySelectorAll('button').length`), 0);
  const compactAX = await send('Accessibility.getFullAXTree');
  assert.ok(compactAX.nodes.some(node => !node.ignored && node.name?.value === 'Confirm'));
  assert.ok(compactAX.nodes.some(node => !node.ignored && node.name?.value === 'Unavailable'));
  // An unavailable final step disables Next; an unavailable intermediate
  // step is skipped in both directions.
  assert.equal(await evaluate(`${control(checkout, 'Next')}.matches(':disabled, [aria-disabled="true"]')`), true);
  await evaluate(`${control(checkout, 'Previous')}.click()`);
  await waitFor(`${activeLabel(checkout)} === 'Payment'`);
  await evaluate(`${control(checkout, 'Previous')}.click()`);
  await waitFor(`${activeLabel(checkout)} === 'Cart'`);
  await evaluate(`${control(checkout, 'Next')}.click()`);
  await waitFor(`${activeLabel(checkout)} === 'Payment'`);
  await evaluate(`${checkout}.parentElement.parentElement.style.width = '560px'`);
  await waitFor(`!${checkout}.hasAttribute('data-collapsed') && !!${stepButton(checkout, 4)}`);
  const narrow = list('Horizontal Narrow Collapsed');
  await waitFor(`${narrow}.hasAttribute('data-collapsed') && !!${control(narrow, 'Next')}`);
  await evaluate(`${control(narrow, 'Next')}.click()`);
  await waitFor(`${activeLabel(narrow)} === 'Delivery' && ${compactSummary(narrow)}.textContent.includes('Delivery')`);
  await evaluate(`${control(narrow, 'Previous')}.click()`);
  await waitFor(`${activeLabel(narrow)} === 'Shipping' && ${compactSummary(narrow)}.textContent.includes('Where it goes')`);

  const horizontal = list('On-Track Horizontal');
  const vertical = list('On-Track Vertical');
  assert.equal(await evaluate(`${horizontal}.dataset.collapsed`), undefined);
  assert.equal(await evaluate(`getComputedStyle(${horizontal}).columnGap`), '0px');
  assert.equal(await evaluate(`getComputedStyle(${vertical}).rowGap`), '0px');
  assert.equal(await evaluate(`${vertical}.querySelectorAll('.astryx-step__description').length`), 5);
  await evaluate(`(${panel('On-Track Horizontal')}).style.width = '400px'`);
  await waitFor(`${horizontal}.hasAttribute('data-collapsed') && !!${compactSummary(horizontal)}`);
  assert.equal(await evaluate(`${horizontal}.querySelectorAll('li > .astryx-step__indicator').length`), 5);
  assert.equal(await evaluate(`${compactSummary(horizontal)}.querySelectorAll('.astryx-step__indicator').length`), 0);

  const custom = list('Custom Content');
  assert.equal(await evaluate(`${custom}.querySelectorAll('input').length`), 2);
  await evaluate(`${stepButton(custom, 1)}.click()`);
  await waitFor(`${custom}.textContent.includes('Next.js 15') && !${custom}.querySelector('input')`);
  await evaluate(`${stepButton(custom, 2)}.click()`);
  await waitFor(`${custom}.textContent.includes('First deploy takes a few minutes') && !${custom}.textContent.includes('Next.js 15')`);
  const modes = `(${panel('Indicator Modes')})`;
  const indicator = mode => `${modes}.querySelector('ol[aria-label="${mode}"] .astryx-step__indicator')`;
  assert.equal(await evaluate(`!!${indicator('None')}`), false);
  assert.equal(await evaluate(`!!${indicator('Auto')}.querySelector('svg path')`), true);
  assert.equal(await evaluate(`${indicator('Number')}.textContent`), '1');
  assert.equal(await evaluate(`!!${indicator('Custom icon')}.querySelector('svg')`), true);
  const status = list('Validation Status');
  assert.equal(await evaluate(`${status}.querySelectorAll('.astryx-step__indicator[data-status="success"]').length`), 2);
  assert.match(await evaluate(`${status}.querySelector('li[data-status="error"] button').textContent`), /Identity document.*Error/);
  assert.equal(await evaluate(`!!${status}.querySelector('.astryx-step__indicator[data-status="accent"]')`), true);

  const motion = list('Checkout Progress');
  const animated = `${motion}.querySelector('.astryx-step__connector[data-animate]')`;
  const activeFill = `getComputedStyle(${motion}.querySelector('[aria-current="step"] .astryx-step__connector'), '::before')`;
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  assert.equal(await evaluate(`!!${animated}`), false);
  await evaluate(`${motion}.dataset.fillRuns = '0'; ${motion}.addEventListener('transitionrun', event => {
    if (event.pseudoElement === '::before' && event.target.classList.contains('astryx-step__connector')) {
      ${motion}.dataset.fillRuns = String(Number(${motion}.dataset.fillRuns) + 1);
      // Freeze the actual CSS transition before polling can miss a short
      // duration. Sampling its timeline proves paint interpolation, not just
      // the presence of a linear timing-function declaration.
      for (const animation of event.target.getAnimations({subtree: true})) animation.pause();
    }
  }); ${stepButton(motion, 3)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Review' && ${motion}.dataset.fillRuns === '1'`);
  assert.equal(await evaluate(`${activeFill}.transitionTimingFunction`), 'linear');
  const samples = await evaluate(`(() => {
    const connector = ${motion}.querySelector('.astryx-step__connector[data-animate]');
    const animation = connector.getAnimations({subtree: true})[0];
    if (!animation) return null;
    const duration = Number(animation.effect.getTiming().duration);
    const scales = [0.25, 0.5, 0.75].map(fraction => {
      animation.currentTime = duration * fraction;
      return new DOMMatrixReadOnly(getComputedStyle(connector, '::before').transform).a;
    });
    return {duration, scales};
  })()`);
  assert.ok(samples && samples.duration > 0, 'one-step advance must animate actual fill');
  for (const [index, expected] of [0.25, 0.5, 0.75].entries()) {
    assert.ok(Math.abs(samples.scales[index] - expected) < 0.02,
      `constant-speed fill at ${expected}: ${samples.scales}`);
  }
  await evaluate(`${stepButton(motion, 2)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Payment' && !${animated}`);
  assert.equal(await evaluate(`${activeFill}.transform`), 'none');
  await evaluate(`${stepButton(motion, 0)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Cart' && !${animated}`);
  await evaluate(`${stepButton(motion, 2)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Payment' && !${animated}`);
  assert.equal(await evaluate(`${activeFill}.transform`), 'none');

  // Change motion preference during an in-flight (paused) single advance.
  await evaluate(`${stepButton(motion, 3)}.click()`);
  await waitFor(`${motion}.dataset.fillRuns === '2'`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor(`${activeFill}.transform === 'none'`);
  assert.equal(await evaluate(`${motion}.getAnimations({subtree: true}).length`), 0);
  await evaluate(`${stepButton(motion, 2)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Payment'`);
  await evaluate(`${stepButton(motion, 3)}.click()`);
  await waitFor(`${activeLabel(motion)} === 'Review' && ${activeFill}.transform === 'none'`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  assert.equal(await evaluate(`${activeFill}.transform`), 'none');
  assert.equal(await evaluate(`${motion}.dataset.fillRuns`), '2');
  assert.deepEqual(exceptions, []);
  console.log('Stepper: named layouts, compact threshold and controls, accessible states, status and fill motion passed');
});
