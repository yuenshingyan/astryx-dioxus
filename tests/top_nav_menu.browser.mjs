import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {withTarget} from './card_metrics.mjs';

const url=process.env.SHOWCASE_URL;
assert.ok(url,'SHOWCASE_URL is required for the compiled TopNavMenu examples.');
export async function checkTopNavMenu({browser, send, evaluate, pause, waitFor, exceptions}) {
  console.log(`TopNavMenu engine: ${browser.Browser}`);
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled', {enabled:true});
  await send('Page.navigate', {url});
  const trigger = "document.querySelector('#top-nav-menu-examples button[aria-haspopup=menu]')";
  const controlledPanel = button => `document.getElementById(${button}.getAttribute('aria-controls'))`;
  const menuOpen = menu => `${menu}.matches(':popover-open')`;
  const rows = menu => `${menu}.querySelectorAll('[role=menuitem]')`;
  const panel = controlledPanel(trigger);
  const item = index => `${rows(panel)}[${index}]`;
  const point = expression => evaluate(`(() => {
    const r = ${expression}.getBoundingClientRect();
    return {x:r.x + r.width / 2, y:r.y + r.height / 2};
  })()`);
  const move = position => send('Input.dispatchMouseEvent', {type:'mouseMoved', ...position});
  const pick = async (expression, pointerType) => {
    const position = await point(expression);
    if (pointerType === 'touch') {
      await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[position]});
      await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
      return;
    }
    const params = {...position, pointerType, button:'left', clickCount:1};
    await send('Input.dispatchMouseEvent', {type:'mousePressed', buttons:1, ...params});
    await send('Input.dispatchMouseEvent', {type:'mouseReleased', buttons:0, ...params});
  };
  const assertRichRows = async (menu, expected) => {
    const actual = await evaluate(`[...${rows(menu)}].map(row => ({
      title: row.querySelector('.astryx-nav-heading-menu-item__label').textContent,
      description: row.querySelector('.astryx-nav-heading-menu-item__description').textContent,
      icon: !!row.querySelector('svg[aria-hidden=true]'),
      href: row.getAttribute('href'),
    }))`);
    assert.deepEqual(actual, expected.map(([title, description, href]) => ({title, description, href, icon:true})));
  };
  const press = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code:key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code:key, windowsVirtualKeyCode});
  };
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${panel}.matches(':popover-open') && document.activeElement === ${item(0)}`);
  await assertRichRows(panel, [
    ['Analytics', 'View traffic and engagement metrics', '#tools-analytics'],
    ['Team Members', 'Manage your team and permissions', '#tools-team'],
    ['Settings', 'Configure your workspace', '#tools-settings'],
  ]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'Tools'));
  await press('ArrowDown', 40);
  await waitFor(`document.activeElement === ${item(1)}`);
  await press('Escape', 27);
  const closed = `!${panel}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'false'`;
  await waitFor(`${closed} && document.activeElement === ${trigger}`);
  await press('Enter', 13, '\r');
  await waitFor(`document.activeElement === ${item(0)}`);
  await press('Enter', 13, '\r');
  await waitFor(`${closed} && document.activeElement === ${trigger} && location.hash === '#tools-analytics'`);

  const basic = "document.querySelector('#top-nav-menu-basic button[aria-haspopup=menu]')";
  const basicPanel = controlledPanel(basic);
  assert.equal(await evaluate("document.querySelector('#top-nav-menu-basic h3').textContent"), 'TopNavMenu — Basic');
  await evaluate(`${basic}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${menuOpen(basicPanel)} && document.activeElement === ${rows(basicPanel)}[0]`);
  await assertRichRows(basicPanel, [
    ['Analytics', 'View traffic and engagement metrics', '#tools-basic-analytics'],
    ['Settings', 'Configure your workspace', '#tools-basic-settings'],
  ]);
  await press('ArrowDown', 40);
  await press('Enter', 13, '\r');
  await waitFor(`!${menuOpen(basicPanel)} && location.hash === '#tools-basic-settings'`);

  const actions = "document.querySelector('#top-nav-menu-actions button[aria-haspopup=menu]')";
  const actionsPanel = controlledPanel(actions);
  const action = index => `${rows(actionsPanel)}[${index}]`;
  const actionsOpen = menuOpen(actionsPanel);
  const refreshCount = "document.querySelector('#top-nav-menu-refreshes').textContent";
  const focusReturned = `!${actionsOpen} && document.activeElement === ${actions}`;
  const openActions = async () => {
    await evaluate(`${actions}.focus()`);
    await press('Enter', 13, '\r');
    await waitFor(`${actionsOpen} && document.activeElement === ${action(0)}`);
  };
  await evaluate(`${actions}.scrollIntoView({block:'center'})`);
  await move({x:0,y:0});
  // Measure in-page event times so polling and CDP transport latency do not count toward the delays.
  await evaluate(`(() => {
    const timings = window.topNavMenuTimings = {};
    const popup = ${actionsPanel};
    ${actions}.addEventListener('pointerenter', () => { timings.enter = performance.now(); }, {once:true});
    popup.addEventListener('pointerleave', () => { timings.leave = performance.now(); }, {once:true});
    popup.addEventListener('beforetoggle', event => { timings[event.newState] = performance.now(); });
  })()`);
  await move(await point(actions));
  await waitFor(actionsOpen);
  await move(await point(action(0)));
  await pause(250);
  assert.equal(await evaluate(actionsOpen), true, 'moving into the panel cancels hover dismissal');
  await move({x:0,y:0});
  await waitFor(`!${actionsOpen}`);
  const {enter, open, leave, closed: hide} = await evaluate('window.topNavMenuTimings');
  assert.ok(open - enter >= 149, `opened after ${open - enter} ms`);
  assert.ok(hide - leave >= 199, `closed after ${hide - leave} ms`);

  await openActions();
  assert.equal(await evaluate(`${action(0)}.textContent.trim()`), 'Refresh status');
  assert.equal(await evaluate(`${action(2)}.textContent.trim()`), 'Unavailable destination');
  assert.equal(await evaluate(`${action(2)}.getAttribute('href')`), null);
  assert.equal(await evaluate(`${action(2)}.getAttribute('aria-disabled')`), 'true');
  await pick(action(2), 'mouse');
  assert.equal(await evaluate('location.hash'), '#tools-basic-settings');

  await pick(action(0), 'mouse');
  await waitFor(`${refreshCount} === 'Refreshes: 1'`);
  assert.equal(await evaluate(actionsOpen), true, 'mouse selection leaves the menu open');
  // A keyboard pick on that same row must not inherit the previous mouse modality.
  await evaluate(`${action(0)}.focus(); ${action(0)}.addEventListener('click', event => event.preventDefault(), {once:true})`);
  await press('Enter', 13, '\r');
  await waitFor(`${focusReturned} && ${refreshCount} === 'Refreshes: 2'`);

  for (const [pointerType, count] of [['touch', 3], ['pen', 4]]) {
    await openActions();
    await pick(action(0), pointerType);
    await waitFor(`${focusReturned} && ${refreshCount} === 'Refreshes: ${count}'`);
  }

  await openActions();
  await press('ArrowDown', 40);
  await press('Enter', 13, '\r');
  await waitFor(`${actionsOpen} && document.activeElement === ${action(1)} && ${action(1)}.textContent.includes('Connected (check 1)')`);
  await pick(action(1), 'touch');
  await waitFor(`${actionsOpen} && ${action(1)}.textContent.includes('Connected (check 2)')`);
  assert.deepEqual(exceptions, []);

  await press('Escape', 27);
  await waitFor(`!${actionsOpen}`);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`document.activeElement === ${item(0)}`);
  await press('Tab', 9);
  await waitFor(`${closed} && document.activeElement.id === 'tools-search'`);
  assert.deepEqual(exceptions, []);
  console.log('TopNavMenu: named examples, rich rows, hover timing, destinations, modality-specific picks and native Tab exit passed');
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await withTarget(checkTopNavMenu);
