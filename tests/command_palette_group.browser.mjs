import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL must identify the compiled showcase');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL});
  const basicMessages = {
    home: 'Demo: Home would open here',
    dashboard: 'Demo: the dashboard would open here',
    'new-file': 'Demo: a new file would be created here',
    'save-all': 'Demo: all files would be saved here',
  };
  const checkBasicToast = async value => {
    const body = `Array.from(document.querySelectorAll('[aria-label="Command palette example notifications"] .astryx-hosted-toast__body')).find(n => n.textContent === ${JSON.stringify(basicMessages[value])})`;
    await waitFor(`${body}?.checkVisibility({opacityProperty:true,visibilityProperty:true})`);
    assert.equal(await evaluate(`${body}.closest('[role=region]').getAttribute('aria-label')`), 'Command palette example notifications');
    // Keep the real queue clear between cases; do not override its source timing.
    await evaluate(`${body}.closest('.astryx-toast-viewport__row').querySelector('button[aria-label="Dismiss"]').click()`);
    await waitFor(`!(${body})`);
  };
  const groupSelector = ':is(#command-palette-group-basic, #command-palette-group-composed) > [role=listbox] > [role=group]';
  const groups = `document.querySelectorAll(${JSON.stringify(groupSelector)})`;
  await waitFor(`${groups}.length === 5`);
  assert.deepEqual(await evaluate(`Array.from(${groups}, group => [getComputedStyle(group).flexDirection,
    getComputedStyle(group).rowGap, group.firstElementChild.getAttribute('aria-hidden'), group.parentElement.getAttribute('role')])`),
    Array.from({length: 5}, () => ['column', '2px', 'true', 'listbox']));
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll(
    '#command-palette-group-examples > h2, #command-palette-group-basic > h3, #command-palette-group-composed > h3'
  ), heading => heading.textContent)`), ['CommandPaletteGroup', 'CommandPaletteGroup — Basic', 'Composed groups']);

  // Other showcase sections have groups with the same names and commands.
  const {root} = await send('DOM.getDocument');
  const {nodeIds} = await send('DOM.querySelectorAll', {nodeId: root.nodeId, selector: groupSelector});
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
  assert.equal(nodeIds.length, expectedGroups.length, 'number of scoped groups');
  for (const [index, [heading, labels]] of expectedGroups.entries()) {
    const {node: {backendNodeId}} = await send('DOM.describeNode', {nodeId: nodeIds[index]});
    const group = nodes.find(node => node.backendDOMNodeId === backendNodeId);
    assert.deepEqual([group?.ignored, group?.role?.value, group?.name?.value],
      [false, 'group', heading], `accessible group: ${heading}`);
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
      if (example === 'basic') await checkBasicToast(value);
    }
  }
  // Programmatic activation above is distinct from trusted browser pointer delivery.
  await send('Page.bringToFront');
  for (const [example, output, value] of [
    ['basic', 'command-palette-group-selection', 'dashboard'],
    ['composed', 'command-palette-group-composed-selection', 'settings'],
  ]) {
    const selector = `#command-palette-group-${example} [data-value="${value}"]`;
    const point = await evaluate(`(async () => {
      const option = document.querySelector(${JSON.stringify(selector)});
      option.scrollIntoView({block: 'center', behavior: 'instant'});
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const rect = option.getBoundingClientRect();
      return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
    await waitFor(`document.getElementById('${output}').textContent === '${value}'`);
    assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll(
      '#command-palette-group-${example} [role=option]'), option => option.getAttribute('aria-selected'))`),
      Array.from({length: example === 'basic' ? 4 : 6}, () => 'false'));
    if (example === 'basic') await checkBasicToast(value);
  }
  const data = `document.getElementById('command-palette-group-data')`;
  await waitFor(`${data}?.querySelectorAll('[role=option]').length === 6`);
  assert.deepEqual(await evaluate(`Array.from(${data}.querySelectorAll('[role=group]'), group => [
    group.getAttribute('aria-label'), Array.from(group.querySelectorAll('[role=option]'), n => [n.dataset.value,n.textContent.trim()])])`), [
    ['Recent Files', [['index','index.tsx'],['app','App.tsx']]],
    ['Commands', [['settings','Open Settings'],['terminal','Toggle Terminal']]],
    ['Preferences', [['theme','Color Theme'],['font','Font Size']]],
  ]);
  assert.equal(await evaluate(`${data}.querySelector('input[role=combobox]').hasAttribute('aria-activedescendant')`), false);
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteGroup: scoped labelled options, layout, all programmatic activations and trusted pointer delivery without persistent selection passed');
});
