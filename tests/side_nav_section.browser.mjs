import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8151'});
  await waitFor(`!!document.getElementById('side-nav-section-probe')`);
  const assertHeaderAccessibility = async () => {
    const {nodes} = await send('Accessibility.getFullAXTree');
    for (const [role, name] of [['group', 'Workspace'], ['StaticText', 'Workspace'], ['StaticText', 'Production']]) {
      assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name),
        `Missing ${role} named ${name} in the accessibility tree`);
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
