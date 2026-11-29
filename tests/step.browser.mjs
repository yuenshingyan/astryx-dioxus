import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8260'});
  const section = `document.querySelector('#step-examples')`;
  const billing = `document.querySelector('#step-billing-workflow')`;
  await waitFor(`${billing}?.querySelector('input')`);
  assert.deepEqual(await evaluate(`Array.from(${section}.querySelectorAll('h2, h3'), node => node.textContent)`), [
    'Step', 'Step — Content Slot', 'Step — Indicator', 'Step — States',
  ]);
  const setup = `${section}.querySelector('ol[aria-label="Setup progress"] li')`;
  assert.match(await evaluate(`${setup}.textContent`), /Connect a repository.*Optional.*2 min.*Astryx reads/);
  assert.equal(await evaluate(`${setup}.getAttribute('aria-current')`), 'step');

  const address = `${billing}.querySelector('li:first-child')`;
  const label = `${address}.querySelector('.astryx-step__label')`;
  const description = `${address}.querySelector('.astryx-step__description')`;
  const form = `${address}.querySelector('.astryx-step__content').firstElementChild`;
  assert.deepEqual(await evaluate(`(() => {
    const textBounds = element => {
      const range = document.createRange();
      range.selectNodeContents(element);
      return range.getBoundingClientRect();
    };
    // The description is inset with padding; its outer edge is not its text edge.
    const labelX = textBounds(${label}).left;
    const descriptionBounds = textBounds(${description});
    const formBounds = ${form}.getBoundingClientRect();
    return {
      descriptionAligned: Math.abs(labelX - descriptionBounds.left) < 1,
      contentAligned: Math.abs(labelX - formBounds.left) < 1,
      contentBelowDescription: formBounds.top >= ${description}.getBoundingClientRect().bottom,
      contentOutsideButton: !${form}.closest('button'),
      descriptionLinked: ${address}.querySelector('button').getAttribute('aria-describedby') === ${description}.id,
    };
  })()`), {
    descriptionAligned: true,
    contentAligned: true,
    contentBelowDescription: true,
    contentOutsideButton: true,
    descriptionLinked: true,
  });
  assert.equal(await evaluate(`getComputedStyle(${address}).paddingBlockStart`), '8px');
  assert.equal(await evaluate(`getComputedStyle(${billing}.querySelector('li:last-child')).paddingBlockStart`), '12px');

  // The full button name remains in the accessibility tree after visual clipping.
  await evaluate(`${billing}.style.width = '100px'`);
  assert.equal(await evaluate(`${label}.scrollWidth > ${label}.clientWidth`), true);
  assert.equal(await evaluate(`getComputedStyle(${label}).textOverflow`), 'ellipsis');
  assert.equal(await evaluate(`getComputedStyle(${label}).whiteSpace`), 'nowrap');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Billing address'));
  await evaluate(`${billing}.style.width = '100%'`);

  const modes = `document.querySelector('#step-indicator-modes')`;
  const marker = title => `${modes}.querySelector('ol[aria-label="${title}"] .astryx-step__indicator')`;
  assert.equal(await evaluate(`!!${marker('auto (default)')}.querySelector('svg path')`), true);
  assert.equal(await evaluate(`${marker('number')}.textContent`), '1');
  assert.equal(await evaluate(`!!${marker('Custom node')}.querySelector('.astryx-icon')`), true);
  assert.equal(await evaluate(`${marker('none')} === null`), true);
  const spinner = marker('Spinner (in progress)');
  assert.equal(await evaluate(`getComputedStyle(${spinner}.querySelector('.astryx-spinner__arc')).stroke === getComputedStyle(${spinner}).color`), true);
  assert.equal(await evaluate(`getComputedStyle(${spinner}.querySelector('.astryx-spinner__rotor')).animationName`), 'astryx-spinner-rotation');
  assert.ok(await evaluate(`Array.from(${modes}.querySelectorAll('.astryx-step__indicator')).every(node => {
    const {width, height} = node.getBoundingClientRect();
    return width === 16 && height === 16;
  })`));

  const states = `document.querySelector('#step-states')`;
  assert.equal(await evaluate(`${states}.querySelector('ol[aria-label="Current"] .astryx-step__indicator svg').querySelectorAll('circle').length`), 2);
  const warning = `${states}.querySelector('li[data-progress="completed"][data-status="warning"]')`;
  assert.equal(await evaluate(`${warning}.querySelector('.astryx-step__connector').hasAttribute('data-filled')`), true);
  assert.match(await evaluate(`${warning}.textContent`), /Verify email.*Warning/);
  assert.equal(await evaluate(`(() => {
    const step = ${warning};
    const expected = document.createElement('span');
    expected.style.color = 'var(--color-icon-warning)';
    step.append(expected);
    const matches = getComputedStyle(step.querySelector('.astryx-step__indicator')).color === getComputedStyle(expected).color;
    expected.remove();
    return matches;
  })()`), true);
  assert.equal(await evaluate(`${states}.querySelector('ol[aria-label="Disabled"] button').getAttribute('aria-disabled')`), 'true');

  const addressMarker = `${address}.querySelector('.astryx-step__indicator')`;
  const markerGeometry = `(() => {
    const {width, height} = ${addressMarker}.getBoundingClientRect();
    return [width, height, ${label}.getBoundingClientRect().left];
  })()`;
  const currentGeometry = await evaluate(markerGeometry);
  await evaluate(`${form}.querySelector('button').click()`);
  await waitFor(`${billing}.querySelector('li:last-child').matches('[aria-current="step"]') && !${billing}.querySelector('input')`);
  assert.equal(await evaluate(`!!${addressMarker}.querySelector('svg path')`), true);
  assert.deepEqual(await evaluate(markerGeometry), currentGeometry);
  await evaluate(`${billing}.querySelector('li:last-child .astryx-step__content button').click()`);
  await waitFor(`${address}.matches('[aria-current="step"]') && !!${billing}.querySelector('input')`);

  // Resize the real observer target and verify the exact input node and its
  // component-local draft survive collapse. No caller-owned draft is involved.
  const responsive = `document.querySelector('#step-responsive-content')`;
  const track = `${responsive}.querySelector('ol')`;
  const input = `${track}.querySelector('input')`;
  const slot = `${input}.closest('.astryx-step__content')`;
  await waitFor(`${track}.clientWidth >= 224 && !${track}.hasAttribute('data-collapsed')`);
  assert.equal(await evaluate(`getComputedStyle(${track}.querySelector('li:first-child')).paddingBlockEnd`), '8px');
  assert.equal(await evaluate(`getComputedStyle(${track}.querySelector('li:last-child')).paddingBlockEnd`), '4px');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`window.stepDraftInput = ${input}; ${input}.focus()`);
  await send('Input.insertText', {text: 'Keep this draft'});
  await waitFor(`${input}.value === 'Keep this draft'`);
  await evaluate(`${responsive}.style.width = '200px'`);
  await waitFor(`${track}.hasAttribute('data-collapsed') && ${slot}.hidden`);
  assert.equal(await evaluate(`${input} === window.stepDraftInput && ${input}.getClientRects().length === 0`), true);
  await evaluate(`${responsive}.style.width = '400px'`);
  await waitFor(`!${track}.hasAttribute('data-collapsed') && !${slot}.hidden`);
  assert.equal(await evaluate(`${input} === window.stepDraftInput && ${input}.value === 'Keep this draft'`), true);

  // The previous rail segment must still reach the next node's center when
  // vertical siblings have different density offsets.
  const onTrack = `Array.from(document.querySelectorAll('#stepper-examples h3'))
    .find(node => node.textContent === 'Stepper — On-Track Vertical').nextElementSibling.querySelector('ol')`;
  assert.equal(await evaluate(`(() => {
    const [first, second] = ${onTrack}.children;
    first.dataset.density = 'spacious';
    second.dataset.density = 'compact';
    const rail = first.querySelector('.astryx-step__connector').getBoundingClientRect();
    const node = second.querySelector('.astryx-step__indicator').getBoundingClientRect();
    return Math.abs(rail.bottom - (node.top + node.height / 2)) < 1 &&
      Math.abs(rail.left + rail.width / 2 - (node.left + node.width / 2)) < 1;
  })()`), true);
  assert.deepEqual(exceptions, []);
  console.log('Step: named examples, indicator rendering, accessible ellipsis, content placement and retention passed');
});
