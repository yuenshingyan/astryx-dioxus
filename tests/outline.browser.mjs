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
  // Positive delta puts the heading just below its activation line; negative
  // delta passes it. Read live positions so this does not depend on font metrics.
  const placeAtLine = (pane, id, offset, delta) => evaluate(`(() => {
    const pane = ${pane}, heading = document.getElementById(${JSON.stringify(id)});
    const margin = parseFloat(getComputedStyle(heading).scrollMarginTop) || 0;
    pane.scrollTo({top: pane.scrollTop + heading.getBoundingClientRect().top
      - pane.getBoundingClientRect().top - pane.clientTop - ${offset} - margin - ${delta}, behavior: 'instant'});
  })()`);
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
  // This fixture deliberately supplies active_id without accepting selections.
  // Navigation must not override caller state even after the scroll settles.
  assert.equal(await evaluate(`${current(nav)}.hash`), '#outline-theming', 'a controlled caller can decline a selection');
  assert.equal(await evaluate(`${nav}.querySelectorAll('[aria-current="location"]').length`), 1);

  const density = mode => element(`#outline-examples nav[aria-label="Table of contents, ${mode} density"]`);
  const densities = `[${density('default')}, ${density('compact')}]`;
  const geometry = `${densities}.map(nav => {
    const row = nav.querySelector('[aria-current]').getBoundingClientRect();
    const indicator = nav.querySelector('.astryx-outline__indicator').getBoundingClientRect();
    return {row: row.height, height: indicator.height, delta: indicator.top - row.top};
  })`;
  const [standard, compact] = await evaluate(geometry);
  assert.ok(standard.row > compact.row && compact.row > 0);
  const [defaultRows, compactRows] = await evaluate(`${densities}.map(nav => [...nav.querySelectorAll('a')].map(link => {
    const style = getComputedStyle(link);
    return {hash: link.hash, label: link.textContent, level: link.dataset.level,
      indent: style.paddingInlineStart, end: style.paddingInlineEnd,
      font: style.fontSize, leading: style.lineHeight, weight: style.fontWeight,
      blockStart: parseFloat(style.paddingBlockStart), blockEnd: parseFloat(style.paddingBlockEnd)};
  }))`);
  assert.equal(defaultRows.length, 5);
  assert.equal(compactRows.length, 5);
  for (let index = 0; index < defaultRows.length; index++) {
    const {blockStart: defaultStart, blockEnd: defaultEnd, ...defaultContent} = defaultRows[index];
    const {blockStart: compactStart, blockEnd: compactEnd, ...compactContent} = compactRows[index];
    assert.deepEqual(compactContent, defaultContent, 'compact retains destinations, order, indentation and typography');
    assert.ok(compactStart < defaultStart && compactEnd < defaultEnd, 'compact reduces both block paddings');
    assert.ok(Math.abs((standard.row - compact.row) - (defaultStart + defaultEnd - compactStart - compactEnd)) <= 1,
      'row height reduction comes from padding, not smaller text');
  }
  for (const {row, height, delta} of [standard, compact]) {
    assert.ok(Math.abs(row - height) <= 1 && Math.abs(delta) <= 1);
  }
  await evaluate(`${densities}.forEach(nav => {
    const marker = nav.querySelector('.astryx-outline__indicator');
    marker.addEventListener('transitionrun', event => {
      if (!['top', 'inset-block-start'].includes(event.propertyName)) return;
      const animation = marker.getAnimations().find(animation => animation.transitionProperty === event.propertyName);
      if (!animation) return;
      // Seek the actual CSS transition instead of racing its short duration over CDP.
      animation.pause();
      const duration = animation.effect.getTiming().duration;
      animation.currentTime = 0;
      const start = marker.getBoundingClientRect().top;
      animation.currentTime = duration / 2;
      const middle = marker.getBoundingClientRect().top;
      animation.currentTime = duration;
      const end = marker.getBoundingClientRect().top;
      nav.dataset.markerSamples = JSON.stringify({start, middle, end, duration});
      animation.finish();
      nav.dataset.markerMoved = 'yes';
    });
  })`);
  await evaluate(`${link(density('compact'), 'density-examples')}.click()`);
  await waitFor(`${densities}.every(nav => nav.dataset.markerMoved === 'yes' && nav.querySelector('[aria-current]').hash === '#density-examples')`);
  await waitFor(`${geometry}.every(({row, height, delta}) => Math.abs(row - height) <= 1 && Math.abs(delta) <= 1)`);
  for (const sample of await evaluate(`${densities}.map(nav => JSON.parse(nav.dataset.markerSamples))`)) {
    assert.ok(sample.duration > 0, 'marker has a nonzero sliding transition');
    assert.ok(sample.start < sample.middle && sample.middle < sample.end,
      'marker geometry moves through an intermediate position, not an immediate jump');
  }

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
  const basicOuterTop = await evaluate('window.scrollY');
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${element('#spy-install')}).scrollMarginTop) > 0`));
  await placeAtLine(basicPane, 'spy-install', 0, 4);
  await pause(150);
  assert.equal(await evaluate(`${current(basicNav)}.hash`), '#spy-intro', 'heading below the zero-offset margin line is not yet current');
  await placeAtLine(basicPane, 'spy-install', 0, -4);
  await waitFor(`${current(basicNav)}.hash === '#spy-install' && ${element('#outline-basic-notification')}.textContent.includes('spy-install')`);
  await placeAtLine(basicPane, 'spy-install', 0, 4);
  await waitFor(`${current(basicNav)}.hash === '#spy-intro' && ${element('#outline-basic-notification')}.textContent.includes('spy-intro')`);
  assert.equal(await evaluate('window.scrollY'), basicOuterTop, 'auto tracking uses the nearest pane, not the viewport');
  assert.equal(await evaluate(`${current(controlled)}.hash`), '#ctrl-details');

  await motion('reduce');
  await evaluate(`${link(basicNav, 'spy-install')}.click()`);
  await waitFor(`${current(basicNav)}.hash === '#spy-install' && location.hash === '#spy-install'`);
  assert.ok(await evaluate(`Math.abs(${element('#spy-install')}.getBoundingClientRect().top - ${basicPane}.getBoundingClientRect().top - ${basicPane}.clientTop - parseFloat(getComputedStyle(${element('#spy-install')}).scrollMarginTop)) <= 1`), 'omitted offset lands at the heading scroll margin');
  assert.equal(await evaluate('window.scrollY'), basicOuterTop, 'zero-offset navigation moves only the nearest pane');
  await motion('no-preference');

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
  assert.ok(await evaluate(`!${pane}.contains(${scopedNav})`), 'explicit pane is not an ancestor of the outline');
  await placeAtLine(pane, 'outline-panel-settings', 40, 4);
  await pause(150);
  assert.equal(await evaluate(`${current(scopedNav)}.hash`), '#outline-panel-overview');
  await placeAtLine(pane, 'outline-panel-settings', 40, -4);
  await waitFor(`${current(scopedNav)}?.hash === '#outline-panel-settings'`);
  await placeAtLine(pane, 'outline-panel-settings', 40, 4);
  await waitFor(`${current(scopedNav)}?.hash === '#outline-panel-overview'`);
  await evaluate(`${pane}.scrollTo({top: 0, behavior: 'instant'})`);
  await pause(150);
  // Interrupt the real smooth scroll as soon as it starts, without racing the animation duration.
  await evaluate(`(() => {
    const pane = ${pane};
    pane.scrollTo = function (options) {
      delete this.scrollTo;
      this.dataset.firstScrollBehavior = options.behavior;
      this.dataset.requestedTop = options.top;
      Element.prototype.scrollTo.call(this, options);
      this.dispatchEvent(new WheelEvent('wheel', {deltaY: 80}));
    };
    ${link(scopedNav, 'outline-panel-reference')}.click();
  })()`);
  const interrupted = 'start outline-panel-reference; end outline-panel-reference';
  await waitFor(`${log} === '${interrupted}' && ${element('#outline-panel-reference .outline-example-arrival')}`);
  assert.equal(await evaluate(`${pane}.dataset.firstScrollBehavior`), 'smooth');
  assert.ok(await evaluate(`Math.abs(${pane}.scrollTop - Number(${pane}.dataset.requestedTop)) > 1`), 'end resolves an interrupted scroll without claiming arrival');

  await motion('reduce');
  const outerTop = await evaluate('window.scrollY');
  await evaluate(`(() => {
    const pane = ${pane}, original = pane.scrollTo;
    pane.scrollTo = function (options) {
      this.dataset.reducedBehavior = options.behavior;
      const result = original.call(this, options);
      this.dataset.reducedTop = this.scrollTop;
      this.dataset.reducedRequestedTop = options.top;
      return result;
    };
    pane.outlineRestoreScroll = () => { pane.scrollTo = original; };
    ${link(scopedNav, 'outline-panel-settings')}.focus({preventScroll: true});
  })()`);
  await press(' ', 'Space', 32, ' ');
  const resolved = `${interrupted}; start outline-panel-settings; end outline-panel-settings`;
  const settings = element('#outline-panel-settings');
  await waitFor(`${log} === '${resolved}' && ${current(scopedNav)}?.hash === '#outline-panel-settings'`);
  assert.ok(await evaluate(`Math.abs(${settings}.getBoundingClientRect().top - ${pane}.getBoundingClientRect().top - ${pane}.clientTop - 40 - parseFloat(getComputedStyle(${settings}).scrollMarginTop)) <= 1`));
  assert.equal(await evaluate('window.scrollY'), outerTop);
  assert.equal(await evaluate(`${pane}.dataset.reducedBehavior`), 'instant', 'reduced motion must request an instant jump');
  assert.ok(await evaluate(`Math.abs(Number(${pane}.dataset.reducedTop) - Number(${pane}.dataset.reducedRequestedTop)) <= 1`), 'reduced motion reaches the requested position synchronously in scrollTo');
  await evaluate(`${pane}.outlineRestoreScroll()`);
  await evaluate(`${pane}.scrollTo({top: ${pane}.scrollHeight, behavior: 'instant'})`);
  await waitFor(`${current(scopedNav)}?.hash === '#outline-panel-reference'`);
  await evaluate(`${basicPane}.scrollTo({top: 0, behavior: 'instant'})`);
  await waitFor(`${current(basicNav)}?.hash === '#spy-intro'`);
  assert.equal(await evaluate(`${current(scopedNav)}.hash`), '#outline-panel-reference', 'scrolling a different pane cannot replace the explicit panel selection');

  // Outline:18: compare every derived entry with the live article, including
  // repeated additions; matching a single selector would miss stale/duplicate rows.
  const articleRows = `${domExample}.querySelector('article')`;
  const assertArticleLinks = async expectedIds => {
    const rows = await evaluate(`(() => {
      const root = ${domExample};
      return {
        headings: [...root.querySelectorAll('article h2')].map(heading => ({id: heading.id, label: heading.textContent.trim(), level: '2'})),
        links: [...root.querySelectorAll('nav a')].map(link => ({id: decodeURIComponent(link.hash.slice(1)), label: link.textContent.trim(), level: link.dataset.level})),
      };
    })()`);
    assert.deepEqual(rows.headings.map(row => row.id), expectedIds, 'appended headings retain document order and unique IDs');
    assert.deepEqual(rows.links, rows.headings, 'every derived link matches its article heading ID, label, level and order');
    for (const id of expectedIds) {
      assert.equal(await evaluate(`document.querySelectorAll('[id="${id}"]').length`), 1, 'fragment resolves to one heading');
    }
  };
  const articleIds = ['before-you-start', 'run-the-upgrade', 'check-the-result'];
  await assertArticleLinks(articleIds);
  for (let index = 1; index <= 2; index++) {
    await evaluate(`${domExample}.querySelector('button').click()`);
    articleIds.push(`new-section-${index}`);
    await waitFor(`${domExample}.querySelectorAll('nav a').length === ${articleIds.length}`);
    await assertArticleLinks(articleIds);
  }
  const viewportBeforeArticleNavigation = await evaluate('window.scrollY');
  await evaluate(`${domExample}.querySelector('a[href="#new-section-2"]').click()`);
  await waitFor(`location.hash === '#new-section-2' && document.activeElement.id === 'new-section-2'`);
  assert.ok(await evaluate(`${articleRows}.contains(document.activeElement)`), 'new link focuses its article heading');
  assert.equal(await evaluate('window.scrollY'), viewportBeforeArticleNavigation, 'article navigation does not move the outer page');
  await pause(1250);
  assert.equal(await evaluate(log), resolved, 'interrupted and instant navigation must not end twice');

  // Simulate an external scroll implementation that never arrives or emits
  // scrollend. This deterministically exercises supersession and timeout,
  // rather than hoping two clicks beat the browser's smooth animation.
  await motion('no-preference');
  await evaluate(`${pane}.scrollTo({top: 0, behavior: 'instant'})`);
  await waitFor(`${current(scopedNav)}?.hash === '#outline-panel-overview'`);
  await evaluate(`(() => {
    const pane = ${pane}, original = pane.scrollTo;
    pane.dataset.stalledScrolls = '0';
    pane.scrollTo = function (options) {
      if (options.behavior === 'smooth') {
        this.dataset.stalledScrolls = String(Number(this.dataset.stalledScrolls) + 1);
        if (this.dataset.stalledScrolls === '1') {
          // Supersede in the same task, before a settle timeout can possibly run.
          ${link(scopedNav, 'outline-panel-settings')}.click();
        }
        return;
      }
      return original.call(this, options);
    };
    pane.outlineRestoreScroll = () => { pane.scrollTo = original; };
    ${link(scopedNav, 'outline-panel-reference')}.click();
  })()`);
  await waitFor(`${pane}.dataset.stalledScrolls === '2'`);
  const allResolved = `${resolved}; start outline-panel-reference; end outline-panel-reference; start outline-panel-settings; end outline-panel-settings`;
  await waitFor(`${log} === '${allResolved}'`);
  assert.equal(await evaluate(`${pane}.scrollTop`), 0, 'timeout resolves even when scrolling never arrives');
  assert.equal(await evaluate(`${current(scopedNav)}.hash`), '#outline-panel-overview', 'tracking resumes after unresolved arrival');
  await evaluate(`${pane}.dispatchEvent(new Event('scrollend')); ${pane}.dispatchEvent(new WheelEvent('wheel'))`);
  await pause(1300);
  assert.equal(await evaluate(log), allResolved, 'supersession, fallback, late scrollend and wheel cannot duplicate end');
  await evaluate(`${pane}.outlineRestoreScroll()`);
  assert.deepEqual(exceptions, []);
  console.log('Outline: naming, Tab/Enter/Space, density indicator, controlled and scoped tracking, navigation callbacks, and DOM headings passed');
});
