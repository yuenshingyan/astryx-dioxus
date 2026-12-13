import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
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
  // All documented parts belong to the same single Step in its owning list.
  assert.deepEqual(await evaluate(`(() => {
    const step = ${setup};
    const row = step.querySelector('.astryx-step__row');
    const label = row.querySelector('.astryx-step__label');
    const optional = row.querySelector('.astryx-step__optional');
    const trailing = row.lastElementChild;
    const description = step.querySelector('.astryx-step__description');
    return {
      count: step.parentElement.children.length,
      orientation: step.parentElement.dataset.orientation,
      indicator: !!row.querySelector('.astryx-step__indicator[data-indicator="current"]'),
      label: label.textContent,
      optional: optional.textContent,
      trailing: trailing.textContent,
      trailingAfterLabel: trailing.getBoundingClientRect().left >= label.getBoundingClientRect().right,
      description: description.textContent,
      descriptionBelow: description.getBoundingClientRect().top >= row.getBoundingClientRect().bottom,
    };
  })()`), {
    count: 1,
    orientation: 'vertical',
    indicator: true,
    label: 'Connect a repository',
    optional: '•Optional',
    trailing: '2 min',
    trailingAfterLabel: true,
    description: 'Astryx reads your build settings from the default branch',
    descriptionBelow: true,
  });
  assert.deepEqual(await evaluate(`Array.from(${billing}.querySelectorAll('input'), node => node.placeholder)`), ['1 Hacker Way', 'Menlo Park']);
  assert.equal(await evaluate(`${billing}.querySelectorAll('.astryx-step__content button').length`), 1);
  assert.equal(await evaluate(`${billing}.querySelector('.astryx-step__content button').textContent`), 'Save address');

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
  assert.equal(await evaluate(`getComputedStyle(${label}).overflowX`), 'hidden');
  assert.equal(await evaluate(`${label}.textContent`), 'Billing address');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Billing address'));
  await evaluate(`${billing}.style.width = '100%'`);

  const modes = `document.querySelector('#step-indicator-modes')`;
  const marker = title => `${modes}.querySelector('ol[aria-label="${title}"] .astryx-step__indicator')`;
  assert.equal(await evaluate(`!!${marker('auto (default)')}.querySelector('svg path')`), true);
  assert.equal(await evaluate(`${marker('number')}.textContent`), '1');
  assert.equal(await evaluate(`!!${marker('Custom node')}.querySelector('.astryx-icon')`), true);
  assert.equal(await evaluate(`${marker('none')} === null`), true);
  assert.deepEqual(await evaluate(`Array.from(${modes}.querySelectorAll('ol'), list => ({
    count: list.children.length,
    phase: list.querySelector('li').dataset.progress,
    label: list.querySelector('.astryx-step__label').textContent,
    decorative: list.querySelector('.astryx-step__indicator')?.getAttribute('aria-hidden') ?? null,
  }))`), [
    {count: 1, phase: 'completed', label: 'Verify email', decorative: 'true'},
    {count: 1, phase: 'completed', label: 'Verify email', decorative: 'true'},
    {count: 1, phase: 'completed', label: 'Verify email', decorative: 'true'},
    {count: 1, phase: 'completed', label: 'Verify email', decorative: null},
    {count: 1, phase: 'current', label: 'Verify email', decorative: 'true'},
  ]);
  const spinner = marker('Spinner (in progress)');
  assert.equal(await evaluate(`getComputedStyle(${spinner}.querySelector('.astryx-spinner__arc')).stroke === getComputedStyle(${spinner}).color`), true);
  assert.equal(await evaluate(`getComputedStyle(${spinner}.querySelector('.astryx-spinner__rotor')).animationName`), 'astryx-spinner-rotation');
  assert.equal(await evaluate(`${spinner}.querySelector('.astryx-spinner').dataset.shade`), 'inherit');
  // Sample actual paint over time, rather than merely checking an animation name.
  await evaluate(`window.stepSpinnerTransform = getComputedStyle(${spinner}.querySelector('.astryx-spinner__rotor')).transform`);
  await waitFor(`getComputedStyle(${spinner}.querySelector('.astryx-spinner__rotor')).transform !== window.stepSpinnerTransform`);
  assert.ok(await evaluate(`Array.from(${modes}.querySelectorAll('.astryx-step__indicator')).every(node => {
    const {width, height} = node.getBoundingClientRect();
    return width === 16 && height === 16;
  })`));

  assert.ok(await evaluate(`(() => {
    const offsets = Array.from(${modes}.querySelectorAll('.astryx-step__indicator'), marker => {
      const summary = marker.closest('.astryx-step__summary');
      return summary.querySelector('.astryx-step__label').getBoundingClientRect().left - summary.getBoundingClientRect().left;
    });
    return offsets.every(offset => Math.abs(offset - offsets[0]) < 1);
  })()`));

  const states = `document.querySelector('#step-states')`;
  assert.deepEqual(await evaluate(`Array.from(${states}.querySelectorAll('ol'), list => {
    const step = list.querySelector('li');
    return {
      title: list.getAttribute('aria-label'), count: list.children.length,
      phase: step.dataset.progress, current: step.getAttribute('aria-current'),
      status: step.dataset.status ?? null, disabled: step.hasAttribute('data-disabled'),
      indicator: step.querySelector('.astryx-step__indicator').dataset.indicator,
      filled: step.querySelector('.astryx-step__connector').hasAttribute('data-filled'),
    };
  })`), [
    {title: 'Completed', count: 1, phase: 'completed', current: null, status: null, disabled: false, indicator: 'completed', filled: true},
    {title: 'Current', count: 1, phase: 'current', current: 'step', status: null, disabled: false, indicator: 'current', filled: true},
    {title: 'Upcoming', count: 1, phase: 'upcoming', current: null, status: null, disabled: false, indicator: 'number', filled: false},
    {title: 'Disabled', count: 1, phase: 'upcoming', current: null, status: null, disabled: true, indicator: 'number', filled: false},
    {title: 'Completed, with a status', count: 1, phase: 'completed', current: null, status: 'warning', disabled: false, indicator: 'status', filled: true},
  ]);
  // A warning changes the marker, not the completed connector's paint.
  assert.equal(await evaluate(`(() => {
    const connector = title => ${states}.querySelector('ol[aria-label="' + title + '"] .astryx-step__connector');
    return getComputedStyle(connector('Completed'), '::before').backgroundColor ===
      getComputedStyle(connector('Completed, with a status'), '::before').backgroundColor;
  })()`), true);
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
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${form}.querySelector('input').focus()`);
  await send('Input.insertText', {text: '42 Test Street'});
  await waitFor(`${form}.querySelector('input').value === '42 Test Street'`);
  await evaluate(`${form}.querySelector('button').click()`);
  await waitFor(`${billing}.querySelector('li:last-child').matches('[aria-current="step"]') && !${billing}.querySelector('input')`);
  assert.deepEqual(await evaluate(`Array.from(${billing}.querySelectorAll('.astryx-step__content button'), node => node.textContent)`), ['Edit address']);
  assert.equal(await evaluate(`${address}.querySelector('.astryx-step__content').children.length`), 0);
  assert.equal(await evaluate(`!!${addressMarker}.querySelector('svg path')`), true);
  assert.deepEqual(await evaluate(markerGeometry), currentGeometry);
  await evaluate(`${billing}.querySelector('li:last-child .astryx-step__content button').click()`);
  await waitFor(`${address}.matches('[aria-current="step"]') && !!${billing}.querySelector('input')`);
  assert.equal(await evaluate(`${form}.querySelector('input').value`), '42 Test Street');
  assert.equal(await evaluate(`${billing}.querySelector('li:last-child .astryx-step__content').children.length`), 0);
  assert.deepEqual(await evaluate(`Array.from(${billing}.querySelectorAll('.astryx-step__content button'), node => node.textContent)`), ['Save address']);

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
