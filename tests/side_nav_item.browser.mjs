import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {checkSideNavHover} from './fixtures/side-nav-item-closure/hover-check.mjs';

await checkSideNavHover();
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8220'});
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled', {enabled:true});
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
  const isClosed = control => `${group(control)}.getAttribute('aria-hidden') === 'true' && ${group(control)}.inert && ${group(control)}.getBoundingClientRect().height === 0`;
  const isExpanded = control => `${group(control)}.getAttribute('aria-hidden') === 'false' && !${group(control)}.inert && ${group(control)}.getBoundingClientRect().height > 0`;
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
    return {edges, indents, nestedOffset: isRtl ? names[1].right - names[2].right : names[2].left - names[1].left};
  })()`);
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${nav}.dir = '${direction}'`);
    const {edges, indents, nestedOffset} = await geometry();
    assert.ok(edges[0][1] > edges[0][0]);
    assert.deepEqual(edges, [edges[0], edges[0], edges[0]], `${direction}: rows span full width`);
    assert.ok(indents[1] > indents[0]);
    assert.equal(indents[1] - indents[0], indents[2] - indents[1]);
    assert.equal(nestedOffset, indents[2] - indents[1]);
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
  await waitFor(isClosed(roadmap));
  await press(' ', 'Space', 32, ' ');
  await waitFor(isExpanded(roadmap));

  await evaluate(`${rename}.click(); ${toggle}.focus()`);
  await waitFor(`${actionCount} === '1'`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${expanded(toggle)} === 'false' && ${isClosed(toggle)}`);
  assert.equal(await evaluate(activations), '2', 'toggle and secondary action do not activate the primary');
  assert.ok(await evaluate(`document.activeElement === ${toggle}`));
  for (const control of [rename, archive, teams]) {
    await tab();
    assert.ok(await evaluate(`document.activeElement === ${control}`), 'hidden descendants are skipped');
  }
  assert.equal(await evaluate(expanded(teams)), 'false');
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${count('#side-nav-item-requested')} === 'Some(false)'`);
  assert.ok(await evaluate(`${isClosed(teams)} && ${expanded(teams)} === 'false'`));
  await evaluate(`${query('#apply-item-disclosure')}.click()`);
  await waitFor(`${expanded(teams)} === 'true' && ${isExpanded(teams)}`);

  const configured = `${nav}.querySelector('.configured')`;
  assert.ok(await evaluate(isClosed(configured)));
  await evaluate(`${configured}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${isExpanded(configured)} && ${count('#side-nav-item-configured-requested')} === 'Some(false)'`);
  assert.equal(await evaluate(`${group(configured)}.hasAttribute('hidden')`), false, 'source grid track, not unmount/display:none');
  assert.equal(await evaluate(`getComputedStyle(${group(configured)}).transitionProperty`), 'grid-template-rows, overflow');
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  assert.equal(await evaluate(`getComputedStyle(${group(configured)}).transitionDuration`), '0s, 0s');
  await send('Emulation.setEmulatedMedia', {features: []});

  await evaluate(`${railToggle}.click()`);
  await waitFor(`${nav}.hasAttribute('data-collapsed')`);
  assert.equal(await evaluate(`${nav}.querySelector('.astryx-side-nav-item__actions')`), null);
  assert.equal(await evaluate(`${refresh}.getAttribute('aria-label')`), 'Refresh');
  const panel = group(projects);
  const point = async control => evaluate(`(async () => {
    const el = ${control}; el.scrollIntoView({block:'center'});
    const surface = el.closest('[popover]') ?? el;
    await Promise.all(surface.getAnimations({subtree:true}).map(animation => animation.finished));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const r = el.getBoundingClientRect();
    const p = {x:r.x+r.width/2, y:r.y+r.height/2};
    const hit = document.elementFromPoint(p.x,p.y);
    if (!el.contains(hit)) throw new Error('Control is not hit-testable: ' + el.outerHTML);
    return p;
  })()`);
  const click = async control => {
    const p = await point(control);
    await send('Input.dispatchMouseEvent', {type:'mousePressed', button:'left', clickCount:1, ...p});
    await send('Input.dispatchMouseEvent', {type:'mouseReleased', button:'left', clickCount:1, ...p});
  };
  const hover = async control => {
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', x:0, y:0});
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...await point(control)});
  };
  await hover(projects);
  await waitFor(`${panel}.matches(':popover-open')`);
  assert.equal(await evaluate(`${panel}.dataset.clickGuardMs`), '0');
  assert.equal(await evaluate(`${panel}.getAttribute('aria-label')`), 'Projects submenu');
  assert.ok(await evaluate(`${panel}.querySelector('.roadmap') && ${panel}.contains(document.activeElement)`));
  assert.equal(await evaluate(`getComputedStyle(${panel}.querySelector('.roadmap')).paddingInlineStart`), '8px', 'flyout resets depth');
  assert.equal(await evaluate(`${panel}.querySelector('[data-rail-item]')`), null, 'flyout overrides collapsed rail context');
  await click(projects);
  await waitFor(`!${panel}.matches(':popover-open')`);
  assert.equal(await evaluate(expanded(projects)), 'false', 'fresh hover preview must dismiss rather than pin');
  await evaluate(`${projects}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${panel}.matches(':popover-open') && ${panel}.contains(document.activeElement)`);
  await press('Escape', 'Escape', 27);
  await waitFor(`!${panel}.matches(':popover-open') && document.activeElement === ${projects}`);
  await click(projects);
  await waitFor(`${panel}.matches(':popover-open')`);
  await click(`${panel}.querySelector('a')`);
  await waitFor(`!${panel}.matches(':popover-open')`);
  await click(projects);
  await waitFor(`${panel}.matches(':popover-open')`);
  await click(query('#apply-item-disclosure'));
  await waitFor(`!${panel}.matches(':popover-open')`);
  await evaluate(`globalThis.__oldSideNavTrigger = ${projects}; globalThis.__oldSideNavPanel = ${panel}`);
  await evaluate(`${railToggle}.click()`);
  await waitFor(`!${nav}.hasAttribute('data-collapsed') && ${rename}`);
  assert.equal(await evaluate(expanded(toggle)), 'false');
  const oldTrigger = await send('Runtime.evaluate', {expression:'globalThis.__oldSideNavTrigger'});
  const oldPanel = await send('Runtime.evaluate', {expression:'globalThis.__oldSideNavPanel'});
  for (const objectId of [oldTrigger.result.objectId, oldPanel.result.objectId]) {
    const {listeners} = await send('DOMDebugger.getEventListeners', {objectId});
    assert.deepEqual(listeners, [], 'unmounted flyout removes its owned listeners');
  }
  assert.deepEqual(exceptions, []);
  console.log('SideNavItem: named examples, keyboard disclosure, focus order, action sizing/visibility, and nested geometry');
});
