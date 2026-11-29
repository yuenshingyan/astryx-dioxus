import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8163'});
  const groups = `document.querySelectorAll(':is(#command-palette-group-basic, #command-palette-group-composed) .astryx-command-palette-group')`;
  await waitFor(`${groups}.length === 5`);
  assert.deepEqual(await evaluate(`Array.from(${groups}, group => [getComputedStyle(group).flexDirection,
    getComputedStyle(group).rowGap, group.firstElementChild.getAttribute('aria-hidden'), group.parentElement.getAttribute('role')])`),
    Array.from({length: 5}, () => ['column', '2px', 'true', 'listbox']));
  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const descendants = node => (node.childIds ?? []).flatMap(id => {
    const child = byId.get(id);
    return child ? [child, ...descendants(child)] : [];
  });
  const expectedGroups = [
    ['Navigation', ['Go to Home', 'Go to Dashboard']],
    ['Actions', ['New File', 'Save All']],
    ['Recent Files', ['index.tsx', 'App.tsx']],
    ['Commands', ['Open Settings', 'Toggle Terminal']],
    ['Preferences', ['Color Theme', 'Font Size']],
  ];
  for (const [heading, labels] of expectedGroups) {
    const group = nodes.find(node => !node.ignored && node.role?.value === 'group' && node.name?.value === heading
      && descendants(node).some(child => child.role?.value === 'option' && child.name?.value === labels[0]));
    assert.ok(group, `missing accessible group: ${heading}`);
    const children = descendants(group).filter(node => !node.ignored);
    assert.ok(!children.some(node => node.role?.value === 'StaticText' && node.name?.value === heading),
      `group heading repeated in its accessibility subtree: ${heading}`);
    assert.deepEqual(children.filter(node => node.role?.value === 'option').map(node => node.name?.value), labels);
  }
  for (const [example, output, value] of [
    ['basic', 'command-palette-group-selection', 'home'],
    ['composed', 'command-palette-group-composed-selection', 'font'],
  ]) {
    const option = `document.querySelector('#command-palette-group-${example} [data-value="${value}"]')`;
    await evaluate(`${option}.click()`);
    await waitFor(`document.getElementById('${output}').textContent === '${value}'`);
    assert.equal(await evaluate(`${option}.getAttribute('aria-selected')`), 'false');
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteGroup: labelled options, layout, and pointer activation without persistent selection passed');
});
