import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {neutral, referenceTable} from './fixtures/table-row-closure/reference.mjs';

const tile = {width: 280, height: 180};
const columns = 4;
const clip = {x: 0, y: 0, width: columns * tile.width, height: 5 * tile.height, scale: 1};

function mountCapture({width, height}, columns, index, scheme, {surface, ink}, settings, markup) {
  const host = document.createElement('div');
  host.id = `table-row-capture-${index}`;
  const x = (index % columns) * width;
  const y = Math.floor(index / columns) * height;
  host.style.cssText = `position:fixed;left:${x}px;top:${y}px;z-index:2147483647;` +
    `box-sizing:border-box;width:${width}px;height:${height}px;padding:8px;direction:ltr;` +
    `background:${surface};color:${ink};color-scheme:${scheme};font:400 18px/1.4286 Figtree;`;
  if (markup !== null) {
    // Reference rules must not leak into neighboring settings in the contact sheet.
    host.innerHTML = markup.replaceAll('.row-reference', `#${host.id} .row-reference`);
  } else if (settings === null) {
    host.innerHTML = '<table style="border-spacing:0;text-align:start"><tbody></tbody></table>';
    host.querySelector('tbody').append(document.getElementById('project-hours-row').cloneNode(true));
  } else {
    host.dataset.astryxTheme = 'neutral';
    const table = document.getElementById('quarterly-table').cloneNode(true);
    table.removeAttribute('id');
    table.removeAttribute('style'); // Remove the showcase's caller-supplied minimum width.
    const body = table.tBodies[0];
    [...body.rows].slice(3).forEach(row => row.remove());
    for (const row of table.rows) [...row.cells].slice(2).forEach(cell => cell.remove());
    table.append(document.getElementById('project-table-footer').cloneNode(true));
    table.dataset.dividers = settings.dividers;
    table.toggleAttribute('data-striped', settings.isStriped);
    table.toggleAttribute('data-hover', settings.hasHover);
    host.append(table);
  }
  // Keep the source nodes addressable by their showcase IDs across captures.
  host.querySelectorAll('[id]').forEach(element => element.removeAttribute('id'));
  document.getElementById(host.id)?.remove();
  document.body.append(host);
  const {left, top, right, bottom, width: tableWidth, height: tableHeight} = host.querySelector('table').getBoundingClientRect();
  return tableWidth > 0 && tableHeight > 0 && left >= x + 8 && top >= y + 8 &&
    right <= x + width - 8 && bottom <= y + height - 8;
}

async function firstPixelMismatch(reference, output, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Unexpected capture size');
    const canvas = new OffscreenCanvas(width, height).getContext('2d');
    canvas.drawImage(image, 0, 0);
    return canvas.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(output)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let hasPaint = false;
  for (let i = 0; i < expected.length; i += 4) {
    for (let c = 0; c < 4; c++) {
      hasPaint ||= expected[i + c] !== expected[c];
      if (expected[i + c] !== actual[i + c]) {
        return {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: rgba(expected, i), actual: rgba(actual, i)};
      }
    }
  }
  return hasPaint ? null : {error: 'blank reference'};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8173'});
  await waitFor(`['project-hours-row', 'project-table-footer', 'quarterly-table'].every(id => document.getElementById(id))`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  assert.equal(await evaluate(`matchMedia('(hover: hover)').matches`), true, 'desktop hover media query');
  for (const weight of [400, 600, 700]) {
    assert.equal(await evaluate(`document.fonts.load('${weight} 14px Figtree').then(faces =>
      faces.some(face => face.status === 'loaded'))`), true, `local Figtree weight ${weight} loaded`);
  }

  const toggles = [false, true];
  const cases = [null, ...['rows', 'columns', 'grid', 'none'].flatMap(dividers =>
    toggles.flatMap(isStriped => toggles.map(hasHover => ({dividers, isStriped, hasHover}))))];
  const states = [null, 1, 0];
  // Keep every setting and exact pixel assertion, but capture 17 tiles together.
  // Real pointer hit-testing remains covered by table_row; forced :hover lets
  // this paint-only comparison batch rows without 150+ compositor captures.
  await send('DOM.enable');
  await send('CSS.enable');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1199, y: 1599});
  const capture = async (scheme, colors, isReference) => {
    await evaluate(`(() => {
      document.getElementById('table-row-capture-backing')?.remove();
      const backing = document.createElement('div');
      backing.id = 'table-row-capture-backing';
      backing.style.cssText = 'position:fixed;left:0;top:0;z-index:2147483646;' +
        'width:${clip.width}px;height:${clip.height}px;background:${colors.surface}';
      document.body.append(backing);
    })()`);
    for (const [index, settings] of cases.entries()) {
      const markup = isReference ? referenceTable(settings, colors) : null;
      const args = [tile, columns, index, scheme, colors, settings, markup].map(value => JSON.stringify(value));
      assert.equal(await evaluate(`(${mountCapture})(${args.join(',')})`), true,
        `${scheme}/case ${index}: full table fits its tile`);
    }
    const {root} = await send('DOM.getDocument');
    const rows = await Promise.all(cases.map(async (_, index) => {
      const {nodeIds} = await send('DOM.querySelectorAll', {
        nodeId: root.nodeId, selector: `#table-row-capture-${index} tbody tr`,
      });
      return nodeIds;
    }));
    const images = [];
    let previous = null;
    for (const state of states) {
      await Promise.all(rows.map(async nodes => {
        if (previous !== null) {
          await send('CSS.forcePseudoState', {nodeId: nodes[Math.min(previous, nodes.length - 1)], forcedPseudoClasses: []});
        }
        if (state !== null) {
          await send('CSS.forcePseudoState', {nodeId: nodes[Math.min(state, nodes.length - 1)], forcedPseudoClasses: ['hover']});
        }
      }));
      const paints = await evaluate(`Array.from({length: ${cases.length}}, (_, index) => {
        const body = document.querySelector('#table-row-capture-' + index + ' tbody');
        const row = body.rows[${state === null ? 0 : state}] ?? body.rows[0];
        return {hover: row.matches(':hover'), background: getComputedStyle(row).backgroundColor};
      })`);
      for (const [index, paint] of paints.entries()) {
        assert.equal(paint.hover, state !== null, `${scheme}/case ${index}: requested pseudo-state`);
        if (isReference && state === 0 && cases[index]?.hasHover) {
          assert.notEqual(paint.background, 'rgba(0, 0, 0, 0)',
            `${scheme}/case ${index}: reference hover paints the unstriped row`);
        }
      }
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      images.push(data);
      previous = state;
    }
    return images;
  };

  for (const [scheme, colors] of Object.entries(neutral)) {
    const expected = await capture(scheme, colors, true);
    const actual = await capture(scheme, colors, false);
    for (const [i, state] of states.entries()) {
      const args = [expected[i], actual[i], clip].map(value => JSON.stringify(value));
      const mismatch = await evaluate(`(${firstPixelMismatch})(${args.join(',')})`);
      const caseIndex = mismatch && Math.floor(mismatch.y / tile.height) * columns + Math.floor(mismatch.x / tile.width);
      assert.equal(mismatch, null,
        `${scheme}/${state === null ? 'idle' : `body row ${state + 1} hovered`}/case ${caseIndex} ` +
        `(${JSON.stringify(cases[caseIndex])}): ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('TableRow: standalone and inherited stripe, hover, and divider captures match the pinned Neutral source replay');
});
