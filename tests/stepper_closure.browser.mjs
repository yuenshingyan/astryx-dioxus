import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8260'});
  await waitFor('document.querySelector("#stepper-closure-states ol")');
  const panel = title => `([...document.querySelectorAll('#stepper-examples h3')].find(h => h.textContent === 'Stepper — ${title}').nextElementSibling)`;
  const recipe = title => `${panel(title)}.querySelector('ol')`;
  const current = root => `${root}.querySelector('[aria-current="step"] .astryx-step__label').textContent`;
  const button = (root, index) => `${root}.querySelectorAll('button.astryx-step__summary')[${index}]`;
  const kinds = root => `Array.from(${root}.querySelectorAll('.astryx-step__indicator'), e => e.dataset.indicator)`;

  // Stepper:09: test the actual checkout recipe, not the separate disabled-state fixture.
  const checkout = recipe('Checkout Progress');
  await evaluate(`${panel('Checkout Progress')}.style.width = '640px'`);
  await waitFor(`!${checkout}.hasAttribute('data-collapsed') && ${checkout}.clientWidth === 640`);
  assert.equal(await evaluate(current(checkout)), 'Payment');
  assert.equal(await evaluate(`${checkout}.dataset.orientation`), 'horizontal');
  assert.deepEqual(await evaluate(kinds(checkout)), ['completed', 'completed', 'current', 'number', 'number']);
  const segments = await evaluate(`Array.from(${checkout}.querySelectorAll('.astryx-step__connector'), e => e.getBoundingClientRect().width)`);
  assert.equal(segments.length, 5);
  assert.ok(Math.min(...segments) > 0 && Math.max(...segments) - Math.min(...segments) <= 1, `checkout segments: ${segments}`);
  for (const index of [4, 0, 3, 1, 2]) {
    await evaluate(`${button(checkout, index)}.click()`);
    await waitFor(`${current(checkout)} === '${['Cart', 'Shipping', 'Payment', 'Review', 'Confirm'][index]}'`);
    assert.deepEqual(await evaluate(kinds(checkout)), Array.from({length: 5}, (_, i) => i < index ? 'completed' : i === index ? 'current' : 'number'));
  }

  // Stepper:10: only the active slice mounts; caller-owned drafts survive navigation.
  const custom = recipe('Custom Content');
  assert.equal(await evaluate(`getComputedStyle(${custom}).flexDirection`), 'column');
  assert.equal(await evaluate(current(custom)), 'Project details');
  assert.equal(await evaluate(`${custom}.querySelectorAll('input').length`), 2);
  await evaluate(`Array.from(${custom}.querySelectorAll('input')).forEach((input, index) => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ['Closure project', 'https://example.test/repo'][index]);
    input.dispatchEvent(new Event('input', {bubbles: true}));
  })`);
  const action = label => `Array.from(${custom}.querySelectorAll('button')).find(b => b.textContent.trim() === '${label}')`;
  await evaluate(`${action('Continue')}.click()`);
  await waitFor(`${current(custom)} === 'Review the build' && !!${custom}.querySelector('.astryx-card')`);
  assert.equal(await evaluate(`${custom}.querySelectorAll('input').length`), 0);
  assert.match(await evaluate(`${custom}.querySelector('.astryx-card').textContent`), /Next.js 15.*Detected.*next build.*\.next.*Node 20/);
  await evaluate(`${action('Back')}.click()`);
  await waitFor(`${custom}.querySelectorAll('input').length === 2`);
  assert.deepEqual(await evaluate(`Array.from(${custom}.querySelectorAll('input'), input => input.value)`), ['Closure project', 'https://example.test/repo']);
  await evaluate(`${action('Continue')}.click()`);
  await waitFor(`!!${action('Looks right')}`);
  await evaluate(`${action('Looks right')}.click()`);
  await waitFor(`${current(custom)} === 'Deploy' && !!${custom}.querySelector('.astryx-banner')`);
  assert.equal(await evaluate(`${custom}.querySelectorAll('input, .astryx-card').length`), 0);
  assert.match(await evaluate(`${custom}.querySelector('.astryx-banner').textContent`), /First deploy takes a few minutes.*Later deploys reuse the build cache/);
  await evaluate(`${action('Back')}.click()`);
  await waitFor(`${current(custom)} === 'Review the build' && !${custom}.querySelector('.astryx-banner')`);
  await evaluate(`${action('Looks right')}.click()`);
  await waitFor(`!!${action('Deploy now')}`);
  await evaluate(`${action('Deploy now')}.click()`);
  await waitFor(`${current(custom)} === 'Live'`);
  assert.equal(await evaluate(`${custom}.querySelectorAll('input, .astryx-card, .astryx-banner').length`), 0);

  // Stepper:11: every mode shares controlled state, including backward jumps.
  const mode = name => `${panel('Indicator Modes')}.querySelector('ol[aria-label="${name}"]')`;
  const originalPaths = await evaluate(`Array.from(${mode('Custom icon')}.querySelectorAll('svg path'), p => p.getAttribute('d'))`);
  assert.equal(new Set(originalPaths).size, 4);
  for (const [clickedMode, index] of [['Auto', 2], ['None', 3], ['Number', 0], ['Custom icon', 1]]) {
    await evaluate(`${button(mode(clickedMode), index)}.click()`);
    for (const name of ['None', 'Auto', 'Number', 'Custom icon']) {
      const root = mode(name);
      await waitFor(`${current(root)} === '${['Account', 'Profile', 'Settings', 'Review'][index]}'`);
      const expected = name === 'None' ? [] : name === 'Auto'
        ? Array.from({length: 4}, (_, i) => i < index ? 'completed' : i === index ? 'current' : 'number')
        : Array(4).fill(name === 'Number' ? 'number' : 'custom');
      assert.deepEqual(await evaluate(kinds(root)), expected);
      assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-step__indicator:not([aria-hidden="true"])').length`), 0);
    }
    assert.deepEqual(await evaluate(`Array.from(${mode('Number')}.querySelectorAll('.astryx-step__indicator'), e => e.textContent)`), ['1', '2', '3', '4']);
    assert.deepEqual(await evaluate(`Array.from(${mode('Custom icon')}.querySelectorAll('svg path'), p => p.getAttribute('d'))`), originalPaths);
  }

  // Stepper:12: geometry checks are behavioral evidence, NOT raster parity.
  const track = recipe('On-Track Horizontal');
  await waitFor(`${track}.clientWidth === 560 && !${track}.hasAttribute('data-collapsed')`);
  const geometry = await evaluate(`Array.from(${track}.children, step => {
    const rect = selector => step.querySelector(selector).getBoundingClientRect();
    const node = rect(':scope > .astryx-step__indicator');
    const label = rect('.astryx-step__label');
    const rail = rect('.astryx-step__connector');
    return {nodeX: node.x + node.width / 2, nodeY: node.y + node.height / 2,
      labelX: label.x + label.width / 2, labelTop: label.top,
      nodeBottom: node.bottom, railX: rail.x, railY: rail.y + rail.height / 2,
      railEnd: rail.right, railVisible: getComputedStyle(step.querySelector('.astryx-step__connector')).display !== 'none'};
  })`);
  assert.equal(geometry.length, 5);
  geometry.forEach((item, index) => {
    assert.ok(Math.abs(item.nodeX - item.labelX) <= 1, `label center ${index}`);
    assert.ok(item.labelTop >= item.nodeBottom, `label below node ${index}`);
    assert.equal(item.railVisible, index < 4);
    if (index < 4) {
      assert.ok(Math.abs(item.nodeY - item.railY) <= 1, `rail center ${index}`);
      assert.ok(Math.abs(item.railX - item.nodeX) <= 1, `rail starts at node ${index}`);
      assert.ok(Math.abs(item.railEnd - geometry[index + 1].nodeX) <= 1, `continuous span ${index}`);
    }
  });
  for (const index of [4, 0, 2]) {
    await evaluate(`${button(track, index)}.click()`);
    await waitFor(`${current(track)} === '${['Workspace', 'Team', 'Integrations', 'Import', 'Launch'][index]}'`);
    assert.deepEqual(await evaluate(kinds(track)), Array(5).fill('number'));
  }

  const list = label => `document.querySelector('#stepper-closure-states ol[aria-label="${label}"]')`;
  for (const variant of ['controls', 'label', 'hidden']) {
    for (const navigable of [false, true]) {
      const root = list(`Closure ${variant} ${navigable}`);
      // Custom threshold: three steps * 100px, equality remains expanded.
      await waitFor(`${root}.clientWidth === 300 && !${root}.hasAttribute('data-collapsed')`);
      assert.equal(await evaluate(`${root}.querySelectorAll('button').length`), navigable ? 3 : 0);
      await evaluate(`${root}.parentElement.parentElement.style.width = '299px'`);
      await waitFor(`${root}.hasAttribute('data-collapsed')`);
      assert.equal(await evaluate(`${root}.querySelectorAll('button').length`), 0);
      // Scope the accessibility assertion to this list, not similarly named
      // steps elsewhere in the showcase. HiddenLabel must preserve names too.
      const {nodes} = await send('Accessibility.getFullAXTree');
      const axList = nodes.find(node => !node.ignored && node.role?.value === 'list'
        && node.name?.value === `Closure ${variant} ${navigable}`);
      assert.ok(axList, `missing compact list: ${variant} ${navigable}`);
      const byId = new Map(nodes.map(node => [node.nodeId, node]));
      const names = [];
      const visit = node => {
        if (!node.ignored && node.name?.value) names.push(node.name.value);
        for (const id of node.childIds ?? []) if (byId.has(id)) visit(byId.get(id));
      };
      visit(axList);
      for (const name of ['Account', 'Profile', 'Review']) {
        assert.ok(names.includes(name), `compact AX name missing: ${name}: ${names}`);
      }
      assert.equal(await evaluate(`${root}.closest('nav')`), null);
      assert.equal(await evaluate(`${root}.querySelectorAll('.astryx-step__connector').length`), 3);
      assert.equal(await evaluate(`getComputedStyle(${root}).flexDirection`), 'row');
      const summary = `${root}.parentElement.querySelector('.astryx-stepper-summary')`;
      assert.equal(await evaluate(`!!${summary}`), variant !== 'hidden');
      if (variant !== 'hidden') {
        assert.match(await evaluate(`${summary}.textContent`), /Profile.*Your details/);
        assert.equal(await evaluate(`${summary}.querySelector('.astryx-stepper-summary__body').getAttribute('aria-hidden')`), 'true');
        assert.equal(await evaluate(`getComputedStyle(${root}.querySelector('.astryx-step__connector')).height`), '4px');
        assert.equal(await evaluate(`${summary}.querySelectorAll('button').length`),
          variant === 'controls' && navigable ? 2 : 0);
      }
      assert.deepEqual(await evaluate(`Array.from(${root}.children, e => e.dataset.progress)`),
        ['completed', 'current', 'upcoming']);
      if (variant === 'controls' && navigable) {
        await evaluate(`${summary}.querySelector('button[aria-label="Next step"]').click()`);
        await waitFor(`document.querySelector('#stepper-closure-request').textContent === 'Requested step: 2'`);
        // Callback emits a zero-based request; Stepper must not take ownership.
        assert.equal(await evaluate(`${root}.querySelector('[aria-current="step"]').textContent.includes('Profile')`), true);
      }
      await evaluate(`${root}.parentElement.parentElement.style.width = '300px'`);
      await waitFor(`!${root}.hasAttribute('data-collapsed')`);
    }
  }
  for (const [density, padding] of [['compact', 4], ['balanced', 8], ['spacious', 12]]) {
    for (const orientation of ['Horizontal', 'Vertical']) {
      const root = list(`Closure ${density} ${orientation}`);
      assert.equal(await evaluate(`${root}.hasAttribute('data-collapsed')`), false);
      assert.equal(await evaluate(`getComputedStyle(${root}).flexDirection`), orientation === 'Horizontal' ? 'row' : 'column');
      assert.equal(await evaluate(`getComputedStyle(${root}).gap`), '0px');
      const step = `${root}.querySelector('li')`;
      assert.equal(await evaluate(`parseFloat(getComputedStyle(${step}).paddingBottom)`), padding);
      // The consumed fallback, not an unset custom-property string, proves 0px.
      assert.equal(await evaluate(`getComputedStyle(${step}.querySelector('.astryx-step__connector')).clipPath`),
        orientation === 'Horizontal' ? 'inset(0px 8px)' : 'inset(8px 0px)');
      if (orientation === 'Vertical') {
        await evaluate(`${root}.parentElement.style.width = '100px'`);
        assert.equal(await evaluate(`${root}.hasAttribute('data-collapsed')`), false);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Stepper closure: collapse variants, controlled requests, density/orientation, zero connector gap');
});
