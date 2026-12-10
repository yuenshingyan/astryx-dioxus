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
  assert.deepEqual(exceptions, []);
  console.log('List closure: density, divider boundaries and first-content edge alignment in LTR/RTL');
});
