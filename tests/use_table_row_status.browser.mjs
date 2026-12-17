import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {withTarget} from './card_metrics.mjs';

export async function checkRowStatus({send, evaluate, waitFor, exceptions}) {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 900, deviceScaleFactor: 1, mobile: false});
  const jobs = `document.getElementById('table-row-status-jobs')`;
  const custom = `document.getElementById('table-row-status-custom-paint')`;
  await waitFor(`${jobs}?.tBodies[0]?.rows.length === 6 && ${custom}?.tBodies[0]?.rows.length === 3`);

  assert.deepEqual(await evaluate(`(() => {
    const table = ${jobs};
    const header = table.tHead.rows[0].cells[0];
    const rows = [...table.tBodies[0].rows];
    for (const [name, value] of Object.entries({error: 'rgb(21, 22, 23)', success: 'rgb(31, 32, 33)', warning: 'rgb(41, 42, 43)'})) {
      table.style.setProperty('--color-icon-' + name, value);
    }
    const status = index => rows[index].cells[0].querySelector('[role=img]');
    const glyphs = [0, 2, 5].map(index => status(index).querySelector('svg path').getAttribute('d'));
    const hiddenLabel = getComputedStyle(header.firstElementChild);
    return {
      header: [header.scope, header.textContent.trim(), hiddenLabel.position, hiddenLabel.clip],
      columnWidth: [header, ...rows.map(row => row.cells[0])].every(cell => Math.abs(cell.getBoundingClientRect().width - 28) < 1),
      jobs: rows.map(row => row.cells[1].textContent.trim()),
      owners: rows.map(row => row.cells[2].textContent.trim()),
      states: rows.map(row => row.cells[3].textContent.trim()),
      statuses: rows.map((_, index) => status(index).getAttribute('aria-label')),
      distinctSemanticGlyphs: new Set(glyphs).size,
      semanticAndCustomColors: [0, 1, 2, 5].map(index => getComputedStyle(status(index).querySelector('svg')).color),
      hasClock: !!status(1).querySelector('svg circle'),
    };
  })()`), {
    header: ['col', 'Row status', 'absolute', 'rect(0px, 0px, 0px, 0px)'],
    columnWidth: true,
    jobs: ['build-core', 'lint', 'unit-tests', 'docsite-deploy', 'smoke-test', 'snapshot-review'],
    owners: ['Ava', 'Liam', 'Zoe', 'Max', 'Mia', 'Noah'],
    states: ['failed', 'running', 'succeeded', 'queued', 'succeeded', 'needsAttention'],
    statuses: ['Failed', 'Running', 'Succeeded', 'Queued', 'Succeeded', 'Needs attention'],
    distinctSemanticGlyphs: 3,
    semanticAndCustomColors: ['rgb(21, 22, 23)', 'rgb(41, 42, 43)', 'rgb(31, 32, 33)', 'rgb(41, 42, 43)'],
    hasClock: true,
  });

  assert.deepEqual(await evaluate(`(() => {
    const table = ${custom};
    table.style.setProperty('--color-icon-orange', 'rgb(51, 52, 53)');
    const [reviewed, waiting, draft] = table.tBodies[0].rows;
    const dot = waiting.cells[0].querySelector('[role=img]').firstElementChild;
    const dimensions = dot.getBoundingClientRect();
    return {
      rawIconPaint: getComputedStyle(reviewed.cells[0].querySelector('svg')).color,
      warningDot: [dimensions.width, dimensions.height, getComputedStyle(dot).backgroundColor, !waiting.cells[0].querySelector('svg')],
      emptyCell: [draft.cells.length, draft.cells[0].children.length, draft.cells[0].textContent.trim()],
    };
  })()`), {
    rawIconPaint: 'rgb(98, 43, 129)',
    warningDot: [8, 8, 'rgb(51, 52, 53)', true],
    emptyCell: [2, 0, ''],
  });

  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const jobsAX = nodes.find(node => !node.ignored && node.role?.value === 'table' && node.name?.value === 'Jobs');
  assert.ok(jobsAX, 'Jobs table is in the accessibility tree');
  const descendants = node => (node?.childIds ?? []).flatMap(id => [byId.get(id), ...descendants(byId.get(id))]).filter(Boolean);
  const jobsNodes = descendants(jobsAX);
  assert.ok(jobsNodes.some(node => !node.ignored && node.role?.value === 'columnheader' && node.name?.value === 'Row status'));
  const failed = jobsNodes.filter(node => !node.ignored && node.role?.value === 'image' && node.name?.value === 'Failed');
  assert.equal(failed.length, 1);
  assert.equal(failed[0].description?.value ?? '', '');

  const cell = `${jobs}.tBodies[0].rows[0].cells[0]`;
  const target = `${cell}.querySelector('[role=img]')`;
  const tip = `${cell}.querySelector('[role=tooltip]')`;
  assert.equal(await evaluate(`${tip}.matches(':popover-open')`), false);
  // The mounted Tooltip wires its anchor asynchronously.
  await waitFor(`${target}.parentElement.hasAttribute('aria-describedby')`);
  await evaluate(`${target}.scrollIntoView({block: 'center', behavior: 'instant'})`);
  const point = await evaluate(`(() => {
    const {x, y, width, height} = ${target}.getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  await waitFor(`${tip}.matches(':popover-open')`);
  assert.equal(await evaluate(`${tip}.textContent.trim()`), 'Failed');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  await waitFor(`!${tip}.matches(':popover-open')`);
  assert.deepEqual(exceptions, []);
  console.log('useTableRowStatus: unchanged template/paint/geometry/AX/hover assertion union passed');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL is required');
  await withTarget(async target => {
    await target.send('Page.navigate', {url: process.env.SHOWCASE_URL});
    await checkRowStatus(target);
  });
}
