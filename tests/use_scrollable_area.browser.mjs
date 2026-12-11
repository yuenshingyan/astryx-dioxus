import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = (await Promise.all([
  'scroll_owner_registry.js', 'scroll_keyboard_delegation.js', 'use_scrollable_area.js',
].map(file => readFile(new URL(`../src/hooks/${file}`, import.meta.url), 'utf8')))).join('\n');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  const press = async (key, code, modifiers = 0) => {
    const event = {key, code: key, windowsVirtualKeyCode: code, modifiers};
    await send('Input.dispatchKeyEvent', {type: 'rawKeyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const tab = () => press('Tab', 9);
  const reverse = () => press('Tab', 9, 8);
  const focused = () => evaluate('document.activeElement.id');

  await evaluate(`(() => {
    document.body.innerHTML = \`
      <style>
        .viewport { width: 160px; height: 100px }
        #keyboard:focus-visible { outline: 3px solid currentColor }
        .filler { height: 260px }
        #geometry.blocked { overflow-x: hidden !important }
      </style>
      <button id="before">Before</button>
      <section id="keyboard" class="viewport" role="group" aria-label="Activity history" data-astryx-scroll-viewport="keyboard">
        <div id="content" data-scroll-content="keyboard"><a id="first" href="#after">First report</a><div class="filler"></div></div>
      </section>
      <button id="after">After</button>
      <section id="geometry" class="viewport" data-astryx-scroll-viewport="geometry" tabindex="-1"
        style="overflow:hidden !important; overflow-inline:hidden; overflow-block:scroll; overscroll-behavior:none; --value:'a;b'">
        <div id="size" data-scroll-content="geometry" style="width: 100px; height: 101px"></div>
      </section>
      <button id="content-before">Before content-owned area</button>
      <section id="content-owned" class="viewport" role="group" aria-label="Document log"
        tabindex="-1" data-astryx-scroll-viewport="content-owned">
        <div data-scroll-content="content-owned"><a id="content-entry" href="#after">Latest document</a><div class="filler"></div></div>
      </section>
      <button id="content-after">After content-owned area</button>
      <section id="missing" class="viewport" data-astryx-scroll-viewport="missing"><div class="filler"></div></section>\`;
    const run = new (Object.getPrototypeOf(async function() {}).constructor)('dioxus', ${JSON.stringify(source)});
    window.reports = {};
    window.owners = globalThis[Symbol.for('astryx.scroll-owners.v1')] ??= new WeakMap();
    window.start = (id, config, named) => {
      const node = document.getElementById(id);
      reports[id] = [];
      const messages = [[id, config, true]];
      let receiver;
      const completion = run({
        recv: async () => messages.length ? messages.shift() : new Promise(resolve => { receiver = resolve; }),
        send: report => {
          reports[id].push(report);
          const [axes, keepsFocus] = report;
          // Represent the Dioxus render of the bridge's report for this isolated DOM fixture.
          if (named) {
            if (axes.some(([scrollable]) => scrollable)) node.tabIndex = 0;
            else if (keepsFocus) node.tabIndex = -1;
            else node.removeAttribute('tabindex');
          }
        },
      });
      return {completion, send(next) {
        if (receiver) {
          const resolve = receiver;
          receiver = undefined;
          resolve(next);
        } else messages.push(next);
      }};
    };
    window.keyboard = document.getElementById('keyboard');
    window.geom = document.getElementById('geometry');
    window.keyController = start('keyboard', [['block', false, false], null, 'contentOrViewport'], true);
    window.geomController = start('geometry', [['block', false, true], null, 'content'], false);
    window.contentController = start('content-owned', [['block', false, false], null, 'content'], false);
    window.missingController = start('missing', [['block', false, false], null, 'viewport'], true);
  })()`);

  await waitFor(`keyboard.tabIndex === 0 && reports.geometry.length && reports.missing.length`);
  assert.equal(await evaluate(`owners.has(document.getElementById('missing'))`), false);
  assert.deepEqual(await evaluate(`(() => {
    const style = getComputedStyle(keyboard);
    return [style.overscrollBehaviorX, style.overscrollBehaviorY];
  })()`), ['auto', 'auto'], 'allow leaves effective scrolling uncontained');
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'first', 'forward Tab delegates to the first native link');
  await press('ArrowDown', 40);
  await waitFor('keyboard.scrollTop > 0');
  await reverse();
  assert.equal(await focused(), 'before', 'reverse Tab from the delegated child skips the viewport');
  assert.equal(await evaluate(`keyboard.getAttribute('tabindex')`), '0');

  await evaluate('keyboard.focus(); keyboard.scrollTop = 0');
  assert.equal(await focused(), 'keyboard', 'programmatic focus does not delegate');
  await evaluate(`document.getElementById('before').focus()`);
  const point = await evaluate(`(() => {
    const rect = keyboard.getBoundingClientRect();
    return {x: rect.left + 130, y: rect.top + 50};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  assert.equal(await focused(), 'keyboard', 'pointer focus does not delegate');

  const setFirst = html => evaluate(`document.getElementById('content').innerHTML = ${JSON.stringify(html + '<div class="filler"></div>')};
    document.getElementById('before').focus(); keyboard.scrollTop = 0`);
  for (const markup of [
    '<input aria-label="Filter"><a href="#after">Report</a>',
    '<textarea aria-label="Notes"></textarea><button>Later action</button>',
    '<select aria-label="Sort"><option>Date</option></select><button>Later action</button>',
    '<button aria-haspopup="menu">Menu</button><a href="#after">Later link</a>',
    '<button role="tab">Composite tab</button><a href="#after">Later link</a>',
    '<div contenteditable="true"><button>Editable action</button></div>',
    '<div role="listbox" aria-activedescendant="option"><button id="option">Option</button></div>',
    '<div role="toolbar"><button>Action</button></div>',
    '<div style="height:30px;overflow:auto" tabindex="-1"><button>Nested</button><div class="filler"></div></div>',
  ]) {
    await setFirst(markup);
    await tab();
    assert.equal(await focused(), 'keyboard', `keep the viewport stop for ${markup}`);
    assert.equal(await evaluate('getComputedStyle(keyboard).outlineWidth'), '3px');
  }
  await setFirst('<div id="nested" data-astryx-scroll-viewport="nested"><div data-scroll-content="nested"><button>Nested owner</button></div></div>');
  await evaluate(`window.nestedController = start('nested', [['block', false, false], null, 'content'], false)`);
  await waitFor(`owners.has(document.getElementById('nested'))`);
  await evaluate(`document.getElementById('nested').removeAttribute('data-astryx-scroll-viewport')`);
  await tab();
  assert.equal(await focused(), 'keyboard', 'a registered nested owner retains the outer stop even while fitting');
  await evaluate(`nestedController.send(false); nestedController.completion`);
  await setFirst('<button hidden>Hidden</button><button id="action">Action</button><a id="later" href="#after">Later</a>');
  await tab();
  assert.equal(await focused(), 'action', 'eligibility is resolved from current content on the next entry');
  await tab();
  assert.equal(await focused(), 'later');
  await reverse();
  assert.equal(await focused(), 'action');
  await reverse();
  assert.equal(await focused(), 'before', 'reverse skips viewport even after visiting later descendants');
  await tab();
  assert.equal(await focused(), 'action');
  await evaluate(`document.getElementById('action').setAttribute('aria-haspopup', 'menu');
    new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert.equal(await focused(), 'action', 'eligibility changes do not move existing focus');
  assert.equal(await evaluate('keyboard.tabIndex'), 0, 'automatic viewport remains a stop, not continuously reclassified');
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'keyboard', 'same first action is rechecked and rejected on the next entry');
  await evaluate(`document.getElementById('action').removeAttribute('aria-haspopup');
    new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert.equal(await focused(), 'keyboard', 'becoming eligible does not eagerly delegate focus');
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'action', 'becoming eligible delegates only on fresh entry');
  await press('PageDown', 34);
  await waitFor('keyboard.scrollTop > 0');
  await press('End', 35);
  await waitFor('keyboard.scrollTop >= keyboard.scrollHeight - keyboard.clientHeight - 1');
  await press('PageUp', 33);
  await waitFor('keyboard.scrollTop < keyboard.scrollHeight - keyboard.clientHeight - 1');
  await press('Home', 36);
  await waitFor('keyboard.scrollTop <= 1');
  assert.equal(await focused(), 'action', 'native button keeps focus while scroll keys reach both edges');

  // Fixed ownership never delegates, even with a safe first action.
  await evaluate(`keyController.send([['block', false, false], null, 'viewport']);
    new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'keyboard', 'fixed viewport owns forward keyboard entry');
  assert.deepEqual(await evaluate(`[
    keyboard.getAttribute('role'), keyboard.getAttribute('aria-label'),
    keyboard.matches(':focus-visible'), getComputedStyle(keyboard).outlineWidth,
    getComputedStyle(keyboard).outlineStyle,
  ]`), ['group', 'Activity history', true, '3px', 'solid'], 'named viewport retains caller focus-visible indicator');

  // Compare all four exterior outline strips, not the scrollport interior:
  // native overlay scrollbar fade is unrelated to the caller's focus paint.
  // Keep an exact same-node reference and a no-outline negative control; this
  // is not upstream component visual parity (the hook owns no paint).
  await waitFor('keyboard.scrollTop === 0');
  const focusClips = await evaluate(`(() => {
    const {x, y, width, height} = keyboard.getBoundingClientRect();
    return [
      {x: x - 4, y: y - 4, width: width + 8, height: 4, scale: 1},
      {x: x - 4, y: y + height, width: width + 8, height: 4, scale: 1},
      {x: x - 4, y, width: 4, height, scale: 1},
      {x: x + width, y, width: 4, height, scale: 1},
    ];
  })()`);
  const captureFocus = async () => {
    const strips = [];
    for (const clip of focusClips) {
      strips.push((await send('Page.captureScreenshot', {
        format: 'png', clip, captureBeyondViewport: true,
      })).data);
    }
    return strips;
  };
  const focusedPaint = await captureFocus();
  await evaluate(`keyboard.style.outline = 'none'`);
  const noIndicatorPaint = await captureFocus();
  await evaluate(`keyboard.style.outline = '3px solid currentColor'`);
  const referencePaint = await captureFocus();
  assert.deepEqual(focusedPaint, referencePaint, 'all four focus-visible outline rasters match explicit 3px solid currentColor reference');
  for (let edge = 0; edge < focusedPaint.length; edge++) {
    assert.notEqual(focusedPaint[edge], noIndicatorPaint[edge], `removing outline changes edge ${edge} pixels (negative control)`);
  }
  await evaluate(`keyboard.style.removeProperty('outline')`);

  // Content ownership is an integration promise: the hook supplies neither a
  // viewport stop nor scrolling handlers. This ordinary link supplies the path.
  await waitFor(`owners.get(document.getElementById('content-owned'))?.block.isScrollable`);
  await evaluate(`document.getElementById('content-before').focus()`);
  await tab();
  assert.equal(await focused(), 'content-entry', 'content integration enters via its native link');
  assert.deepEqual(await evaluate(`(() => {
    const node = document.getElementById('content-owned');
    return [node.getAttribute('tabindex'), node.getAttribute('role'), node.getAttribute('aria-label')];
  })()`), ['-1', 'group', 'Document log'], 'content owner leaves caller semantics and tabindex untouched');
  await press('End', 35);
  await waitFor(`owners.get(document.getElementById('content-owned')).block.atEnd`);
  await press('Home', 36);
  await waitFor(`owners.get(document.getElementById('content-owned')).block.atStart`);
  assert.equal(await focused(), 'content-entry', 'caller link reaches full native scroll range without focus transfer');
  await tab();
  assert.equal(await focused(), 'content-after');

  await evaluate(`keyboard.focus(); document.getElementById('content').innerHTML = 'Fitting'`);
  await waitFor(`getComputedStyle(keyboard).overflow === 'clip' && keyboard.getAttribute('tabindex') === '-1'`);
  assert.equal(await focused(), 'keyboard', 'fitting retains current focus without a Tab stop');
  await tab();
  assert.equal(await focused(), 'after');
  await waitFor(`!keyboard.hasAttribute('tabindex')`);
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'after', 'fitting fixed viewport is absent from sequential tab order');
  await evaluate(`document.getElementById('content').innerHTML = '<div class="filler"></div>'`);
  await waitFor('keyboard.tabIndex === 0');
  await evaluate(`document.getElementById('before').focus()`);
  await tab();
  assert.equal(await focused(), 'keyboard', 'fixed viewport rejoins tab order when effective range returns');

  const css = () => evaluate(`(() => {
    const style = getComputedStyle(geom);
    return [style.overflowX, style.overflowY, style.overscrollBehaviorX, style.overscrollBehaviorY];
  })()`);
  assert.deepEqual(await css(), ['clip', 'clip', 'auto', 'auto'], '1px is fitting');
  assert.deepEqual(await evaluate(`[
    geom.style.getPropertyValue('overflow-inline'), geom.style.getPropertyValue('overflow-block'),
    geom.style.getPropertyPriority('overflow'), geom.style.getPropertyValue('--value').trim(), geom.tabIndex,
  ]`), ['', '', '', "'a;b'", -1], 'inline conflicts are stripped without losing unrelated CSS or content-owned tabindex');
  await evaluate(`document.getElementById('size').style.height = '102px'`);
  await waitFor(`owners.get(geom).block.isScrollable`);
  assert.deepEqual(await css(), ['hidden', 'auto', 'auto', 'contain'], '2px scrolls');
  await evaluate(`geom.style.height = '102px'`);
  await waitFor(`!owners.get(geom).block.isScrollable && getComputedStyle(geom).overflow === 'clip'`);
  await evaluate(`geom.style.height = '100px'; document.getElementById('size').style.height = '60px';
    geomController.send([['block', true, false], null, 'content'])`);
  await waitFor(`!owners.get(geom).block.isScrollable && getComputedStyle(geom).overflowY === 'auto'`);
  assert.deepEqual(await css(), ['hidden', 'auto', 'auto', 'auto'], 'always keeps the fitting boundary');

  await evaluate(`geom.dir = 'rtl'; document.getElementById('size').style.width = '270px';
    geomController.send([['inline', false, true], null, 'content'])`);
  await waitFor(`owners.get(geom).inline.isScrollable && geom.scrollWidth - geom.clientWidth > 80`);
  assert.deepEqual(await css(), ['auto', 'hidden', 'contain', 'auto']);
  assert.deepEqual(await evaluate('owners.get(geom).inline'), {isScrollable: true, atStart: true, atEnd: false});
  await evaluate('geom.scrollLeft = -50');
  await waitFor('!owners.get(geom).inline.atStart && !owners.get(geom).inline.atEnd');
  const count = await evaluate('reports.geometry.length');
  await evaluate(`geom.scrollLeft = -60; new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert.equal(await evaluate('reports.geometry.length'), count, 'moving within the same edges does not publish again');
  await evaluate('geom.scrollLeft = -10000');
  await waitFor('owners.get(geom).inline.atEnd');
  await evaluate(`geom.classList.add('blocked')`);
  await waitFor('geom.scrollWidth > geom.clientWidth + 1 && !owners.get(geom).inline.isScrollable');
  assert.deepEqual(await evaluate('owners.get(geom)'), {
    inline: {isScrollable: false, atStart: true, atEnd: true},
    block: {isScrollable: false, atStart: true, atEnd: true},
  }, 'hidden computed overflow and unrequested axes are inactive at both edges');
  await evaluate(`geom.classList.remove('blocked'); geom.style.writingMode = 'vertical-rl'; geom.dir = 'ltr';
    document.getElementById('size').style.height = '240px';
    geomController.send([['both', false, true], null, 'content'])`);
  await waitFor('owners.get(geom).inline.isScrollable && owners.get(geom).block.isScrollable');
  await evaluate('geom.scrollTo(-10000, 10000)');
  await waitFor('owners.get(geom).inline.atEnd && owners.get(geom).block.atEnd');

  // Closure :01/:03/:04: compare complete logical state, not just scrollability,
  // across every requested axis and horizontal/vertical/sideways direction mapping.
  const inactive = {isScrollable: false, atStart: true, atEnd: true};
  for (const mode of ['horizontal-tb', 'vertical-rl', 'vertical-lr', 'sideways-rl', 'sideways-lr']) {
    assert.equal(await evaluate(`CSS.supports('writing-mode', ${JSON.stringify(mode)})`), true);
    for (const direction of ['ltr', 'rtl']) {
      for (const axis of ['inline', 'block', 'both']) {
        const context = `${mode}/${direction}/${axis}`;
        const vertical = mode !== 'horizontal-tb';
        const inlinePhysical = vertical ? 'y' : 'x';
        const blockPhysical = vertical ? 'x' : 'y';
        const inlineSign = (mode === 'sideways-lr' ? direction !== 'rtl' : direction === 'rtl') ? -1 : 1;
        const blockSign = mode.endsWith('-rl') ? -1 : 1;
        const expected = (atStart, atEnd) => ({
          inline: axis === 'block' ? inactive : {isScrollable: true, atStart, atEnd},
          block: axis === 'inline' ? inactive : {isScrollable: true, atStart, atEnd},
        });
        await evaluate(`geom.style.writingMode = ${JSON.stringify(mode)};
          geom.dir = ${JSON.stringify(direction)};
          geomController.send([[${JSON.stringify(axis)}, false, true], null, 'content']);
          new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
        const move = async (position, atStart, atEnd) => {
          await evaluate(`(() => {
            const offsets = {x: 0, y: 0};
            const ranges = {x: geom.scrollWidth - geom.clientWidth, y: geom.scrollHeight - geom.clientHeight};
            offsets[${JSON.stringify(inlinePhysical)}] = ${inlineSign} * (${position});
            offsets[${JSON.stringify(blockPhysical)}] = ${blockSign} * (${position.replaceAll('inlineRange', 'blockRange')});
            geom.scrollTo(offsets.x, offsets.y);
          })()`.replaceAll('inlineRange', `ranges.${inlinePhysical}`).replaceAll('blockRange', `ranges.${blockPhysical}`));
          const state = expected(atStart, atEnd);
          await waitFor(`JSON.stringify(owners.get(geom)) === ${JSON.stringify(JSON.stringify(state))}`);
          assert.deepEqual(await evaluate('owners.get(geom)'), state, `${context} at ${position}`);
        };
        await move('0', true, false);
        await move('1', true, false);
        await move('2', false, false);
        await move('inlineRange - 2', false, false);
        await move('inlineRange - 1', false, true);
        await move('inlineRange', false, true);
        const chaining = {x: 'auto', y: 'auto'};
        if (axis !== 'block') chaining[inlinePhysical] = 'contain';
        if (axis !== 'inline') chaining[blockPhysical] = 'contain';
        assert.deepEqual((await css()).slice(2), [chaining.x, chaining.y], `${context} effective-axis containment`);
      }
    }
  }

  // CSSOM rule changes produce no observed attribute/child-list mutation and no
  // window resize: each box must independently invalidate through ResizeObserver.
  await evaluate(`(() => {
    geom.style.writingMode = 'horizontal-tb'; geom.dir = 'ltr';
    geom.scrollTo(0, 0);
    const style = document.createElement('style');
    document.head.append(style);
    window.boxRules = style.sheet;
    boxRules.insertRule('#geometry { width:160px !important; height:100px !important }', 0);
    boxRules.insertRule('#size { width:80px !important; height:60px !important }', 1);
    geomController.send([['block', false, true], null, 'content']);
  })()`);
  await waitFor(`getComputedStyle(geom).overflow === 'clip' && !owners.get(geom).block.isScrollable`);
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  await evaluate(`boxRules.insertRule('#size { height:240px !important }', boxRules.cssRules.length)`);
  await waitFor(`owners.get(geom).block.isScrollable && getComputedStyle(geom).overflowY === 'auto'`);
  assert.deepEqual(await css(), ['hidden', 'auto', 'auto', 'contain'], 'content-only CSSOM resize activates overflow and chaining');
  assert.deepEqual(await evaluate('owners.get(geom).block'), {isScrollable: true, atStart: true, atEnd: false});
  await evaluate(`boxRules.insertRule('#geometry { height:260px !important }', boxRules.cssRules.length)`);
  await waitFor(`!owners.get(geom).block.isScrollable && getComputedStyle(geom).overflow === 'clip'`);
  assert.deepEqual(await css(), ['clip', 'clip', 'auto', 'auto'], 'viewport-only CSSOM resize restores fitting clip and removes chaining');
  await evaluate(`boxRules.insertRule('#geometry { height:100px !important }', boxRules.cssRules.length)`);
  await waitFor(`owners.get(geom).block.isScrollable && getComputedStyle(geom).overflowY === 'auto'`);
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  await evaluate(`window.stableOwner = owners.get(geom); window.stableReportCount = reports.geometry.length;
    boxRules.insertRule('#size { height:250px !important }', boxRules.cssRules.length)`);
  await waitFor('geom.scrollHeight === 250');
  await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert.equal(await evaluate('owners.get(geom) === stableOwner'), true, 'equal logical state retains owner object across content resize');
  assert.equal(await evaluate('reports.geometry.length === stableReportCount'), true, 'equal logical state is not republished after content resize');

  await evaluate(`document.getElementById('size').style.display = 'contents'`);
  await waitFor(`!owners.get(geom).inline.isScrollable && !owners.get(geom).block.isScrollable
    && getComputedStyle(geom).overflow === 'clip'`);
  await evaluate(`document.getElementById('size').remove()`);
  await waitFor('!owners.has(geom)');
  await evaluate(`geomController.send(false); keyController.send(false);
    contentController.send(false);
    Promise.all([geomController.completion, keyController.completion, contentController.completion, missingController.completion])`);
  assert.equal(await evaluate('owners.has(keyboard)'), false);
  assert.deepEqual(exceptions, []);
  console.log('useScrollableArea: native forward/reverse Tab, dynamic fallback, logical geometry, policy and cleanup');

  const showcase = process.env.USE_SCROLLABLE_AREA_SHOWCASE_URL;
  if (!showcase) return;
  await send('Page.navigate', {url: showcase});
  await waitFor(`document.querySelector('#recent-reports')?.tabIndex === 0
    && document.querySelector('[data-scroll-example="activity-history"]')?.textContent === 'At start'`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('[data-scroll-example]'), el => el.dataset.refsMounted)`),
    ['true', 'true', 'true']);
  assert.equal(await evaluate(`document.querySelector('#document-log').hasAttribute('tabindex')`), false);
  await evaluate(`document.getElementById('scroll-hook-toggle-first').focus()`);
  await tab();
  assert.equal(await evaluate(`document.activeElement.matches('#recent-reports a')`), true);
  await reverse();
  assert.equal(await focused(), 'scroll-hook-toggle-first');
  await press('Enter', 13);
  await waitFor(`!!document.querySelector('#recent-reports input')`);
  await tab();
  assert.equal(await focused(), 'recent-reports');
  await evaluate(`document.querySelector('#activity-history').scrollTop = 10000`);
  await waitFor(`document.querySelector('[data-scroll-example="activity-history"]').textContent === 'At end'`);
  assert.deepEqual(exceptions, []);
  console.log('useScrollableArea showcase: real Rust state, merged mounted refs and keyboard ownership');
});
