import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral/computed-style checks only; this is not a pinned raster comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8213'});
  const sample = name => `document.getElementById('collapsible-catalog-${name}')`;
  const rows = name => `Array.from(${sample(name)}.querySelectorAll('.astryx-collapsible-trigger'))`;
  const states = name => `${rows(name)}.map(button => button.getAttribute('aria-expanded'))`;
  const settled = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const expectStates = async (name, expected) => {
    await waitFor(`JSON.stringify(${states(name)}) === '${JSON.stringify(expected)}'`);
    assert.deepEqual(await evaluate(`${rows(name)}.map(button => {
      const panel = document.getElementById(button.getAttribute('aria-controls'));
      return panel !== null && panel.hidden === (button.getAttribute('aria-expanded') === 'false');
    })`), expected.map(() => true), `${name}: linked panel visibility`);
  };
  const activate = async (name, index) => {
    await evaluate(`${rows(name)}[${index}].click()`);
    await settled();
  };
  await waitFor(`${sample('hook')}?.querySelector('button')`);

  // Collapsible:05 — requests flow back through the owner; navigation clamps.
  const control = label => `Array.from(${sample('controlled')}.querySelectorAll('button')).find(button => button.textContent.trim() === '${label}')`;
  const expectStep = async (index) => {
    await expectStates('controlled', [0, 1, 2].map(i => String(i === index)));
    assert.ok(await evaluate(`${sample('controlled')}.textContent.includes('Step ${index + 1} of 3')`));
    for (const [label, disabled] of [['Previous', index === 0], ['Next', index === 2]]) {
      assert.equal(await evaluate(`${control(label)}.getAttribute('aria-disabled') === 'true'`), disabled);
    }
  };
  const navigate = async label => {
    await evaluate(`${control(label)}.click()`);
    await settled();
  };
  await expectStep(0);
  await navigate('Previous');
  await expectStep(0);
  await activate('controlled', 0); // Owner rejects clearing its current step.
  await expectStep(0);
  await navigate('Next');
  await expectStep(1);
  await navigate('Next');
  await expectStep(2);
  await navigate('Next');
  await expectStep(2);
  await activate('controlled', 0); // Direct selection updates external navigation.
  await expectStep(0);
  await navigate('Next');
  await navigate('Previous');
  await expectStep(0);

  // Collapsible:06 — all four questions, not merely the first, use body-semibold.
  await expectStates('faq', ['true', 'false', 'false', 'false']);
  assert.equal(await evaluate(`${sample('faq')}.querySelectorAll('.astryx-card').length`), 0);
  assert.equal(await evaluate(`${sample('faq')}.querySelector('.astryx-collapsible-group').dataset.density`), 'balanced');
  assert.deepEqual(await evaluate(`${rows('faq')}.map((button, index) => {
    const row = button.parentElement;
    const question = button.querySelector('[data-type="body"]');
    const panel = document.getElementById(button.getAttribute('aria-controls'));
    const answer = panel.querySelector('[data-type="body"]');
    const token = name => getComputedStyle(row).getPropertyValue(name).trim();
    const probe = document.createElement('div');
    probe.style.width = 'var(--spacing-2)';
    row.append(probe);
    const padding = getComputedStyle(probe).width;
    probe.remove();
    const triggerStyle = getComputedStyle(button);
    const rowStyle = getComputedStyle(row);
    return !!question && !!answer &&
      getComputedStyle(question).fontWeight === token('--font-weight-semibold') &&
      getComputedStyle(question).fontSize === getComputedStyle(answer).fontSize &&
      triggerStyle.paddingBlockStart === padding &&
      triggerStyle.paddingBlockEnd === padding &&
      getComputedStyle(panel).paddingBlockEnd === padding &&
      rowStyle.borderBlockStartWidth === (index === 0 ? '0px' : token('--border-width')) &&
      (index === 0 || rowStyle.borderBlockStartStyle === 'solid');
  })`), [true, true, true, true]);
  await activate('faq', 2);
  await expectStates('faq', ['false', 'false', 'true', 'false']);
  assert.ok(await evaluate(`${sample('faq')}.querySelector('a[href="#export"]').getBoundingClientRect().height > 0`));
  await activate('faq', 2);
  await expectStates('faq', ['false', 'false', 'false', 'false']);

  // Collapsible:07 — custom markup is driven directly by the headless hook.
  const hookButton = `${sample('hook')}.querySelector('button')`;
  const detailsId = await evaluate(`${hookButton}.getAttribute('aria-controls')`);
  assert.ok(detailsId);
  assert.equal(await evaluate(`${sample('hook')}.querySelectorAll('.astryx-collapsible').length`), 0);
  for (const [index, isOpen] of [true, false, true, false, true].entries()) {
    if (index > 0) {
      await evaluate(`${hookButton}.click()`);
    }
    await waitFor(`${hookButton}.getAttribute('aria-expanded') === '${isOpen}'`);
    assert.equal(await evaluate(`${hookButton}.textContent.trim()`), isOpen ? 'Hide details' : 'Show details');
    assert.equal(await evaluate(`${hookButton}.getAttribute('aria-controls')`), detailsId);
    assert.equal(await evaluate(`document.getElementById(${JSON.stringify(detailsId)}) !== null`), isOpen);
    if (isOpen) {
      assert.equal(await evaluate(`document.getElementById(${JSON.stringify(detailsId)}).getAttribute('role')`), 'region');
      assert.equal(await evaluate(`document.getElementById(${JSON.stringify(detailsId)}).getAttribute('aria-label')`), 'Release checklist details');
    }
  }

  // Collapsible:08 — closing one item must not close either of the others.
  await expectStates('multiple', ['true', 'true', 'false']);
  assert.deepEqual(await evaluate(`Array.from(${sample('multiple')}.children).map(card =>
    card.classList.contains('astryx-card') && card.querySelectorAll('.astryx-collapsible').length === 1
  )`), [true, true, true]);
  for (const [index, expected] of [
    [2, ['true', 'true', 'true']], [0, ['false', 'true', 'true']],
    [1, ['false', 'false', 'true']], [2, ['false', 'false', 'false']],
    [1, ['false', 'true', 'false']], [0, ['true', 'true', 'false']],
  ]) {
    await activate('multiple', index);
    await expectStates('multiple', expected);
  }
  // Collapsible:09 — three peer rows share one Card and a single selection.
  await expectStates('showcase', ['false', 'true', 'false']);
  assert.ok(await evaluate(`${sample('showcase')}.classList.contains('astryx-card')`));
  assert.equal(await evaluate(`${sample('showcase')}.querySelectorAll('.astryx-card, .astryx-collapsible-group').length`), 0);
  assert.deepEqual(await evaluate(`${rows('showcase')}.map(button => button.textContent.trim())`), ['General', 'Notifications', 'Privacy']);
  const expectPeerLabels = async name => {
    assert.deepEqual(await evaluate(`${rows(name)}.map(button => {
      const label = button.querySelector('.astryx-collapsible-trigger__label [data-type="body"]');
      return !!label && getComputedStyle(label).fontWeight === getComputedStyle(label).getPropertyValue('--font-weight-semibold').trim();
    })`), [true, true, true], `${name}: body-semibold peer labels`);
  };
  await expectPeerLabels('showcase');
  assert.equal(await evaluate(`document.getElementById(${rows('showcase')}[1].getAttribute('aria-controls')).querySelectorAll('[data-type="body"]').length`), 2);
  for (const [index, expected] of [
    [0, ['true', 'false', 'false']], [2, ['false', 'false', 'true']],
    [1, ['false', 'true', 'false']], [1, ['false', 'false', 'false']],
  ]) {
    await activate('showcase', index);
    await expectStates('showcase', expected);
  }

  // Collapsible:10 — defaultValue selects General across separate Sections.
  await expectStates('single', ['true', 'false', 'false']);
  assert.deepEqual(await evaluate(`${rows('single')}.map(button => button.textContent.trim())`), ['General', 'Privacy', 'Notifications']);
  assert.deepEqual(await evaluate(`Array.from(${sample('single')}.children).map(wrapper => {
    const section = wrapper.querySelector('.astryx-section');
    const button = section?.querySelector('.astryx-collapsible-trigger');
    if (!section || !button || section.querySelectorAll('.astryx-collapsible').length !== 1) return false;
    const style = getComputedStyle(button);
    const probe = document.createElement('span');
    probe.style.fontSize = 'var(--text-large-size)';
    button.append(probe);
    const largeSize = getComputedStyle(probe).fontSize;
    probe.remove();
    return style.fontSize === largeSize &&
      style.fontWeight === style.getPropertyValue('--font-weight-semibold').trim() &&
      button.querySelector('.astryx-collapsible-trigger__label').children.length === 0;
  })`), [true, true, true], 'single: each Section has a default large-semibold heading trigger');
  for (const [index, expected] of [
    [1, ['false', 'true', 'false']], [2, ['false', 'false', 'true']],
    [0, ['true', 'false', 'false']], [0, ['false', 'false', 'false']],
  ]) {
    await activate('single', index);
    await expectStates('single', expected);
  }

  // Collapsible:11 — hand-placed Dividers, no Card or group-owned row chrome.
  await expectStates('with-dividers', ['true', 'true', 'true']);
  assert.equal(await evaluate(`${sample('with-dividers')}.querySelectorAll('.astryx-card, .astryx-collapsible-group, [data-divided="true"]').length`), 0);
  assert.deepEqual(await evaluate(`Array.from(${sample('with-dividers')}.children).map(node =>
    node.classList.contains('astryx-collapsible') ? 'row' : node.classList.contains('astryx-divider') ? 'divider' : 'unexpected'
  )`), ['row', 'divider', 'row', 'divider', 'row']);
  assert.deepEqual(await evaluate(`${rows('with-dividers')}.map(button => button.textContent.trim())`), ['Deployment details', 'Environment variables', 'Rollback']);
  await expectPeerLabels('with-dividers');
  assert.deepEqual(await evaluate(`${rows('with-dividers')}.map(button => {
    const panel = document.getElementById(button.getAttribute('aria-controls'));
    const answer = panel.querySelector('[data-type="body"]');
    const metadata = panel.querySelector('[data-type="supporting"]');
    return !!answer && !!metadata && answer.parentElement === metadata.parentElement &&
      answer.nextElementSibling === metadata &&
      metadata.getBoundingClientRect().top >= answer.getBoundingClientRect().bottom &&
      parseFloat(getComputedStyle(metadata).fontSize) < parseFloat(getComputedStyle(answer).fontSize);
  })`), [true, true, true], 'with-dividers: smaller supporting metadata below each answer');
  assert.deepEqual(await evaluate(`${rows('with-dividers')}.map(button =>
    document.getElementById(button.getAttribute('aria-controls')).querySelector('[data-type="supporting"]').textContent.trim()
  )`), [
    'Deployed by Sarah Chen · April 18, 3:42 PM · 2m 14s',
    'Last updated March 30 by the deploy bot',
    'Previous build 4,181 · expires in 19h',
  ]);
  assert.equal(await evaluate(`${sample('with-dividers')}.querySelector('code').textContent`), 'main');
  for (const [index, expected] of [
    [0, ['false', 'true', 'true']], [1, ['false', 'false', 'true']],
    [2, ['false', 'false', 'false']], [0, ['true', 'false', 'false']],
    [2, ['true', 'false', 'true']], [1, ['true', 'true', 'true']],
  ]) {
    await activate('with-dividers', index);
    await expectStates('with-dividers', expected);
  }
  assert.deepEqual(exceptions, []);
  console.log('Collapsible closure 05–11: catalog behavior and computed-style assertions passed (not visual parity)');
});
