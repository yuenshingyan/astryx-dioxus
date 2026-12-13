import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8125'});
  await waitFor(`(() => {
    const footer = document.getElementById('layout-footer-actions');
    return footer?.querySelector('button') && getComputedStyle(footer).flexShrink === '0';
  })()`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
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

  assert.deepEqual(await evaluate(`(() => {
    const footer = document.getElementById('layout-footer-actions');
    const layout = footer.closest('.astryx-layout');
    const scroll = layout.querySelector('.astryx-layout-content--scrollable');
    const actions = [...footer.querySelectorAll('button')];
    return [footer.closest('.astryx-center').previousElementSibling.textContent.trim(),
      layout.querySelectorAll('.astryx-layout-header, .astryx-layout-panel').length,
      scroll.firstElementChild.dataset.variant,
      ...actions.map((button, index) => button.matches('.astryx-button--' + ['secondary', 'primary'][index]))];
  })()`), ['LayoutFooter — Actions', 0, 'muted', true, true]);

  assert.deepEqual(await evaluate(`(() => {
    const footer = document.getElementById('layout-footer-showcase');
    const layout = footer.closest('.astryx-layout');
    const middle = layout.querySelector('.astryx-layout__middle');
    const header = middle.previousElementSibling;
    const panel = middle.firstElementChild;
    const content = middle.querySelector('.astryx-layout-content--scrollable');
    return {
      title: footer.closest('.astryx-center').previousElementSibling.textContent.trim(),
      headerDivider: getComputedStyle(header).borderBlockEndWidth,
      sidebarDivider: getComputedStyle(panel).borderInlineEndWidth,
      cards: [header.firstElementChild, panel, content].map(slot => slot.firstElementChild.dataset.variant),
      actionVariants: [...footer.querySelectorAll('button')].map((button, index) =>
        button.matches('.astryx-button--' + ['secondary', 'primary'][index])),
    };
  })()`), {
    title: 'LayoutFooter', headerDivider: '1px', sidebarDivider: '1px',
    cards: ['muted', 'muted', 'muted'], actionVariants: [true, true],
  }, 'the named LayoutFooterShowcase uses the pinned header, sidebar, content, and footer');

  // Force overflow without changing the pinned templates' muted Cards.
  for (const pattern of ['actions', 'showcase']) {
    for (const direction of ['ltr', 'rtl']) {
      const scrolled = await evaluate(`(() => {
        const footer = document.getElementById('layout-footer-${pattern}');
        const layout = footer.closest('.astryx-layout');
        const scroll = layout.querySelector('.astryx-layout-content--scrollable');
        const overflow = document.createElement('div');
        layout.dir = '${direction}';
        overflow.style.height = (scroll.clientHeight + 100) + 'px';
        scroll.append(overflow);
        const card = scroll.firstElementChild;
        const initialCardTop = card.getBoundingClientRect().top;
        const initial = footer.getBoundingClientRect();
        scroll.scrollTop = 48;
        const after = footer.getBoundingClientRect();
        const save = footer.querySelector('button:last-child').getBoundingClientRect();
        const padding = parseFloat(getComputedStyle(footer.firstElementChild).paddingInlineEnd);
        const endGap = layout.dir === 'rtl' ? save.left - after.left : after.right - save.right;
        const result = {
          scrollTop: scroll.scrollTop,
          cardTravel: initialCardTop - card.getBoundingClientRect().top,
          footerStayedPut: Math.abs(after.top - initial.top) < 1,
          footerAtLayoutBottom: Math.abs(after.bottom - layout.getBoundingClientRect().bottom) < 1,
          footerBelowScrollport: Math.abs(scroll.getBoundingClientRect().bottom - after.top) < 1,
          saveAtInlineEnd: Math.abs(endGap - padding) < 1,
        };
        overflow.remove();
        scroll.scrollTop = 0;
        layout.removeAttribute('dir');
        return result;
      })()`);
      assert.deepEqual(scrolled, {
        scrollTop: 48,
        cardTravel: 48,
        footerStayedPut: true,
        footerAtLayoutBottom: true,
        footerBelowScrollport: true,
        saveAtInlineEnd: true,
      }, `${pattern}: scroll and footer geometry in ${direction}`);
    }
  }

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

  const {padding, statusBar} = await evaluate(`(() => {
    const probe = document.getElementById('layout-footer-padding-probe');
    probe.open = true;
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const edges = ['inline-start', 'inline-end', 'block-start', 'block-end'];
    const measurements = Object.fromEntries(Array.from(probe.querySelectorAll('[data-padding-step]'), band => {
      const inner = band.firstElementChild;
      const css = getComputedStyle(inner);
      const applied = edges.map(edge => parseFloat(css.getPropertyValue('padding-' + edge)) / rem);
      const content = inner.firstElementChild?.getBoundingClientRect();
      const box = inner.getBoundingClientRect();
      const fullBleed = !!content && ['left', 'right', 'top', 'bottom'].every(edge =>
        Math.abs(content[edge] - box[edge]) < 1);
      return [band.dataset.paddingStep, {applied, fullBleed}];
    }));
    const inherited = probe.querySelector('[data-padding-step="inherited"]');
    const statusBar = [inherited.getBoundingClientRect().height / rem,
      inherited.querySelector('.astryx-layout-footer__inner > output')?.textContent,
      inherited.hasAttribute('role'), inherited.hasAttribute('aria-label')];
    probe.open = false;
    return {padding: measurements, statusBar};
  })()`);
  assert.deepEqual(statusBar, [3.5, 'All changes saved', false, false]);
  assert.deepEqual(padding.inherited.applied, [1.5, 1.5, 1, 1.5]);
  assert.deepEqual(Object.keys(padding).sort(), ['0', '0.5', '1', '1.5', '10', '2', '3', '4', '5', '6', '8', 'inherited']);
  for (const step of [0, 0.5, 1, 1.5, 2, 3, 4, 5, 6, 8, 10]) {
    assert.deepEqual(padding[step], {applied: Array(4).fill(step / 4), fullBleed: step === 0},
      `padding step ${step} replaces every inherited inset`);
  }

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
  // Drawer and BottomSheet apply their padding to a nested content box, not the <dialog>.
  for (const [kind, label, content, padding] of [
    ['dialog', 'Inset dialog', '', 12],
    ['drawer', 'Inset drawer', ' .astryx-drawer__content', 0],
    ['sheet', 'Inset sheet', ' .astryx-bottom-sheet__content', 16],
  ]) {
    const modal = `#layout-modal-inset-probe dialog[aria-label="${label}"]`;
    const surface = `${modal}:modal${content}`;
    await evaluate(`(() => {
      const trigger = Array.from(document.querySelectorAll('#layout-modal-inset-probe > button'))
        .find(button => button.textContent.trim() === 'Open inset ${kind}');
      trigger.focus();
      trigger.click();
    })()`);
    await waitFor(`!!document.querySelector('${surface}') &&
      document.querySelector('${modal}').getAnimations({subtree: true}).length === 0`);
    assert.deepEqual(await readBands(`${surface} > :is(.astryx-layout-header, .astryx-layout-footer)`),
      [['16px','none',false],['16px','none',false]], label);
    assert.deepEqual(await evaluate(`(() => {
      const surface = document.querySelector('${surface}');
      const divider = surface.querySelector(':scope > .astryx-divider');
      const outer = surface.getBoundingClientRect();
      const inner = divider.getBoundingClientRect();
      const css = getComputedStyle(surface);
      return [parseFloat(css.paddingInlineStart), parseFloat(getComputedStyle(divider).marginInlineStart),
        Math.abs(inner.left - outer.left - surface.clientLeft) < 1,
        Math.abs(inner.width - surface.clientWidth) < 1];
    })()`), [padding, -padding || 0, true, true], `${label}: local bleed`);
    await key('Escape', 27);
    await waitFor(`!document.querySelector('${modal}:modal')`);
  }
  assert.deepEqual(await readBands(background), backgroundBands);
  assert.deepEqual(exceptions, []);
  console.log('LayoutFooter: named slots, keyboard Toasts, scroll pinning, events, insets, modal isolation and AX passed');
});
