import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8124'});
  await waitFor('document.getElementById("layout-header-contract")?.dataset.rootMounted === "true"');

  for (const [id, actions, extraSlots] of [
    ['layout-header-showcase', ['Export', 'New Item'], 1],
    ['layout-header-actions', ['New Item'], 0],
  ]) {
    const observed = await evaluate(`(() => {
      const header = document.getElementById(${JSON.stringify(id)});
      const inner = header.parentElement;
      const middle = header.nextElementSibling;
      const port = middle.querySelector(':scope > .astryx-layout__content-slot > .astryx-layout-content');
      const panel = middle.querySelector(':scope > .astryx-layout-panel');
      const footer = middle.nextElementSibling;
      const y = node => node.getBoundingClientRect().top;
      const start = y(header);
      const content = port.firstElementChild;
      const hasMutedSlots = [content, panel?.firstElementChild, footer?.firstElementChild?.firstElementChild]
        .filter(Boolean).every(node => node.dataset.variant === 'muted');
      // The templates contain empty cards. Add transient overflow to exercise the real scrollport.
      const overflow = document.createElement('div');
      overflow.style.height = '480px';
      port.append(overflow);
      const contentStart = y(content);
      port.scrollTop = 30;
      const isPinned = y(header) === start && port.scrollTop > 0 && y(content) < contentStart;
      overflow.remove();
      return {
        data: [header.dataset.divider, header.getAttribute('role'), header.querySelector('h4')?.textContent,
          [...header.querySelectorAll('button')].map(button => button.textContent.trim())],
        slots: [Number(!!panel), Number(footer?.matches('.astryx-layout-footer') ?? false)],
        panelWidth: panel ? getComputedStyle(panel).width : null,
        width: inner.getBoundingClientRect().width, hasMutedSlots, isPinned,
      };
    })()`);
    assert.deepEqual(observed.data, ['true', null, 'Dashboard', actions], id);
    assert.deepEqual(observed.slots, [extraSlots, extraSlots], id);
    assert.equal(observed.panelWidth, extraSlots ? '140px' : null, id);
    assert.equal(observed.width, 400, id);
    assert.ok(observed.hasMutedSlots && observed.isPinned, id);
  }

  for (const [id, index, message] of [
    ['layout-header-showcase', 0, 'Demo: an export would start here'],
    ['layout-header-showcase', 1, 'Demo: a new item form would open here'],
    ['layout-header-actions', 0, 'Demo: a new item form would open here'],
  ]) {
    const trigger = `document.querySelectorAll('#${id} button')[${index}]`;
    const viewport = '#layout-header-examples .astryx-demo-toast-viewport';
    const key = async (key, code) => {
      for (const type of ['keyDown', 'keyUp']) {
        await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode: code,
          ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {})});
      }
    };
    await evaluate(`${trigger}.focus()`);
    await key('Enter', 13);
    await waitFor(`document.querySelector('${viewport}:popover-open .astryx-demo-toast-body')?.textContent === ${JSON.stringify(message)}`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`));
    await key('F6', 117);
    assert.ok(await evaluate(`document.activeElement.matches('${viewport} button[aria-label="Dismiss notification"]')`));
    await key('Enter', 13);
    await waitFor(`!document.querySelector('${viewport}:popover-open')`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`));
  }

  await send('Accessibility.enable');
  const {root} = await send('DOM.getDocument');
  async function ax(selector) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return [node.role?.value, node.name?.value];
  }
  assert.deepEqual(await ax('#layout-header-contract'), ['region', 'Workspace tools']);
  const [defaultRole, defaultName] = await ax('#layout-header-actions');
  assert.notEqual(defaultRole, 'banner');
  assert.notEqual(defaultRole, 'region');
  assert.ok(!defaultName);
  await evaluate('document.getElementById("layout-header-docked").click()');
  await waitFor('document.getElementById("layout-header-contract").dataset.clicks === "1"');

  const geometry = await evaluate(`(() => {
    const get = name => document.getElementById('layout-header-' + name);
    const edges = ['inline-start', 'inline-end', 'block-start', 'block-end'];
    const measure = name => {
      const header = get(name);
      const inner = header.firstElementChild;
      const css = getComputedStyle(inner);
      const child = inner.lastElementChild?.getBoundingClientRect();
      const box = header.getBoundingClientRect();
      const content = inner.getBoundingClientRect();
      const layer = getComputedStyle(header);
      const probe = document.createElement('span');
      probe.style.cssText = 'position:absolute;visibility:hidden;color:var(--color-border)';
      // Resolve rem and calc values without changing which child is at the edge.
      inner.prepend(probe);
      const resolve = property => {
        probe.style.width = 'var(' + property + ')';
        return parseFloat(getComputedStyle(probe).width);
      };
      const result = {
        applied: edges.map(edge => parseFloat(css.getPropertyValue('padding-' + edge))),
        published: edges.map(edge => resolve('--container-padding-' + edge)),
        bleedEnd: resolve('--_container-bleed-block-end'),
        border: [layer.borderBlockEndWidth, layer.borderBlockEndStyle,
          layer.borderBlockEndColor === getComputedStyle(probe).color],
        line: header.getAttribute('data-divider'),
        width: content.width, gutters: [content.left - box.left, box.right - content.right],
        gapAtBorder: child ? box.bottom - child.bottom - parseFloat(layer.borderBlockEndWidth) : null,
        shrink: layer.flexShrink,
      };
      probe.remove();
      return result;
    };
    return {
      cases: Object.fromEntries(['contract', 'nested', 'layer', 'edge-zero', 'full-bleed'].map(name => [name, measure(name)])),
      inheritedHeight: getComputedStyle(get('height-keyword')).height,
      rem: parseFloat(getComputedStyle(document.documentElement).fontSize),
    };
  })()`);
  const {cases, rem} = geometry;
  for (const [id, insets, hasDivider] of [
    ['contract', [0.5, 0.5, 0.5, 1.5], true],
    ['nested', [1.5, 1.5, 1.5, 1.5], true],
    ['layer', [0.5, 0.5, 0.5, 1.5], false],
    ['edge-zero', [0.75, 0.75, 0.75, 0], true],
    ['full-bleed', [0, 0, 0, 0], false],
  ]) {
    const item = cases[id];
    assert.deepEqual(item.applied, insets.map(factor => factor * rem), id);
    assert.deepEqual(item.published, item.applied, id);
    assert.equal(item.line, hasDivider ? 'true' : null, id);
    assert.equal(item.shrink, '0', id);
    if (hasDivider) assert.deepEqual(item.border, ['1px', 'solid', true], id);
    else assert.equal(item.border[0], '0px', id);
  }
  assert.equal(cases.contract.width, 240);
  assert.deepEqual(cases.contract.gutters, [80, 80]);
  assert.equal(cases.contract.bleedEnd, 1.5 * rem);
  assert.equal(cases['edge-zero'].bleedEnd, 0);
  assert.equal(cases['edge-zero'].gapAtBorder, 0);
  assert.equal(geometry.inheritedHeight, '72px');

  const padding = id => evaluate(`parseFloat(getComputedStyle(document.getElementById('layout-header-${id}')).paddingBlockStart)`);
  assert.equal(await padding('neighbor'), 1.5 * rem);
  await evaluate('document.getElementById("layout-header-toggle").click()');
  await waitFor('!document.getElementById("layout-header-contract").hasAttribute("data-divider")');
  assert.equal(await padding('neighbor'), 0);
  assert.equal(await padding('nested-neighbor'), 1.5 * rem);
  assert.equal(await evaluate(`(() => {
    const edge = document.getElementById('layout-header-edge-zero');
    edge.style.writingMode = 'vertical-rl';
    return getComputedStyle(edge).borderLeftWidth;
  })()`), '1px');
  assert.deepEqual(exceptions, []);
  console.log('LayoutHeader: named slots, pinned scroll, native actions and AX, insets, height, divider and docking passed');
});
