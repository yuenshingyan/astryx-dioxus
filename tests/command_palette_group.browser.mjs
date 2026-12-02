import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8163'});
  const groups = `document.querySelectorAll(':is(#command-palette-group-basic, #command-palette-group-composed) > [role=listbox] > [role=group]')`;
  await waitFor(`${groups}.length === 5`);
  assert.deepEqual(await evaluate(`Array.from(${groups}, group => [getComputedStyle(group).flexDirection,
    getComputedStyle(group).rowGap, group.firstElementChild.getAttribute('aria-hidden'), group.parentElement.getAttribute('role')])`),
    Array.from({length: 5}, () => ['column', '2px', 'true', 'listbox']));
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll(
    '#command-palette-group-examples > h2, #command-palette-group-basic > h3, #command-palette-group-composed > h3'
  ), heading => heading.textContent)`), ['CommandPaletteGroup', 'CommandPaletteGroup — Basic', 'Composed groups']);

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
  for (const [example, output, expected] of [
    ['basic', 'command-palette-group-selection', [
      ['Navigation', ['home', 'dashboard']], ['Actions', ['new-file', 'save-all']],
    ]],
    ['composed', 'command-palette-group-composed-selection', [
      ['Recent Files', ['index', 'app']], ['Commands', ['settings', 'terminal']], ['Preferences', ['theme', 'font']],
    ]],
  ]) {
    const section = `document.getElementById('command-palette-group-${example}')`;
    const options = `${section}.querySelectorAll('[role=option]')`;
    assert.deepEqual(await evaluate(`Array.from(${section}.querySelectorAll(':scope > [role=listbox] > [role=group]'),
      group => [group.firstElementChild.textContent, Array.from(group.querySelectorAll(':scope > [role=option]'),
        option => option.dataset.value)])`), expected, `${example}: ordered direct group and item composition`);
    const values = expected.flatMap(([, items]) => items);
    for (const [index, value] of values.entries()) {
      await evaluate(`${options}[${index}].click()`);
      await waitFor(`document.getElementById('${output}').textContent === '${value}'`);
      assert.deepEqual(await evaluate(`Array.from(${options}, option => option.getAttribute('aria-selected'))`),
        values.map(() => 'false'), `${example}: activation of ${value} does not select any option`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteGroup: labelled options, layout, and click activation without persistent selection passed');
});
