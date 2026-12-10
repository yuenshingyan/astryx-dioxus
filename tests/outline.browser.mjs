import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  const element = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const link = (nav, id) => `${nav}.querySelector('a[href="#${id}"]')`;
  const current = nav => `${nav}.querySelector('[aria-current="location"]')`;
  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const motion = value => send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value}]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await motion('no-preference');
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8224'});

  const domExample = element('#outline-dom-example');
  await waitFor(`${domExample}?.querySelector('nav a[href="#before-you-start"]')`);
  const nav = element('#outline-examples nav');
  assert.equal(await evaluate(`${current(nav)}.textContent`), 'Theming');
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${link(nav, 'outline-tokens')}).paddingInlineStart) > parseFloat(getComputedStyle(${nav}.querySelector('a')).paddingInlineStart)`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === 'Table of contents'));

  await evaluate(`${nav}.querySelector('a').focus({preventScroll: true})`);
  for (const id of ['outline-installation', 'outline-theming', 'outline-tokens', 'outline-accessibility']) {
    await press('Tab', 'Tab', 9);
    assert.equal(await evaluate('document.activeElement.hash'), `#${id}`);
  }
  await press('Tab', 'Tab', 9);
  assert.ok(await evaluate(`!${nav}.contains(document.activeElement)`));
  await evaluate(`${link(nav, 'outline-tokens')}.focus({preventScroll: true})`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`location.hash === '#outline-tokens' && document.activeElement?.id === 'outline-tokens'`);
  await pause(1250);

  const density = mode => element(`#outline-examples nav[aria-label="Table of contents, ${mode} density"]`);
  const densities = `[${density('default')}, ${density('compact')}]`;
  const geometry = `${densities}.map(nav => {
    const row = nav.querySelector('[aria-current]').getBoundingClientRect();
    const indicator = nav.querySelector('.astryx-outline__indicator').getBoundingClientRect();
    return {row: row.height, height: indicator.height, delta: indicator.top - row.top};
  })`;
  const [standard, compact] = await evaluate(geometry);
  assert.ok(standard.row > compact.row && compact.row > 0);
  for (const {row, height, delta} of [standard, compact]) {
    assert.ok(Math.abs(row - height) <= 1 && Math.abs(delta) <= 1);
  }
  await evaluate(`${densities}.forEach(nav => {
    const marker = nav.querySelector('.astryx-outline__indicator');
    marker.addEventListener('transitionrun', () => { nav.dataset.markerMoved = 'yes'; }, {once: true});
  })`);
  await evaluate(`${link(density('compact'), 'density-examples')}.click()`);
  await waitFor(`${densities}.every(nav => nav.dataset.markerMoved === 'yes' && nav.querySelector('[aria-current]').hash === '#density-examples')`);
  await waitFor(`${geometry}.every(({row, height, delta}) => Math.abs(row - height) <= 1 && Math.abs(delta) <= 1)`);

  const controlled = element('#outline-controlled-example nav');
  const controlledStatus = element('#outline-controlled-example');
  await evaluate(`${link(controlled, 'ctrl-results')}.focus({preventScroll: true})`);
  const pageTop = await evaluate('window.scrollY');
  // Observe every scrolling API used by managed or native-style navigation.
  await evaluate(`(() => {
    window.outlineScrollCalls = [];
    window.outlineScrollRestores = [];
    for (const [owner, names] of [[window, ['scrollTo', 'scrollBy']], [Element.prototype, ['scrollTo', 'scrollBy', 'scrollIntoView']]]) {
      for (const name of names) {
        const original = owner[name];
        owner[name] = function (...args) {
          window.outlineScrollCalls.push(name);
          return original.apply(this, args);
        };
        window.outlineScrollRestores.push(() => { owner[name] = original; });
      }
    }
  })()`);
  await press(' ', 'Space', 32, ' ');
  await waitFor(`location.hash === '#ctrl-results' && document.activeElement.id === 'ctrl-results' && ${controlledStatus}.textContent.includes('Active section: Results')`);
  assert.equal(await evaluate('window.scrollY'), pageTop);
  assert.equal(await evaluate(`${current(controlled)}.hash`), '#ctrl-results');
  assert.deepEqual(await evaluate('window.outlineScrollCalls'), [], 'has_scroll_on_click=false must not request scrolling');
  await evaluate('window.outlineScrollRestores.forEach(restore => restore())');
  // The controlled headings are in the viewport, not the basic example's pane.
  // Move that actual scroll root and fire resize: neither may replace active_id.
  await evaluate(`window.scrollTo({top: 0, behavior: 'instant'}); window.dispatchEvent(new Event('resize'))`);
  await pause(150);
  assert.equal(await evaluate(`${current(controlled)}.hash`), '#ctrl-results', 'controlled active_id disables viewport spy');
  assert.ok(await evaluate(`${controlledStatus}.textContent.includes('Active section: Results')`));
  await evaluate(`${controlledStatus}.querySelector('button').click()`);
  await waitFor(`${current(controlled)}.hash === '#ctrl-details' && ${controlledStatus}.textContent.includes('Active section: Details')`);

  const basicPane = element('#outline-basic-pane');
  const basicNav = `${basicPane}.querySelector('nav')`;
  assert.equal(await evaluate(`${current(basicNav)}.hash`), '#spy-intro');
  await evaluate(`(() => {
    const pane = ${basicPane};
    const heading = ${element('#spy-install')};
    pane.scrollTop += heading.getBoundingClientRect().top - pane.getBoundingClientRect().top;
  })()`);
  await waitFor(`${current(basicNav)}.hash === '#spy-install' && ${element('#outline-basic-notification')}.textContent.includes('spy-install')`);
  assert.equal(await evaluate(`${current(controlled)}.hash`), '#ctrl-details');

  // An uncontrolled link selection must report through the same public callback
  // as a spy change. Do not interrupt this default smooth navigation.
  await evaluate(`(() => {
    const pane = ${basicPane};
    const original = pane.scrollTo;
    pane.scrollTo = function (options) {
      pane.dataset.selectionBehavior = options.behavior;
      return original.call(this, options);
    };
    pane.outlineRestoreScroll = () => { pane.scrollTo = original; };
    ${link(basicNav, 'spy-reference')}.click();
  })()`);
  await waitFor(`location.hash === '#spy-reference' && ${current(basicNav)}.hash === '#spy-reference' && ${element('#outline-basic-notification')}.textContent.includes('spy-reference')`);
  assert.equal(await evaluate(`${basicPane}.dataset.selectionBehavior`), 'smooth', 'scroll-on-click defaults to smooth');
  assert.ok(await evaluate(`${basicPane}.scrollTop > 0`));
  await evaluate(`${basicPane}.outlineRestoreScroll()`);

  const scoped = element('#outline-scoped-example');
  const pane = element('#outline-scoped-pane');
  const scopedNav = `${scoped}.querySelector('nav')`;
  const log = `${scoped}.dataset.navigationLog`;
  // Interrupt the real smooth scroll as soon as it starts, without racing the animation duration.
  await evaluate(`(() => {
    const pane = ${pane};
    pane.scrollTo = function (options) {
      delete this.scrollTo;
      this.dataset.firstScrollBehavior = options.behavior;
      Element.prototype.scrollTo.call(this, options);
      this.dispatchEvent(new WheelEvent('wheel', {deltaY: 80}));
    };
    ${link(scopedNav, 'outline-panel-reference')}.click();
  })()`);
  const interrupted = 'start outline-panel-reference; end outline-panel-reference';
  await waitFor(`${log} === '${interrupted}' && ${element('#outline-panel-reference .outline-example-arrival')}`);
  assert.equal(await evaluate(`${pane}.dataset.firstScrollBehavior`), 'smooth');

  await motion('reduce');
  const outerTop = await evaluate('window.scrollY');
  await evaluate(`${link(scopedNav, 'outline-panel-settings')}.click()`);
  const resolved = `${interrupted}; start outline-panel-settings; end outline-panel-settings`;
  const settings = element('#outline-panel-settings');
  await waitFor(`${log} === '${resolved}' && ${current(scopedNav)}?.hash === '#outline-panel-settings'`);
  assert.ok(await evaluate(`Math.abs(${settings}.getBoundingClientRect().top - ${pane}.getBoundingClientRect().top - ${pane}.clientTop - 40 - parseFloat(getComputedStyle(${settings}).scrollMarginTop)) <= 1`));
  assert.equal(await evaluate('window.scrollY'), outerTop);
  await evaluate(`${pane}.scrollTo({top: ${pane}.scrollHeight, behavior: 'instant'})`);
  await waitFor(`${current(scopedNav)}?.hash === '#outline-panel-reference'`);

  await evaluate(`${domExample}.querySelector('button').click()`);
  await waitFor(`${domExample}.querySelector('a[href="#new-section-1"]') && ${element('#new-section-1')}`);
  await evaluate(`${domExample}.querySelector('a[href="#new-section-1"]').click()`);
  await waitFor(`location.hash === '#new-section-1' && document.activeElement.id === 'new-section-1'`);
  await pause(1250);
  assert.equal(await evaluate(log), resolved, 'interrupted and instant navigation must not end twice');
  assert.deepEqual(exceptions, []);
  console.log('Outline: naming, Tab/Enter/Space, density indicator, controlled and scoped tracking, navigation callbacks, and DOM headings passed');
});
