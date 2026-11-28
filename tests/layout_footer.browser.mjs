import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8125'});
  await waitFor('!!document.getElementById("layout-footer-actions")');
  assert.deepEqual(await evaluate(`['showcase','actions'].map(id => {
    const footer = document.getElementById('layout-footer-' + id);
    return [footer.dataset.divider, footer.getAttribute('role'),
      [...footer.querySelectorAll('button')].map(button => button.textContent.trim())];
  })`), [['true',null,['Cancel','Save']], ['true',null,['Cancel','Save']]]);
  const slots = await evaluate(`['showcase','actions'].map(id => {
    const footer = document.getElementById('layout-footer-' + id);
    const middle = footer.previousElementSibling;
    const layout = footer.closest('.astryx-layout');
    const footerBox = footer.getBoundingClientRect();
    const innerStyle = getComputedStyle(footer.firstElementChild);
    const button = footer.querySelector('button:last-child').getBoundingClientRect();
    const sidebar = middle.querySelector('.astryx-layout-panel--start');
    return [footer.parentElement.matches('.astryx-layout__inner'),
      middle.matches('.astryx-layout__middle'),
      sidebar?.getBoundingClientRect().width ?? null,
      !!middle.querySelector('.astryx-layout-content--scrollable'),
      layout.dataset.height,
      Math.abs(layout.getBoundingClientRect().bottom - footerBox.bottom) < 1,
      Math.abs(footerBox.right - button.right - parseFloat(innerStyle.paddingInlineEnd)) < 1];
  })`);
  assert.deepEqual(slots, [[true,true,140,true,'fill',true,true], [true,true,null,true,'fill',true,true]]);

  const viewport = '#layout-footer-examples .astryx-demo-toast-viewport';
  const stackViewport = '#stack-examples .astryx-demo-toast-viewport';
  await evaluate(`document.querySelector('#st-alignment button').click();
    document.querySelector('#layout-footer-actions button').click()`);
  await waitFor(`['${viewport}', '${stackViewport}'].every(selector =>
    document.querySelector(selector + ':popover-open .astryx-demo-toast-row'))`);
  assert.equal(await evaluate(`(() => {
    const ids = [...document.querySelectorAll('.astryx-demo-toast-row')].map(row => row.id);
    return new Set(ids).size;
  })()`), 2);
  for (const selector of [stackViewport, viewport]) {
    await evaluate(`document.querySelector('${selector} button').click()`);
    await waitFor(`!document.querySelector('${selector}:popover-open')`);
  }

  const key = async (name, vk) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: name, code: name, windowsVirtualKeyCode: vk,
        ...(type === 'keyDown' && name === 'Enter' ? {text: '\r'} : {})});
    }
  };
  for (const pattern of ['showcase', 'actions']) {
    const buttons = `#layout-footer-${pattern} button`;
    for (const [index, message] of ['Demo: your changes would be discarded here', 'Demo: your changes would be saved here'].entries()) {
      await evaluate(`document.querySelectorAll('${buttons}')[${index}].focus()`);
      await key('Enter', 13);
      await waitFor(`document.querySelector('${viewport}:popover-open .astryx-demo-toast-body')?.textContent === ${JSON.stringify(message)}`);
      assert.equal(await evaluate(`document.activeElement === document.querySelectorAll('${buttons}')[${index}]`), true);
      await key('F6', 117);
      assert.equal(await evaluate(`document.activeElement.matches('${viewport} button[aria-label="Dismiss notification"]')`), true);
      await key('Enter', 13);
      await waitFor(`!document.querySelector('${viewport}:popover-open')`);
      assert.equal(await evaluate(`document.activeElement === document.querySelectorAll('${buttons}')[${index}]`), true);
    }
  }

  // The Card publishes its 24px token minus its 1px border as the interior inset.
  assert.deepEqual(await evaluate(`(() => {
    const band = document.getElementById('layout-footer-probe-band');
    const scroll = document.getElementById('layout-footer-probe-scroll');
    const inner = band.firstElementChild;
    const rect = band.getBoundingClientRect();
    const capped = inner.getBoundingClientRect();
    const css = getComputedStyle(inner);
    const edges = ['inline-start','inline-end','block-start','block-end'];
    scroll.scrollTop = 32;
    return [rect.height, scroll.scrollTop, band.getBoundingClientRect().top === rect.top,
      capped.width, Math.abs((capped.left - rect.left) - (rect.right - capped.right)) < 1,
      edges.map(edge => parseFloat(css.getPropertyValue('padding-' + edge))),
      Number.parseFloat(getComputedStyle(scroll).paddingBlockEnd)];
  })()`), [72,32,true,240,true,[8,8,23,8],23]);
  await evaluate(`document.querySelector('#layout-footer-probe-band button').click()`);
  await waitFor(`!document.getElementById('layout-footer-probe-band').hasAttribute('data-divider')`);
  await waitFor(`document.getElementById('layout-footer-probe-events').dataset.mountedHeight === '72'`);
  assert.deepEqual(await evaluate(`(() => {
    const end = id => getComputedStyle(document.getElementById('layout-footer-probe-' + id)).paddingBlockEnd;
    return [end('scroll'), end('nested'), document.getElementById('layout-footer-probe-events').dataset.clicks];
  })()`), ['0px','23px','1']);

  const {root} = await send('DOM.getDocument');
  const ax = async selector => {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return nodes[0];
  };
  const named = await ax('#layout-footer-probe-band');
  assert.equal(named.role?.value, 'region');
  assert.equal(named.name?.value, 'Footer contract controls');
  const ordinary = await ax('#layout-footer-actions');
  assert.ok(ordinary.ignored || ordinary.role?.value === 'generic', JSON.stringify(ordinary));
  assert.equal(ordinary.name?.value ?? '', '');
  const geometry = await evaluate(`(() => {
    const footer = document.getElementById('layout-footer-showcase');
    const inner = footer.firstElementChild;
    const band = footer.getBoundingClientRect();
    const cap = Math.floor(band.width / 2);
    footer.style.setProperty('--layout-content-width', cap + 'px');
    const box = inner.getBoundingClientRect();
    const isCentered = Math.abs((box.left - band.left) - (band.right - box.right)) < 1;
    const isCapped = Math.abs(box.width - cap) < 1 && cap < band.width;
    footer.style.cssText = 'writing-mode:vertical-rl;direction:rtl;--layout-content-width:300px;--layout-padding-own-outer-x:20px;--layout-padding-own-outer-y:16px;--layout-padding-outer-x:8px;--layout-padding-outer-y:12px;--layout-padding-inner-y:4px';
    const probe = document.createElement('span');
    probe.setAttribute('data-container-corner', '');
    probe.style.color = 'var(--color-border)';
    inner.append(probe);
    const measure = () => {
      const css = getComputedStyle(inner);
      const edges = ['inline-start','inline-end','block-start','block-end'];
      return [edges.map(edge => css.getPropertyValue('padding-' + edge)),
        edges.map(edge => css.getPropertyValue('--container-padding-' + edge).trim()),
        css.getPropertyValue('--_container-bleed-block-end').trim()];
    };
    const inherited = measure();
    footer.style.removeProperty('--layout-padding-own-outer-x');
    footer.style.removeProperty('--layout-padding-own-outer-y');
    const fallback = measure();
    inner.style.setProperty('--_layout-footer-padding', '6px');
    const explicit = measure();
    inner.style.setProperty('--_layout-footer-padding', '0px');
    const outer = getComputedStyle(footer);
    return {isCentered, isCapped, inherited, fallback, explicit, zero: measure(), maxWidth: getComputedStyle(inner).maxWidth,
      divider: [outer.borderRightWidth, outer.borderRightStyle, outer.borderLeftWidth,
        outer.borderRightColor === getComputedStyle(probe).color], shrink: outer.flexShrink};
  })()`);
  const insets = (inline, start, end) => [[inline,inline,start,end], [inline,inline,start,end], end];
  assert.deepEqual(geometry, {
    isCentered: true, isCapped: true,
    inherited: insets('20px','4px','16px'), fallback: insets('8px','4px','12px'),
    explicit: insets('6px','6px','6px'), zero: insets('0px','0px','0px'),
    maxWidth: '300px', divider: ['1px','solid','0px',true], shrink: '0',
  });
  const readBands = selector => evaluate(`Array.from(document.querySelectorAll(${JSON.stringify(selector)}), band => {
    const css = getComputedStyle(band.firstElementChild);
    return [css.paddingInlineStart, css.maxWidth, band.hasAttribute('data-divider')];
  })`);
  const background = '#layout-modal-inset-probe > :is(.astryx-layout-header, .astryx-layout-footer)';
  const backgroundBands = [['24px','280px',true],['24px','280px',true]];
  assert.deepEqual(await readBands(background), backgroundBands);
  for (const [kind, label, padding] of [
    ['dialog', 'Inset dialog', 12], ['drawer', 'Inset drawer', 0], ['sheet', 'Inset sheet', 16],
  ]) {
    await evaluate(`Array.from(document.querySelectorAll('#layout-modal-inset-probe > button'))
      .find(button => button.textContent.trim() === 'Open inset ${kind}').click()`);
    const modal = `#layout-modal-inset-probe dialog[aria-label="${label}"]`;
    await waitFor(`!!document.querySelector('${modal}:modal')`);
    assert.deepEqual(await readBands(`${modal} :is(.astryx-layout-header, .astryx-layout-footer)`),
      [['16px','none',false],['16px','none',false]], label);
    assert.deepEqual(await evaluate(`(() => {
      const surface = document.querySelector('${modal}');
      const divider = surface.querySelector('.astryx-divider');
      const outer = surface.getBoundingClientRect();
      const inner = divider.getBoundingClientRect();
      const css = getComputedStyle(surface);
      return [parseFloat(css.paddingInlineStart), parseFloat(getComputedStyle(divider).marginInlineStart),
        inner.left === outer.left + surface.clientLeft, inner.width === surface.clientWidth];
    })()`), [padding, -padding || 0, true, true], `${label}: local bleed`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    await waitFor(`!document.querySelector('${modal}:modal')`);
  }
  assert.deepEqual(await readBands(background), backgroundBands);
  assert.deepEqual(exceptions, []);
  console.log('LayoutFooter: named slots, keyboard Toasts, scroll pinning, events, insets, modal isolation and AX passed');
});
