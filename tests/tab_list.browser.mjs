import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8227'});
  const overview = "document.getElementById('overview-tab')";
  const activity = "document.getElementById('activity-tab')";
  await waitFor(`${overview}?.tabIndex === 0`);
  await evaluate(`${overview}.focus()`);
  const key = async (name, code, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: name, code: name, windowsVirtualKeyCode: code, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: name, code: name, windowsVirtualKeyCode: code});
  };
  await key('ArrowLeft', 37);
  await waitFor(`document.activeElement === ${activity}`);
  assert.equal(await evaluate(`${overview}.getAttribute('aria-selected')`), 'true');
  assert.deepEqual(await evaluate(`[${overview}.tabIndex, ${activity}.tabIndex]`), [-1, 0]);
  await key('Enter', 13, '\r');
  await waitFor(`${activity}.getAttribute('aria-selected') === 'true' && !document.getElementById('activity-panel').hidden`);
  assert.ok(await evaluate(`document.getElementById('overview-panel').hidden`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'tablist' && node.name?.value === 'Project views'));
  const host = "document.getElementById('overflow-tabs')";
  const strip = `${host}.querySelector('.astryx-tab-strip')`;
  const first = `${strip}.querySelector('[data-tab-value=summary]')`;
  const last = `${strip}.querySelector('[data-tab-value=settings]')`;
  const hasFades = (left, right) => `(() => {
    const strip = ${strip};
    return strip?.hasAttribute('data-tab-overflow-left') === ${left} &&
      strip.hasAttribute('data-tab-overflow-right') === ${right};
  })()`;
  const mask = `getComputedStyle(${strip}).maskImage`;
  const expectFades = async (left, right) => {
    await waitFor(hasFades(left, right));
    assert.equal(await evaluate(`${mask} !== 'none'`), left || right);
  };
  await expectFades(false, true);
  await evaluate(`${strip}.scrollLeft = (${strip}.scrollWidth - ${strip}.clientWidth) / 2`);
  await expectFades(true, true);
  await evaluate(`${first}.focus()`);
  await key('End', 35);
  await waitFor(`document.activeElement === ${last}`);
  await expectFades(true, false);
  assert.equal(await evaluate(`${first}.getAttribute('aria-current')`), 'true');
  assert.equal(await evaluate(`${strip}.querySelectorAll('[tabindex="0"]').length`), 1);
  assert.ok(await evaluate(`(() => {
    const stop = ${last};
    const viewport = ${strip}.getBoundingClientRect();
    const style = getComputedStyle(stop);
    const ring = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
    return stop.matches(':focus-visible') && style.outlineStyle !== 'none' &&
      stop.getBoundingClientRect().right + ring <= viewport.right + 1;
  })()`));
  await key('Enter', 13, '\r');
  await waitFor(`${last}.getAttribute('aria-current') === 'true'`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'forced-colors', value: 'active'}]});
  await waitFor(`${mask} === 'none'`);
  assert.equal(await evaluate(`getComputedStyle(${last}.querySelector('.astryx-tab-indicator')).borderBlockEndStyle`), 'solid');
  assert.notEqual(await evaluate(`getComputedStyle(${last}).outlineStyle`), 'none');
  await send('Emulation.setEmulatedMedia', {features: []});
  await key('Home', 36);
  await waitFor(`document.activeElement === ${first}`);
  await expectFades(false, true);
  await evaluate(`${first}.blur(); ${first}.click()`);
  await waitFor(`${first}.getAttribute('aria-current') === 'true'`);
  await evaluate(`${last}.click()`);
  await expectFades(true, false);
  await evaluate(`${host}.style.inlineSize = 'max-content'`);
  await expectFades(false, false);
  await evaluate(`${host}.dir = 'rtl'; ${host}.style.inlineSize = '16rem'`);
  await expectFades(false, true);
  await evaluate(`${strip}.scrollLeft = 0`);
  await expectFades(true, false);

  const named = label => `document.querySelector('#tab-list-examples nav[aria-label="${label}"]')`;
  for (const title of ['With Actions', 'With Badge', 'With Icons', 'With Overflow Menu']) {
    assert.equal(await evaluate(`[...document.querySelectorAll('#tab-list-examples > h3')].filter(heading => heading.textContent === 'TabList — ${title}').length`), 1,
      `the pinned ${title} recipe is registered exactly once`);
  }
  const fill = named('Fill layout');
  assert.ok(await evaluate(`(() => {
    const list = ${fill};
    const widths = [...list.querySelectorAll('.astryx-tab')].map(tab => tab.getBoundingClientRect().width);
    return widths.length === 3 && Math.max(...widths) - Math.min(...widths) < 1 &&
      list.getBoundingClientRect().width === list.parentElement.getBoundingClientRect().width &&
      getComputedStyle(list).borderBlockEndStyle === 'solid';
  })()`), 'fill distributes width equally above a divider');
  assert.equal(await evaluate(`${fill}.parentElement.previousElementSibling.textContent`), 'TabList — Fill Layout');
  assert.deepEqual(await evaluate(`[...${fill}.querySelectorAll('[data-tab-value]')].map(tab => tab.dataset.tabValue)`),
    ['home', 'projects', 'settings'], 'fill recipe retains the pinned navigation values');
  await evaluate(`${fill}.querySelector('[data-tab-value=settings]').click()`);
  await waitFor(`${fill}.querySelector('[data-tab-value=settings]').getAttribute('aria-current') === 'true'`);
  assert.equal(await evaluate(`${fill}.querySelectorAll('[aria-current=true]').length`), 1);
  assert.ok(await evaluate(`(() => {
    const widths = [...${fill}.querySelectorAll('[data-tab-value]')].map(tab => tab.getBoundingClientRect().width);
    return Math.max(...widths) - Math.min(...widths) < 1;
  })()`), 'fill remains equal-width after controlled selection changes');
  assert.ok(await evaluate(`(() => {
    const list = ${named('Items')};
    const tab = list.querySelector('.astryx-tab').getBoundingClientRect();
    const action = list.querySelector('button[aria-label="Filter"]').getBoundingClientRect();
    return Math.abs(tab.top - action.top) < 1 && Math.abs(tab.bottom - action.bottom) < 1 &&
      action.left > list.querySelector('[data-tab-value=archived]').getBoundingClientRect().right;
  })()`), 'same-size actions share the tab baseline and sit at the end');

  const actions = named('Items');
  assert.deepEqual(await evaluate(`[...${actions}.querySelectorAll('[data-tab-value]')].map(tab => [tab.dataset.tabValue, tab.querySelector('.astryx-tab__label > span').textContent])`),
    [['all', 'All items'], ['active', 'Active'], ['archived', 'Archived']]);
  assert.deepEqual(await evaluate(`[...${actions}.querySelectorAll('.astryx-tab-strip > div > button')].map(button => button.getAttribute('aria-label') ?? button.textContent.trim())`),
    ['Filter', 'New item'], 'actions keep their pinned order and accessible names');
  for (const dir of ['ltr', 'rtl']) {
    await evaluate(`${actions}.dir = '${dir}'`);
    assert.ok(await evaluate(`(() => {
      const list = ${actions};
      const first = list.querySelector('[data-tab-value=all]').getBoundingClientRect();
      const last = list.querySelector('[data-tab-value=archived]').getBoundingClientRect();
      const filter = list.querySelector('button[aria-label="Filter"]').getBoundingClientRect();
      const create = list.querySelector('.astryx-tab-strip > div > button:last-child').getBoundingClientRect();
      const strip = list.querySelector('.astryx-tab-strip').getBoundingClientRect();
      return list.dataset.size === 'lg' && list.dataset.divider === 'true' &&
        Math.abs(first.top - create.top) < 1 && Math.abs(first.bottom - create.bottom) < 1 &&
        ('${dir}' === 'ltr'
          ? Math.abs(first.left - strip.left) < 1 && filter.left > last.right && Math.abs(create.right - strip.right) < 1
          : Math.abs(first.right - strip.right) < 1 && filter.right < last.left && Math.abs(create.left - strip.left) < 1);
    })()`), `tabs align to inline start and both actions to inline end in ${dir}`);
  }
  await evaluate(`${actions}.removeAttribute('dir')`);

  for (const dir of ['ltr', 'rtl']) {
    assert.ok(await evaluate(`(() => {
      const header = document.querySelector('#tab-list-bleed .astryx-layout-header__inner');
      header.dir = '${dir}';
      const list = ${named('Full-bleed layout')};
      const outer = header.getBoundingClientRect();
      const rail = list.getBoundingClientRect();
      const tabs = [...list.querySelectorAll('.astryx-tab')].map(tab => tab.getBoundingClientRect());
      const inset = parseFloat(getComputedStyle(header).paddingInlineStart);
      const stopPadding = parseFloat(getComputedStyle(list.querySelector('.astryx-tab')).paddingInlineStart);
      return Math.abs(outer.left - rail.left) < 1 && Math.abs(outer.right - rail.right) < 1 &&
        Math.abs(Math.min(...tabs.map(t => t.left)) + stopPadding - outer.left - inset) < 1 &&
        Math.abs(Math.max(...tabs.map(t => t.right)) - stopPadding - outer.right + inset) < 1 &&
        Math.abs(outer.bottom - rail.bottom - parseFloat(getComputedStyle(header).paddingBlockEnd)) < 1;
    })()`), `full bleed cancels only inline insets in ${dir}`);
  }

  const modeStrip = "document.querySelector('#tab-list-overflow-modes .astryx-tab-strip')";
  const toggleMode = "document.getElementById('tab-list-toggle-scroll')";
  const modeRightArrow = "document.querySelector('#tab-list-overflow-modes [data-scroll-edge=right]')";
  await waitFor(`getComputedStyle(${modeStrip}).overflowX === 'visible'`);
  assert.ok(await evaluate(`${modeStrip}.scrollWidth > ${modeStrip}.clientWidth && !${modeRightArrow}`));
  assert.equal(await evaluate(`${modeStrip}.scrollLeft = 100; ${modeStrip}.scrollLeft`), 0);
  await evaluate(`${toggleMode}.click()`);
  await waitFor(`${modeStrip}.hasAttribute('data-tab-overflow-right')`);
  assert.equal(await evaluate(`getComputedStyle(${modeStrip}).overflowX`), 'auto');
  assert.equal(await evaluate(`${modeRightArrow}.tabIndex`), -1);
  assert.equal(await evaluate(`${modeRightArrow}.getAttribute('aria-hidden')`), 'true');
  if (await evaluate(`matchMedia('(hover: hover)').matches`)) {
    assert.equal(await evaluate(`getComputedStyle(${modeRightArrow}).display`), 'flex');
    await evaluate(`${toggleMode}.focus(); ${modeRightArrow}.scrollIntoView({block: 'center'})`);
    const point = await evaluate(`(() => {
      const r = ${modeRightArrow}.getBoundingClientRect();
      return {x: r.x + r.width / 2, y: r.y + r.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, ...point});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point});
    await waitFor(`${modeStrip}.scrollLeft > 0`);
    assert.ok(await evaluate(`document.activeElement === ${toggleMode}`));
  } else {
    assert.equal(await evaluate(`getComputedStyle(${modeRightArrow}).display`), 'none');
  }
  await evaluate(`${toggleMode}.click()`);
  await waitFor(`getComputedStyle(${modeStrip}).overflowX === 'visible' && !${modeStrip}.hasAttribute('data-tab-overflow-right')`);

  const menu = named('Workspace with overflow menu');
  const menuTrigger = `${menu}.querySelector('[aria-haspopup=menu]')`;
  assert.equal(await evaluate(`${menu}.querySelectorAll('.astryx-tab-strip > .astryx-tab').length`), 3);
  await evaluate(`${menuTrigger}.click()`);
  await waitFor(`${menuTrigger}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('[role=menuitemradio]')].map(item => item.getAttribute('aria-label'))`),
    ['Analytics', 'Reports', 'Billing']);
  // A curated menu must not absorb strip tabs when space becomes scarce.
  await evaluate(`${menu}.style.inlineSize = '8rem'`);
  await waitFor(`(() => {
    const strip = ${menu}.querySelector('.astryx-tab-strip');
    return strip.scrollWidth > strip.clientWidth &&
      (strip.hasAttribute('data-tab-overflow-left') || strip.hasAttribute('data-tab-overflow-right'));
  })()`);
  assert.equal(await evaluate(`getComputedStyle(${menu}.querySelector('.astryx-tab-strip')).overflowX`), 'auto',
    'curated navigation coexists with scrolling');
  assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('.astryx-tab-strip > [data-tab-value]:not([data-tab-menu])')].map(tab => tab.dataset.tabValue)`),
    ['home', 'projects'], 'narrowing does not replace navigation tabs with menu items');
  assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('[role=menuitemradio]')].map(item => item.getAttribute('aria-label'))`),
    ['Analytics', 'Reports', 'Billing'], 'narrowing does not automatically populate the curated menu');
  await evaluate(`${menu}.style.removeProperty('inline-size')`);
  await evaluate(`${menu}.querySelector('[aria-label="Reports"]').click()`);
  await waitFor(`${menuTrigger}.getAttribute('aria-current') === 'true' && ${menuTrigger}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`${menu}.querySelector('[data-tab-value=home]').getAttribute('aria-current')`), null);

  for (const label of ['Analytics', 'Reports', 'Billing']) {
    await evaluate(`${menuTrigger}.click()`);
    await waitFor(`${menuTrigger}.getAttribute('aria-expanded') === 'true'`);
    await evaluate(`${menu}.querySelector('[role=menuitemradio][aria-label="${label}"]').click()`);
    await waitFor(`${menuTrigger}.getAttribute('aria-current') === 'true' && ${menuTrigger}.getAttribute('aria-expanded') === 'false'`);
    await evaluate(`${menuTrigger}.click()`);
    await waitFor(`${menuTrigger}.getAttribute('aria-expanded') === 'true'`);
    assert.deepEqual(await evaluate(`[...${menu}.querySelectorAll('[role=menuitemradio][aria-checked=true]')].map(item => item.getAttribute('aria-label'))`),
      [label], 'each curated option updates caller-owned selection and persists on reopening');
    await evaluate(`${menuTrigger}.click(); ${menu}.querySelector('[data-tab-value=home]').click()`);
    await waitFor(`${menu}.querySelector('[data-tab-value=home]').getAttribute('aria-current') === 'true'`);
    assert.equal(await evaluate(`${menuTrigger}.getAttribute('aria-current')`), null,
      'returning to an inline tab clears the menu current marker');
  }

  const badge = named('Mail folders');
  assert.deepEqual(await evaluate(`[...${badge}.querySelectorAll('.astryx-badge')].map(item => [item.dataset.variant, item.textContent.trim()])`),
    [['error', '5'], ['neutral', '2']]);
  const icons = named('Icon tabs');
  assert.equal(await evaluate(`${icons}.querySelectorAll('.astryx-tab__icon[aria-hidden="true"] > svg').length`), 2);
  assert.deepEqual(await evaluate(`[...${badge}.querySelectorAll('[data-tab-value]')].map(tab => [tab.dataset.tabValue, tab.querySelector('.astryx-tab__label > span').textContent, [...tab.querySelectorAll('.astryx-badge')].map(item => [item.dataset.variant, item.textContent.trim()])])`),
    [['inbox', 'Inbox', [['error', '5']]], ['sent', 'Sent', []], ['drafts', 'Drafts', [['neutral', '2']]]],
    'urgent and informational counts belong to Inbox and Drafts, not Sent');
  assert.deepEqual(await evaluate(`[...${icons}.querySelectorAll('[data-tab-value]')].map(tab => [tab.dataset.tabValue, tab.querySelector('.astryx-tab__label > span').textContent])`),
    [['home', 'Home'], ['settings', 'Settings']]);
  assert.ok(await evaluate(`[...${icons}.querySelectorAll('[data-tab-value]')].every(tab => {
    const icon = tab.querySelector('.astryx-tab__icon');
    const label = tab.querySelector('.astryx-tab__label');
    return icon.getAttribute('aria-hidden') === 'true' && !!icon.querySelector('svg path') &&
      icon.getBoundingClientRect().right <= label.getBoundingClientRect().left;
  })`), 'each decorative icon leads its visible text label');
  for (const [list, values] of [[actions, ['all', 'active', 'archived']], [badge, ['inbox', 'sent', 'drafts']], [icons, ['home', 'settings']]]) {
    for (const value of values) {
      await evaluate(`${list}.querySelector('[data-tab-value=${value}]').click()`);
      await waitFor(`${list}.querySelector('[data-tab-value=${value}]').getAttribute('aria-current') === 'true'`);
      assert.equal(await evaluate(`${list}.querySelectorAll('[aria-current=true]').length`), 1,
        'each recipe accepts tab selection with exactly one current marker');
    }
  }
  const status = named('Environments');
  assert.equal(await evaluate(`${status}.previousElementSibling.textContent`), 'TabList — With Status Dot');
  const statusRecipe = `(() => [...${status}.querySelectorAll('[data-tab-value]')].map(tab => [
    tab.dataset.tabValue,
    tab.querySelector('.astryx-tab__label > span').textContent,
    [...tab.querySelectorAll('.astryx-tab__end > .astryx-status-dot')].map(dot => [
      dot.dataset.variant, dot.getAttribute('aria-label')
    ])
  ]))()`;
  const expectedStatusRecipe = [
    ['production', 'Production', [['success', 'Healthy']]],
    ['staging', 'Staging', [['warning', 'Degraded']]],
    ['development', 'Development', []],
  ];
  assert.deepEqual(await evaluate(statusRecipe), expectedStatusRecipe,
    'pinned environment values, labels and passive end-content status associations');
  assert.equal(await evaluate(`${status}.querySelector('[aria-current=true]').dataset.tabValue`), 'production',
    'the pinned status recipe starts on Production');
  for (const value of ['staging', 'development', 'production']) {
    await evaluate(`${status}.querySelector('[data-tab-value=${value}]').click()`);
    await waitFor(`${status}.querySelector('[data-tab-value=${value}]').getAttribute('aria-current') === 'true'`);
    assert.equal(await evaluate(`${status}.querySelectorAll('[aria-current=true]').length`), 1,
      'every environment accepts controlled selection with one current marker');
    assert.deepEqual(await evaluate(statusRecipe), expectedStatusRecipe,
      'environment health stays attached to its tab independently of selection');
  }
  for (const list of [badge, icons, status]) {
    assert.equal(await evaluate(`${list}.querySelectorAll('.astryx-tab :is(button, a[href], [tabindex="0"])').length`), 0);
  }

  const basic = "document.getElementById('tab-list-basic')";
  const rest = `${basic}.querySelector('[data-tab-value=projects]')`;
  const current = `${basic}.querySelector('[aria-current=true]')`;
  const contrast = tab => `(() => {
    const ctx = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
    const rgba = color => {
      ctx.clearRect(0, 0, 1, 1);
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      return [...ctx.getImageData(0, 0, 1, 1).data];
    };
    const style = getComputedStyle(${tab});
    const ink = rgba(style.color);
    const surface = rgba(getComputedStyle(${basic}).backgroundColor);
    const overlay = rgba(style.backgroundColor);
    const alpha = overlay[3] / 255;
    const backdrop = surface.slice(0, 3).map((channel, i) => (1 - alpha) * channel + alpha * overlay[i]);
    const luminance = rgb => rgb.slice(0, 3).map(channel => channel / 255)
      .map(channel => channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4)
      .reduce((sum, channel, i) => sum + channel * [0.2126, 0.7152, 0.0722][i], 0);
    const values = [luminance(ink), luminance(backdrop)];
    return (Math.max(...values) + 0.05) / (Math.min(...values) + 0.05);
  })()`;
  const checkContrast = async (tab, state) => {
    const ratio = await evaluate(contrast(tab));
    assert.ok(ratio >= 4.5, `${state} tab label has ${ratio.toFixed(2)}:1 contrast`);
  };
  for (const scheme of ['light', 'dark']) {
    await evaluate(`${basic}.style.colorScheme = '${scheme}'; ${basic}.scrollIntoView({block: 'center'})`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
    const restingBackground = await evaluate(`getComputedStyle(${rest}).backgroundColor`);
    await checkContrast(rest, `${scheme} rest`);
    await checkContrast(current, `${scheme} selected`);
    const point = await evaluate(`(() => {
      const r = ${rest}.getBoundingClientRect();
      return {x: r.x + r.width / 2, y: r.y + r.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
    await waitFor(`${rest}.matches(':hover')`);
    const hoveredBackground = await evaluate(`getComputedStyle(${rest}).backgroundColor`);
    assert.notEqual(hoveredBackground, restingBackground);
    await checkContrast(rest, `${scheme} hover`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, ...point});
    await waitFor(`${rest}.matches(':active')`);
    assert.notEqual(await evaluate(`getComputedStyle(${rest}).backgroundColor`), hoveredBackground);
    await checkContrast(rest, `${scheme} pressed`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', buttons: 1, x: 0, y: 0});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', x: 0, y: 0, clickCount: 1});
  }
  assert.equal(await evaluate("document.querySelector('#tab-list-examples > h2').textContent"), 'Tab List');
  assert.deepEqual(await evaluate(`[...${basic}.querySelectorAll('[data-tab-value]')].map(tab => [tab.dataset.tabValue, tab.querySelector('.astryx-tab__label > span').textContent])`),
    [['home', 'Home'], ['projects', 'Projects'], ['settings', 'Settings']],
    'TabListShowcase retains the pinned labels, values and order');
  for (const value of ['projects', 'settings', 'home']) {
    await evaluate(`${basic}.querySelector('[data-tab-value=${value}]').click()`);
    await waitFor(`${basic}.querySelector('[data-tab-value=${value}]').getAttribute('aria-current') === 'true'`);
    assert.equal(await evaluate(`${basic}.querySelectorAll('[aria-current=true]').length`), 1,
      'the basic recipe accepts selection through its caller-owned state');
  }
  assert.deepEqual(exceptions, []);
  console.log('TabList: semantics, geometry, overflow modes, curated menu and contrast passed');
});
