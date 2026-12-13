import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8151'});
  await waitFor(`!!document.getElementById('side-nav-section-probe')`);
  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#side-nav-section-probe'});
  const {node: {backendNodeId}} = await send('DOM.describeNode', {nodeId});
  const assertHeaderAccessibility = async () => {
    const {nodes} = await send('Accessibility.getFullAXTree');
    const group = nodes.find(node => node.backendDOMNodeId === backendNodeId && !node.ignored);
    assert.equal(group?.role?.value, 'group', 'probe is a non-ignored accessibility group');
    assert.equal(group.name?.value, 'Workspace', 'the title names the probe group');
    const byId = new Map(nodes.map(node => [node.nodeId, node]));
    const descendants = node => (node?.childIds ?? []).flatMap(id => [byId.get(id), ...descendants(byId.get(id))]);
    const groupNodes = descendants(group);
    for (const [role, name] of [['StaticText', 'Workspace'], ['StaticText', 'Production'], ['link', 'Projects'], ['link', 'Reports']]) {
      assert.ok(groupNodes.some(node => node && !node.ignored && node.role?.value === role && node.name?.value === name),
        `Missing ${role} named ${name} in the probe accessibility subtree`);
    }
  };
  await assertHeaderAccessibility();
  assert.deepEqual(await evaluate(`(() => {
    const group = document.getElementById('side-nav-section-probe');
    const header = group.firstElementChild;
    const [title, end] = header.children;
    const [first, second] = group.lastElementChild.children;
    window.sectionLinks = [first, second];
    window.sectionName = group.getAttribute('aria-labelledby');
    return [getComputedStyle(header).clip,
      header.getBoundingClientRect().height > 1,
      end.getBoundingClientRect().right < title.getBoundingClientRect().left,
      second.getBoundingClientRect().top - first.getBoundingClientRect().bottom,
      document.querySelectorAll('#side-nav-section-examples nav [role=group]').length,
      new Set([...document.querySelectorAll('#side-nav-section-examples [role=group]')].map(node => node.getAttribute('aria-labelledby'))).size];
  })()`), ['auto', true, true, 2, 4, 5]);
  const toggle = `document.getElementById('side-nav-section-toggle').click()`;
  const headerStyle = `getComputedStyle(document.getElementById('side-nav-section-probe').firstElementChild)`;
  const assertRetainedGroup = async () => {
    assert.equal(await evaluate(`(() => {
      const group = document.getElementById('side-nav-section-probe');
      const links = [...group.querySelectorAll('a')];
      return group.getAttribute('aria-labelledby') === window.sectionName &&
        group.firstElementChild.contains(document.getElementById(window.sectionName)) &&
        links.length === 2 && links.every((link, index) => link === window.sectionLinks[index]);
    })()`), true);
    await assertHeaderAccessibility();
  };
  await evaluate(toggle);
  await waitFor(`${headerStyle}.clip === 'rect(0px, 0px, 0px, 0px)'`);
  assert.equal(await evaluate(`${headerStyle}.position`), 'absolute');
  await assertRetainedGroup();
  await evaluate(toggle);
  await waitFor(`${headerStyle}.clip === 'auto'`);
  await assertRetainedGroup();
  assert.deepEqual(exceptions, []);
  console.log('SideNavSection: visibility round trip preserves the accessible header and item identity; RTL slot placement and spacing passed');
});
