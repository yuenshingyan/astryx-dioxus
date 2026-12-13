import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Additional behavioral coverage; this suite makes no raster-parity claim.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setTouchEmulationEnabled', {enabled:false});
  await send('Emulation.setDeviceMetricsOverride', {width:1200, height:1600, deviceScaleFactor:1, mobile:false});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8282'});
  await waitFor(`document.getElementById('submenu-resources')?.dataset.mounted === 'true'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus() && document.visibilityState === "visible"');
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  const openRoot = async id => {
    await evaluate(`(() => {
      const button = document.getElementById('${id}').querySelector('[data-dropdown-menu-button]');
      button.scrollIntoView({block:'center'}); button.focus();
    })()`);
    await press('ArrowDown', 'ArrowDown', 40);
    await waitFor(`(() => {
      const button = document.getElementById('${id}').querySelector('[data-dropdown-menu-button]');
      return document.getElementById(button.getAttribute('aria-controls')).matches(':popover-open');
    })()`);
  };

  await openRoot('submenu-drill-example');
  const timings = await evaluate(`(() => {
    const root = document.getElementById('submenu-drill-example');
    const row = [...root.querySelectorAll('[data-dropdown-sub-menu-trigger]')]
      .find(node => node.textContent.includes('Syncing'));
    const panel = document.getElementById(row.getAttribute('aria-controls'));
    const isOpen = () => panel.matches(':popover-open');
    const originalSet = window.setTimeout;
    const originalClear = window.clearTimeout;
    const timers = new Map();
    let now = 0, nextId = -1;
    // Virtualize only this controller's declared hover delays. All other
    // browser/framework tasks retain native scheduling. No wall-clock sleeps.
    window.setTimeout = (callback, delay, ...args) => {
      if (![150, 200, 900, 1200, 60000].includes(Number(delay)))
        return originalSet(callback, delay, ...args);
      const id = nextId--;
      timers.set(id, {at: now + Number(delay), callback: () => callback(...args)});
      return id;
    };
    window.clearTimeout = id => {
      if (!timers.delete(id)) originalClear(id);
    };
    const advance = ms => {
      now += ms;
      for (const [id, timer] of timers) {
        if (timer.at <= now) { timers.delete(id); timer.callback(); }
      }
    };
    const hover = type => row.dispatchEvent(new PointerEvent(type,
      {bubbles:true, pointerType:'mouse', relatedTarget:document.body}));
    const key = key => row.dispatchEvent(new KeyboardEvent('keydown', {bubbles:true, cancelable:true, key}));
    const result = {};
    try {
      result.spinner = !!row.querySelector('.astryx-spinner__rotor');
      result.caretAbsent = !row.querySelector('.astryx-dropdown-sub-menu__chevron');
      result.enabled = row.getAttribute('aria-disabled') !== 'true';
      result.defaults = [panel.dataset.subMenuDelay, panel.dataset.subMenuHideDelay, panel.dataset.dropdownSubMenu];
      hover('pointerover'); advance(149); result.closedAt149 = !isOpen();
      advance(1); result.openAt150 = isOpen();
      result.intrinsicWidth = panel.getBoundingClientRect().width;
      hover('pointerout'); advance(199); result.openAt199 = isOpen();
      advance(1); result.closedAt200 = !isOpen();

      panel.dataset.subMenuDelay = '900'; panel.dataset.subMenuHideDelay = '1200';
      hover('pointerover'); advance(899); result.closedAt899 = !isOpen();
      advance(1); result.openAt900 = isOpen();
      hover('pointerout'); advance(1199); result.openAt1199 = isOpen();
      advance(1); result.closedAt1200 = !isOpen();

      panel.dataset.subMenuDelay = '60000';
      for (const [name, value] of [['enter', 'Enter'], ['space', ' '], ['arrow', 'ArrowRight']]) {
        key(value); result[name + 'Immediate'] = isOpen();
        panel.dispatchEvent(new KeyboardEvent('keydown', {bubbles:true, cancelable:true, key:'Escape'}));
      }
      // The real touch input below uses this long delay as well.
      return result;
    } finally {
      window.setTimeout = originalSet; window.clearTimeout = originalClear;
    }
  })()`);
  assert.deepEqual(timings.defaults, ['150', '200', 'adaptive']);
  for (const name of ['spinner', 'caretAbsent', 'enabled', 'closedAt149', 'openAt150',
    'openAt199', 'closedAt200', 'closedAt899', 'openAt900', 'openAt1199', 'closedAt1200',
    'enterImmediate', 'spaceImmediate', 'arrowImmediate']) {
    assert.equal(timings[name], true, name);
  }
  assert.ok(timings.intrinsicWidth >= 160 && timings.intrinsicWidth < 200,
    `short default flyout is intrinsically sized with a 160px minimum: ${timings.intrinsicWidth}`);

  await send('Emulation.setTouchEmulationEnabled', {enabled:true, maxTouchPoints:1});
  const point = await evaluate(`(async () => {
    const row = [...document.getElementById('submenu-drill-example').querySelectorAll('[data-dropdown-sub-menu-trigger]')]
      .find(node => node.textContent.includes('Syncing'));
    // Touch emulation changes hit targets; finish that layout before timing input.
    let previous, stable = 0;
    for (let frame = 0; frame < 60; frame++) {
      await new Promise(requestAnimationFrame);
      const {left, top, width, height} = row.getBoundingClientRect();
      const point = {x:left + width/2, y:top + height/2, id:1};
      const bounds = JSON.stringify([left, top, width, height]);
      stable = bounds === previous && row.contains(document.elementFromPoint(point.x, point.y))
        ? stable + 1 : 0;
      if (stable >= 2) return point;
      previous = bounds;
    }
    throw new Error('Syncing touch target did not settle or is obscured');
  })()`);
  const touchStartedAt = Date.now();
  await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[point]});
  await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  // A 60-second hover delay must not gate touch activation. The existing
  // suite separately verifies adaptive mode changes only on root reopen.
  await waitFor(`(() => {
    const row = [...document.getElementById('submenu-drill-example').querySelectorAll('[data-dropdown-sub-menu-trigger]')]
      .find(node => node.textContent.includes('Syncing'));
    return row.getAttribute('aria-expanded') === 'true';
  })()`);
  assert.ok(Date.now() - touchStartedAt < 2000, 'touch opens within 2s despite a 60s hover delay');
  await press('Escape', 'Escape', 27);
  await press('Escape', 'Escape', 27);
  await send('Emulation.setTouchEmulationEnabled', {enabled:false});

  await openRoot('submenu-flyout-example');
  const disabled = await evaluate(`(() => {
    const row = document.getElementById('submenu-unavailable');
    const panel = document.getElementById(row.getAttribute('aria-controls'));
    const states = [];
    const record = () => states.push(row.getAttribute('aria-expanded') === 'false' &&
      !panel.matches(':popover-open') && !panel.hasAttribute('data-dropdown-drilled'));
    row.click(); record();
    for (const key of ['Enter', ' ', 'ArrowRight']) {
      row.focus(); row.dispatchEvent(new KeyboardEvent('keydown', {bubbles:true, cancelable:true, key})); record();
    }
    row.dispatchEvent(new PointerEvent('pointerover', {bubbles:true, pointerType:'mouse'}));
    return states;
  })()`);
  assert.deepEqual(disabled, [true, true, true, true], 'disabled click and all open keys leave the panel closed');
  assert.equal(await evaluate(`new Promise(resolve => setTimeout(() => {
    const row = document.getElementById('submenu-unavailable');
    resolve(row.getAttribute('aria-expanded') === 'false');
  }, 250))`), true, 'disabled hover never opens after the default delay');
  await send('Emulation.setTouchEmulationEnabled', {enabled:true, maxTouchPoints:1});
  const disabledPoint = await evaluate(`(() => {
    const {left, top, width, height} = document.getElementById('submenu-unavailable').getBoundingClientRect();
    return {x:left + width/2, y:top + height/2, id:1};
  })()`);
  await send('Input.dispatchTouchEvent', {type:'touchStart', touchPoints:[disabledPoint]});
  await send('Input.dispatchTouchEvent', {type:'touchEnd', touchPoints:[]});
  assert.equal(await evaluate(`document.getElementById('submenu-unavailable').getAttribute('aria-expanded')`), 'false',
    'disabled touch does not open');
  assert.equal(await evaluate(`document.querySelector('#submenu-flyout-example output').dataset.clicks`), '0',
    'disabled activation never reaches caller click handler');
  await send('Emulation.setTouchEmulationEnabled', {enabled:false});
  assert.deepEqual(exceptions, []);
  console.log('Dropdown submenu closure: default/override timer boundaries, immediate keys/touch, spinner, intrinsic minimum, disabled inputs');
});
