import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8220'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const basic = query('#side-nav-item-basic nav');
  const showcase = query('#side-nav-item-showcase nav');
  const nav = query('#side-nav-item-disclosure nav');
  const disabled = `${showcase}.querySelector('button[aria-disabled=true]')`;
  const refresh = `${nav}.querySelector('.refresh')`;
  const projects = `${nav}.querySelector('.projects')`;
  const roadmap = `${nav}.querySelector('.roadmap')`;
  const milestones = `${nav}.querySelector('.milestones')`;
  const teams = `${nav}.querySelector('.teams')`;
  const row = `${projects}.parentElement`;
  const toggle = `${row}.querySelector('button[aria-expanded]')`;
  const rename = `${toggle}.nextElementSibling.firstElementChild`;
  const archive = `${rename}.nextElementSibling`;
  const railToggle = `${nav}.querySelector('.astryx-side-nav-collapse-button')`;
  const expanded = control => `${control}.getAttribute('aria-expanded')`;
  const group = control => `document.getElementById(${control}.getAttribute('aria-controls'))`;
  const count = selector => `${query(selector)}.textContent`;
  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const tab = () => press('Tab', 'Tab', 9);

  await waitFor(`${basic}?.querySelector('a[aria-current=page] svg') && ${projects}`);
  assert.deepEqual(await evaluate(`Array.from(${basic}.querySelectorAll('a'), a => [a.textContent, !!a.querySelector('svg'), a.getAttribute('aria-current')])`), [
    ['Inbox', true, 'page'], ['Documents', true, null],
  ]);
  assert.match(await evaluate(`${showcase}.querySelector('a[aria-current=page]').textContent`), /Inbox.*12/);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === 'Settings' && node.properties?.some(property => property.name === 'disabled' && property.value.value === true)));
  for (const name of ['Collapse Projects', 'Rename', 'Archive']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === name), name);
  }
  await evaluate(`${disabled}.focus(); ${disabled}.click()`);
  assert.ok(await evaluate(`document.activeElement === ${disabled}`));

  const activations = count('#side-nav-item-count');
  const actionCount = count('#side-nav-item-action-count');
  const disabledRefresh = `${nav}.querySelector('.disabled-refresh')`;
  await evaluate(`${disabledRefresh}.focus(); ${disabledRefresh}.click()`);
  await press(' ', 'Space', 32, ' ');
  assert.equal(await evaluate(activations), '0');
  await evaluate(`${refresh}.focus()`);
  await press(' ', 'Space', 32, ' ');
  await waitFor(`${activations} === '1'`);
  assert.ok(await evaluate(`document.activeElement === ${refresh}`));

  // Expanded rows share both edges; the text moves exactly one logical step per level.
  const geometry = () => evaluate(`(() => {
    const rows = [${row}, ${roadmap}, ${milestones}];
    const labels = [${projects}, ${roadmap}, ${milestones}].map(item => item.querySelector('.astryx-side-nav-item__label'));
    const isRtl = getComputedStyle(rows[0]).direction === 'rtl';
    const names = labels.map(label => label.getBoundingClientRect());
    const edges = rows.map(item => item.getBoundingClientRect()).map(({left, right}) => [left, right]);
    // Projects has a leading icon, so compare the primary's logical padding plus the row inset.
    const inset = item => parseFloat(getComputedStyle(item).paddingInlineStart);
    const indents = [inset(rows[0]) + inset(${projects}), inset(rows[1]), inset(rows[2])];
    const probe = document.createElement('div');
    probe.style.cssText = 'position:absolute;inline-size:var(--spacing-6);block-size:0;visibility:hidden';
    ${nav}.append(probe);
    const step = probe.getBoundingClientRect().width;
    probe.remove();
    return {edges, indents, step, nestedOffset: isRtl ? names[1].right - names[2].right : names[2].left - names[1].left};
  })()`);
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${nav}.dir = '${direction}'`);
    const {edges, indents, step, nestedOffset} = await geometry();
    assert.ok(edges[0][1] > edges[0][0]);
    assert.deepEqual(edges, [edges[0], edges[0], edges[0]], `${direction}: rows span full width`);
    assert.ok(step > 0, `${direction}: nesting token resolves to a positive length`);
    assert.equal(indents[1] - indents[0], step, `${direction}: first level uses --spacing-6`);
    assert.equal(indents[2] - indents[1], step, `${direction}: second level uses --spacing-6`);
    assert.equal(nestedOffset, step, `${direction}: label offset matches the nesting token`);
  }
  await evaluate(`${nav}.dir = 'ltr'`);

  assert.deepEqual(await evaluate(`[${refresh}, ${roadmap}, ${projects}, ${toggle}, ${rename}, ${archive}].map(el => el.dataset.size)`),
    ['sm', 'md', 'lg', 'sm', 'sm', 'lg']);
  assert.ok(await evaluate(`${toggle}.offsetHeight === ${rename}.offsetHeight && ${archive}.offsetHeight > ${toggle}.offsetHeight`));
  assert.equal(await evaluate(`${expanded(toggle)}`), 'true');
  assert.equal(await evaluate(`${expanded(projects)}`), null);
  assert.ok(await evaluate(`${row}.nextElementSibling === ${group(toggle)}`));
  await evaluate(`${projects}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${activations} === '2'`);
  assert.equal(await evaluate(expanded(toggle)), 'true');
  for (const control of [toggle, rename, archive, roadmap]) {
    await tab();
    assert.ok(await evaluate(`document.activeElement === ${control}`), control);
  }
  await press(' ', 'Space', 32, ' ');
  await waitFor(`${group(roadmap)}.hidden && ${group(roadmap)}.inert`);
  await press(' ', 'Space', 32, ' ');
  await waitFor(`!${group(roadmap)}.hidden && !${group(roadmap)}.inert`);

  await evaluate(`${rename}.click(); ${toggle}.focus()`);
  await waitFor(`${actionCount} === '1'`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${expanded(toggle)} === 'false' && ${group(toggle)}.hidden && ${group(toggle)}.inert`);
  assert.equal(await evaluate(activations), '2', 'toggle and secondary action do not activate the primary');
  assert.ok(await evaluate(`document.activeElement === ${toggle}`));
  for (const control of [rename, archive, teams]) {
    await tab();
    assert.ok(await evaluate(`document.activeElement === ${control}`), 'hidden descendants are skipped');
  }
  assert.equal(await evaluate(expanded(teams)), 'false');
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${count('#side-nav-item-requested')} === 'Some(false)'`);
  assert.ok(await evaluate(`${group(teams)}.hidden && ${expanded(teams)} === 'false'`));
  await evaluate(`${query('#apply-item-disclosure')}.click()`);
  await waitFor(`${expanded(teams)} === 'true' && !${group(teams)}.hidden`);

  await evaluate(`${railToggle}.click()`);
  await waitFor(`${nav}.hasAttribute('data-collapsed')`);
  assert.equal(await evaluate(`${nav}.querySelector('.astryx-side-nav-item__actions')`), null);
  assert.equal(await evaluate(`${refresh}.getAttribute('aria-label')`), 'Refresh');
  await evaluate(`${railToggle}.click()`);
  await waitFor(`!${nav}.hasAttribute('data-collapsed') && ${rename}`);
  assert.equal(await evaluate(expanded(toggle)), 'false');
  assert.deepEqual(exceptions, []);
  console.log('SideNavItem: named examples, keyboard disclosure, focus order, action sizing/visibility, and nested geometry');
});
