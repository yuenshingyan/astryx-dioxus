import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// CSS geometry probes clone rendered List/ListItem markup. Prop-to-markup
// inheritance is covered separately by list_closure; these are not visual references.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8200'});
  await waitFor(`document.querySelectorAll('#settings-list > li').length === 3`);
  const measurements = await evaluate(`(() => {
    const host = document.createElement('div');
    host.className = 'astryx-card';
    host.style.cssText = 'width:400px;border:0;--_card-padding-inline-start:24px;--_card-padding-inline-end:32px;--_card-padding-block-start:0px;--_card-padding-block-end:0px';
    document.getElementById('list-examples').append(host);
    const output = [];
    const sources = {
      label: document.getElementById('settings-list'),
      marker: document.getElementById('list-item-features'),
      avatar: document.getElementById('list-messages'),
      icon: document.getElementById('list-messages'),
    };
    try {
      for (const [kind, source] of Object.entries(sources)) {
        const list = source.cloneNode(true);
        for (const element of [list, ...list.querySelectorAll('[id]')]) element.removeAttribute('id');
        if (kind === 'icon') {
          const icon = document.querySelector('.astryx-item__start svg');
          if (!icon) throw new Error('missing rendered leading Icon fixture');
          for (const slot of list.querySelectorAll('.astryx-item__start')) slot.replaceChildren(icon.cloneNode(true));
        }
        host.append(list);
        for (const direction of ['ltr', 'rtl']) {
          host.dir = direction;
          const start = rect => direction === 'ltr' ? rect.left : -rect.right;
          const end = rect => direction === 'ltr' ? rect.right : -rect.left;
          for (const density of ['compact', 'balanced', 'spacious']) {
            list.dataset.density = density;
            for (const row of list.children) row.dataset.density = density;
            for (const edge of ['padded', 'flush', 'outset', 'bleed']) {
              list.dataset.edge = edge;
              for (const row of list.children) {
                row.className = 'astryx-item astryx-list-item' + (edge === 'padded' ? '' : ' astryx-list-item--' + edge);
              }
              for (const divided of [false, true]) {
                list.toggleAttribute('data-dividers', divided);
                for (const row of list.children) row.classList.toggle('astryx-list-item--divided', divided);
                const rows = [...list.children];
                const first = rows[0];
                const content = first.querySelector('.astryx-list-item__marker, .astryx-item__start, .astryx-item__content');
                const label = first.querySelector('.astryx-item__label');
                output.push({kind, direction, density, edge, divided,
                  contentStart: start(content.getBoundingClientRect()) - start(host.getBoundingClientRect()),
                  labelStart: start(label.getBoundingClientRect()) - start(host.getBoundingClientRect()),
                  rowStart: start(first.getBoundingClientRect()) - start(host.getBoundingClientRect()),
                  rowEnd: end(host.getBoundingClientRect()) - end(first.getBoundingClientRect()),
                  paddingBlock: parseFloat(getComputedStyle(first).paddingBlockStart),
                  gap: parseFloat(getComputedStyle(list).rowGap),
                  borders: rows.map(row => parseFloat(getComputedStyle(row).borderBlockEndWidth)),
                  markerKind: first.querySelector('.astryx-list-item__marker')?.dataset.kind ?? null,
                });
              }
            }
          }
        }
        list.remove();
      }
      return output;
    } finally {
      host.remove();
    }
  })()`);
  assert.equal(measurements.length, 4 * 2 * 3 * 4 * 2);
  const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) < 0.1, `${message}: ${actual} != ${expected}`);
  for (const metric of measurements) {
    const context = JSON.stringify(metric);
    const inset = metric.density === 'spacious' ? 12 : 8;
    const block = {compact: 4, balanced: 8, spacious: 12}[metric.density];
    near(metric.paddingBlock, block, `density block inset ${context}`);
    near(metric.gap, metric.divided ? 0 : 2, `divider gap ${context}`);
    assert.deepEqual(metric.borders, metric.borders.map((_, index) => metric.divided && index < metric.borders.length - 1 ? 1 : 0), `between rows only: ${context}`);
    near(metric.contentStart, metric.edge === 'padded' ? 24 + inset : 24, `first content aligns, not label: ${context}`);
    const expectedStart = {padded: 24, flush: 24, outset: 24 - inset, bleed: 0}[metric.edge];
    const expectedEnd = {padded: 32, flush: 32, outset: 32 - inset, bleed: 0}[metric.edge];
    near(metric.rowStart, expectedStart, `logical row start ${context}`);
    near(metric.rowEnd, expectedEnd, `logical row end ${context}`);
    if (metric.kind !== 'label') assert.ok(metric.labelStart > metric.contentStart, `leading content precedes label: ${context}`);
    assert.equal(metric.markerKind, metric.kind === 'marker' ? 'circle' : null);
  }
  // These exercise the CSS bridge, not complete Dialog/BottomSheet lifecycles
  // or pinned appearance. Host-owned padding publication is independently owned.
  const bridges = await evaluate(`(() => {
    const outer = document.createElement('div');
    outer.className = 'astryx-card';
    outer.style.cssText = 'width:400px;--container-padding-inline-start:40px;--container-padding-inline-end:48px';
    document.getElementById('list-examples').append(outer);
    const output = [];
    const hosts = [
      ['card', 'astryx-card', true, ''],
      ['section', 'astryx-section', true, ''],
      ['dialog', 'astryx-dialog', true, '--_dialog-padding:10px;'],
      ['sheet', 'astryx-bottom-sheet__content', true, ''],
      ['layout', 'astryx-layout-content', true, '--_layout-content-padding:12px;'],
      ['scroll', 'astryx-scrollable-area__content', true, ''],
      ['drawer', 'astryx-drawer', false, ''],
      ['automatic-content', 'astryx-layout-content', false, ''],
      ['automatic-panel', 'astryx-layout-panel', false, ''],
      ['popover', 'astryx-popover', false, ''],
    ];
    try {
      for (const [name, className, supported, extra] of hosts) {
        const host = document.createElement('div');
        host.className = className;
        host.style.cssText = extra + '--container-padding-inline-start:12px;--container-padding-inline-end:20px';
        outer.append(host);
        const wrapper = document.createElement('div');
        host.append(wrapper);
        const list = document.getElementById('settings-list').cloneNode(true);
        list.removeAttribute('id');
        wrapper.append(list);
        for (const direction of ['ltr', 'rtl']) {
          host.dir = direction;
          for (const edge of ['outset', 'bleed']) {
            list.dataset.edge = edge;
            for (const row of list.children) row.className = 'astryx-item astryx-list-item astryx-list-item--' + edge;
            for (const padding of [0, 7]) {
              wrapper.style.paddingInline = padding + 'px';
              const css = getComputedStyle(list);
              output.push({name, supported, direction, edge, padding,
                margins: [parseFloat(css.marginInlineStart), parseFloat(css.marginInlineEnd)]});
            }
          }
        }
        host.remove();
      }
      const list = document.getElementById('settings-list').cloneNode(true);
      list.removeAttribute('id');
      document.getElementById('list-examples').append(list);
      for (const edge of ['outset', 'bleed']) {
        list.dataset.edge = edge;
        const css = getComputedStyle(list);
        output.push({name: 'standalone', supported: false, edge,
          margins: [parseFloat(css.marginInlineStart), parseFloat(css.marginInlineEnd)]});
      }
      list.remove();
      return output;
    } finally { outer.remove(); }
  })()`);
  assert.equal(bridges.length, 82);
  for (const probe of bridges) {
    const expected = !probe.supported ? [0, 0] : probe.name === 'dialog' ? [-10, -10] : [-12, -20];
    assert.deepEqual(probe.margins.map(value => value === 0 ? 0 : value), expected,
      `nearest host only; intervening padding is not added: ${JSON.stringify(probe)}`);
  }

  const themesAndCorners = await evaluate(`(() => {
    const host = document.createElement('div');
    host.className = 'astryx-card';
    host.style.cssText = 'width:400px;border:0;--_card-padding-inline-start:24px;--_card-padding-inline-end:32px;--_card-padding-block-start:4px;--_card-padding-block-end:6px;--_card-radius:20px';
    const list = document.getElementById('settings-list').cloneNode(true);
    list.removeAttribute('id');
    host.append(list);
    document.getElementById('list-examples').append(host);
    const themes = [], corners = [];
    try {
      for (const direction of ['ltr', 'rtl']) {
        host.dir = direction;
        for (const edge of ['padded', 'flush', 'outset', 'bleed']) {
          list.dataset.edge = edge;
          for (const row of list.children) row.className = 'astryx-item astryx-list-item astryx-list-item--' + edge;
          for (const inset of [5, 40]) {
            list.style.setProperty('--astryx-item-padding-inline', inset + 'px');
            const css = getComputedStyle(list.firstElementChild);
            themes.push({direction, edge, inset, padding: [parseFloat(css.paddingInlineStart), parseFloat(css.paddingInlineEnd)]});
          }
        }
      }
      list.style.removeProperty('--astryx-item-padding-inline');
      list.dataset.edge = 'bleed';
      list.setAttribute('data-container-corner', 'true');
      for (const row of list.children) row.className = 'astryx-item astryx-list-item astryx-list-item--bleed';
      const before = document.createElement('div'), after = document.createElement('div');
      for (const hasBefore of [false, true]) {
        for (const hasAfter of [false, true]) {
          if (hasBefore) host.prepend(before); else before.remove();
          if (hasAfter) host.append(after); else after.remove();
          const first = getComputedStyle(list.firstElementChild);
          const middle = getComputedStyle(list.children[1]);
          const last = getComputedStyle(list.lastElementChild);
          corners.push({hasBefore, hasAfter,
            start: [parseFloat(first.borderStartStartRadius), parseFloat(first.borderStartEndRadius)],
            middle: [parseFloat(middle.borderStartStartRadius), parseFloat(middle.borderEndEndRadius)],
            end: [parseFloat(last.borderEndStartRadius), parseFloat(last.borderEndEndRadius)]});
        }
      }
      return {themes, corners};
    } finally { host.remove(); }
  })()`);
  assert.equal(themesAndCorners.themes.length, 16);
  for (const probe of themesAndCorners.themes) {
    assert.deepEqual(probe.padding, probe.edge === 'bleed'
      ? [Math.max(24, probe.inset), Math.max(32, probe.inset)] : [probe.inset, probe.inset],
    `theme replaces density/flush source in every mode: ${JSON.stringify(probe)}`);
  }
  assert.equal(themesAndCorners.corners.length, 4);
  for (const probe of themesAndCorners.corners) {
    assert.deepEqual(probe.start, probe.hasBefore ? [0, 0] : [16, 16], 'start corner only at first container child');
    assert.deepEqual(probe.end, probe.hasAfter ? [0, 0] : [14, 14], 'end corner only at last container child');
    assert.deepEqual(probe.middle, [0, 0], 'interior bleed row stays square');
  }
  assert.deepEqual(exceptions, []);
  console.log('List closure: density, divider boundaries and first-content edge alignment in LTR/RTL');
});
