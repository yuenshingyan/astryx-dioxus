import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8150'});
  await waitFor(`document.querySelector('#nav-icon-restyled')?.dataset.mounts === '1'`);
  const namedRows = '#nav-icon-basic, #nav-icon-showcase';
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${namedRows}'),
    row => row.previousElementSibling?.textContent.trim())`), ['NavIcon — Basic', 'NavIcon']);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('${namedRows}'), row =>
    Array.from(row.children, mark => mark.querySelector('svg path')?.getAttribute('d')))`), [
    ['m21 21-4.34-4.34', 'M8 2v3'],
    ['m21 21-4.34-4.34', 'M8 2v3', 'M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.106-3.105c.32-.322.863-.22.983.218a6 6 0 0 1-8.259 7.057l-7.91 7.91a1 1 0 0 1-2.999-3l7.91-7.91a6 6 0 0 1 7.057-8.259c.438.12.54.662.219.984z'],
  ]);
  for (const value of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value}]});
    const results = await evaluate(`(() => {
      const section = document.getElementById('nav-icon-examples');
      const probe = document.createElement('span');
      probe.style.cssText = 'background-color:var(--color-accent);color:var(--color-on-accent)';
      section.append(probe);
      const expected = getComputedStyle(probe);
      const rows = [...section.querySelectorAll('${namedRows}')];
      const marks = rows.flatMap(row => [...row.children]);
      const samples = marks.map(mark => {
        const style = getComputedStyle(mark);
        const box = mark.getBoundingClientRect();
        const glyph = mark.querySelector('svg');
        const rect = glyph.getBoundingClientRect();
        return [mark.tagName, mark.className, box.width, box.height, style.borderRadius, style.flexShrink,
          style.backgroundColor === expected.backgroundColor, getComputedStyle(glyph).stroke === expected.color,
          rect.width, rect.height, glyph.getAttribute('stroke-width'),
          glyph.closest('.astryx-icon')?.getAttribute('aria-hidden'),
          Math.abs(rect.left + rect.width / 2 - box.left - box.width / 2) < 0.02,
          Math.abs(rect.top + rect.height / 2 - box.top - box.height / 2) < 0.02,
          mark.tabIndex, mark.getAttribute('role'), mark.getAttribute('aria-hidden')];
      });
      probe.remove();
      return [samples, rows.map(row => {
        const bounds = [...row.children].map(mark => mark.getBoundingClientRect());
        return [getComputedStyle(row).alignItems, ...bounds.slice(1).map((box, i) => box.left - bounds[i].right)];
      })];
    })()`);
    const sample = ['SPAN', 'astryx-nav-icon', 32, 32, '50%', '0', true, true, 20, 20, '2', 'true', true, true, -1, null, null];
    assert.deepEqual(results, [Array.from({length: 5}, () => sample), [['center', 16], ['center', 16, 16]]]);
  }
  assert.deepEqual(await evaluate(`(() => {
    const mark = document.getElementById('nav-icon-restyled');
    const style = getComputedStyle(mark);
    const workspace = document.getElementById('nav-icon-workspace');
    const home = document.getElementById('nav-icon-home');
    return [mark.tagName, mark.className, mark.dataset.mounts, style.width, style.height, style.borderRadius,
      mark.tabIndex, mark.getAttribute('aria-current'), workspace.tagName, workspace.getAttribute('aria-current'),
      home.tagName, home.getAttribute('aria-label'), getComputedStyle(workspace).paddingInlineStart,
      getComputedStyle(home).paddingInlineStart];
  })()`), ['SPAN', 'astryx-nav-icon custom-mark raw-mark', '1', '44px', '40px', '25%', -1,
    null, 'A', 'page', 'A', null, '0px', '0px']);
  for (const id of ['nav-icon-workspace', 'nav-icon-home']) {
    const hostMarks = await evaluate(`Array.from(document.querySelectorAll('#${id} .astryx-nav-icon'), mark => {
      const glyph = mark.querySelector('.astryx-icon svg');
      const box = glyph.getBoundingClientRect();
      const markBox = mark.getBoundingClientRect();
      return [mark.tagName, mark.closest('a')?.id, mark.hasAttribute('role'), mark.hasAttribute('tabindex'),
        !!mark.querySelector('button, a, [role="button"], [tabindex]'), box.width, box.height,
        Math.abs(box.left + box.width / 2 - markBox.left - markBox.width / 2) < 0.02,
        Math.abs(box.top + box.height / 2 - markBox.top - markBox.height / 2) < 0.02];
    })`);
    assert.deepEqual(hostMarks, [['SPAN', id, false, false, false, 20, 20, true, true]], id);
  }

  const {root} = await send('DOM.getDocument');
  for (const [selector, role, name] of [
    ['#nav-icon-workspace', 'link', 'Workspace'],
    ['#nav-icon-home', 'link', 'Workspace home'],
  ]) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {node: {backendNodeId}} = await send('DOM.describeNode', {nodeId});
    const {nodes} = await send('Accessibility.getPartialAXTree', {backendNodeId, fetchRelatives: false});
    assert.ok(nodes.some(node => node.backendDOMNodeId === backendNodeId && !node.ignored &&
      node.role?.value === role && node.name?.value === name), selector);
  }

  async function press(key, windowsVirtualKeyCode) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode,
      text: key === 'Enter' ? '\r' : undefined});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode});
  }
  // tabIndex === -1 alone cannot distinguish a plain span from an explicit tabindex="-1".
  const focusAfterMarkFocus = await evaluate(`(() => {
    const workspace = document.getElementById('nav-icon-workspace');
    return [...document.querySelectorAll('#nav-icon-examples .astryx-nav-icon')].map(mark => {
      workspace.focus();
      mark.focus();
      return document.activeElement?.id;
    });
  })()`);
  assert.deepEqual(focusAfterMarkFocus, Array(7).fill('nav-icon-workspace'));
  await press('Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'nav-icon-home');
  await press('Enter', 13);
  await waitFor(`location.hash === '#nav-icon-example-destination'`);
  assert.deepEqual(exceptions, []);
  console.log('NavIcon: named rows, light/dark paint and geometry, root mount/restyle, and heading AX/keyboard behavior passed');
});
