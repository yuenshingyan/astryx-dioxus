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
  assert.deepEqual(exceptions, []);
  console.log('Collapsible closure 05–08: controlled navigation, FAQ tokens, headless disclosure, independent Cards passed');
});
