import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8118'});
  await waitFor('!!document.querySelector("#section-wash-highlight .astryx-button")');
  assert.deepEqual(await evaluate(`['variants','with-dividers','wash-highlight'].map(id =>
    [...document.querySelectorAll('#section-'+id+' .astryx-section')].map(surface => {
      const css = getComputedStyle(surface);
      return [surface.dataset.variant, css.paddingInlineStart, css.borderBottomWidth];
    }))`), [
    [['section','20px','0px'],['muted','20px','0px'],['transparent','20px','0px']],
    [['section','20px','1px'],['section','20px','1px'],['section','20px','0px']],
    [['section','16px','0px'],['muted','24px','0px']],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const stack = document.querySelector('#section-variants');
    const [first, second, third] = stack.children;
    const isSection = node => node.classList.contains('astryx-section-wrapper');
    const column = node => {
      const {display, flexDirection, rowGap} = getComputedStyle(node);
      return {display, flexDirection, rowGap};
    };
    return {
      count: stack.childElementCount,
      outer: column(stack),
      directSections: [first, second, third].map(isSection),
      transparentStack: {...column(third), count: third.childElementCount,
        wrapsSection: isSection(third.firstElementChild)},
      contentStacks: [first, second, third.firstElementChild].map(wrapper =>
        column(wrapper.firstElementChild.firstElementChild)),
    };
  })()`), {
    count: 3,
    outer: {display: 'flex', flexDirection: 'column', rowGap: '24px'},
    directSections: [true, true, false],
    transparentStack: {display: 'flex', flexDirection: 'column', rowGap: 'normal',
      count: 1, wrapsSection: true},
    contentStacks: Array.from({length: 3}, () =>
      ({display: 'flex', flexDirection: 'column', rowGap: '4px'})),
  }, 'SectionVariants stacks three samples vertically, with an extra Stack around Transparent');
  const paint = await evaluate(`(() => {
    const group = document.querySelector('#section-variants');
    const surfaces = [...group.querySelectorAll('.astryx-section')];
    const probe = document.createElement('div');
    group.append(probe);
    const token = name => {
      probe.style.backgroundColor = 'var(--color-background-' + name + ')';
      return getComputedStyle(probe).backgroundColor;
    };
    const results = ['light', 'dark'].map(scheme => {
      group.style.colorScheme = scheme;
      const actual = surfaces.map(surface => getComputedStyle(surface).backgroundColor);
      return [actual[0] === token('surface'), actual[1] === token('muted'), actual[2]];
    });
    group.style.removeProperty('color-scheme');
    probe.remove();
    return results;
  })()`);
  assert.deepEqual(paint, [[true, true, 'rgba(0, 0, 0, 0)'], [true, true, 'rgba(0, 0, 0, 0)']]);
  const centered = await evaluate(`(() => {
    const host = document.querySelector('#section-centered');
    const wrapper = host.firstElementChild;
    host.style.width = '1440px';
    const rect = wrapper.getBoundingClientRect();
    const hostRect = host.getBoundingClientRect();
    const measured = [rect.width, rect.left - hostRect.left, hostRect.right - rect.right];
    host.style.removeProperty('width');
    return measured;
  })()`);
  assert.deepEqual(centered, [1280, 80, 80]);
  const settings = await evaluate(`(() => {
    const host = document.querySelector('#section-settings-regions');
    const form = host.querySelector('form');
    const aside = host.querySelector('aside');
    const sidebar = document.querySelector('#section-settings-sidebar');
    const checkbox = form.elements.namedItem('email-summary');
    const formSurface = document.querySelector('#section-settings-form > .astryx-section');
    const sidebarSurface = sidebar.firstElementChild;
    const label = checkbox.labels[0];
    const wasChecked = checkbox.checked;
    label.click();
    const labelTogglesCheckbox = checkbox.checked !== wasChecked;
    checkbox.checked = wasChecked;

    host.style.width = '720px';
    const wideForm = form.getBoundingClientRect();
    const wideAside = aside.getBoundingClientRect();
    const wide = [wideForm.top === wideAside.top, wideForm.right < wideAside.left,
      sidebar.getBoundingClientRect().width];
    host.style.width = '240px';
    const narrowForm = form.getBoundingClientRect();
    const narrowAside = aside.getBoundingClientRect();
    const narrow = [narrowForm.left === narrowAside.left, narrowForm.bottom < narrowAside.top,
      sidebar.getBoundingClientRect().width];
    host.style.removeProperty('width');
    return {wide, narrow, labelTogglesCheckbox,
      distinctPaint: getComputedStyle(formSurface).backgroundColor !== getComputedStyle(sidebarSurface).backgroundColor};
  })()`);
  assert.deepEqual(settings, {
    wide: [true, true, 320], narrow: [true, true, 240], labelTogglesCheckbox: true, distinctPaint: true,
  }, 'settings sidebar caps its width alongside the form and follows it in a narrow column');
  const inheritedSize = await evaluate(`(() => {
    const wrapper = document.querySelector('#section-inherited-size');
    const {width, height} = wrapper.getBoundingClientRect();
    const {maxWidth, minHeight} = getComputedStyle(wrapper);
    return [width, height, maxWidth, minHeight, wrapper.firstElementChild.getBoundingClientRect().height];
  })()`);
  // Auto width would be 220px (the host's content box), not the inherited 240px.
  assert.deepEqual(inheritedSize, [240, 96, '260px', '80px', 96], 'CSS-wide sizing and definite-height fill');
  const minimumOnly = await evaluate(`(() => {
    const wrapper = document.querySelector('#section-min-height-only');
    const surface = wrapper.firstElementChild;
    const outer = wrapper.getBoundingClientRect();
    const inner = surface.getBoundingClientRect();
    return [outer.height, inner.height, outer.bottom - inner.bottom, getComputedStyle(surface).borderBottomWidth];
  })()`);
  // FR1: 24px of content plus the 1px divider does not fill the 120px wrapper.
  assert.deepEqual(minimumOnly, [120, 25, 95, '1px'], 'minHeight alone leaves the surface and divider at content height');
  const nested = await evaluate(`(() => {
    const parent = document.querySelector('#section-edge-insets');
    const first = document.querySelector('#section-first-child');
    const last = document.querySelector('#section-last-child');
    const inner = first.firstElementChild;
    const margins = node => {
      const css = getComputedStyle(node);
      return [css.marginRight, css.marginLeft, css.marginTop, css.marginBottom];
    };
    const insets = node => {
      const css = getComputedStyle(node);
      return [css.paddingInlineStart, css.paddingInlineEnd, css.paddingBlockStart, css.paddingBlockEnd];
    };
    const probe = parent.firstElementChild;
    const bleed = () => {
      const style = probe.style.cssText;
      probe.style.paddingBlock = 'var(--_container-bleed-block-start) var(--_container-bleed-block-end)';
      const css = getComputedStyle(probe);
      const result = [css.paddingBlockStart, css.paddingBlockEnd];
      probe.style.cssText = style;
      return result;
    };
    const inherited = insets(inner);
    const overlay = insets(document.querySelector('#section-overlay-probe .astryx-section'));
    const header = insets(document.querySelector('#section-layout-default > .astryx-layout-header__inner'));
    parent.style.setProperty('--astryx-section-padding-inline-start', '6px');
    parent.style.setProperty('--astryx-section-padding-block', '10px');
    const themed = insets(inner);
    parent.style.removeProperty('--astryx-section-padding-inline-start');
    parent.style.removeProperty('--astryx-section-padding-block');
    const blockedBleed = bleed();
    const deepReader = document.querySelector('#section-deep-bleed-reader');
    deepReader.removeAttribute('data-container-corner');
    const directBleed = bleed();
    deepReader.setAttribute('data-container-corner', 'true');
    return {first: margins(first), last: margins(last), border: getComputedStyle(inner).borderRightWidth,
      inherited, themed, overlay, header, blockedBleed, directBleed};
  })()`);
  assert.deepEqual(nested, {
    first: ['-20px', '-8px', '-12px', '0px'], last: ['-20px', '-8px', '0px', '-4px'], border: '1px',
    inherited: ['24px', '24px', '24px', '24px'], themed: ['6px', '24px', '10px', '10px'],
    overlay: ['16px', '16px', '16px', '16px'], header: ['24px', '24px', '24px', '24px'],
    blockedBleed: ['0px', '0px'], directBleed: ['12px', '4px'],
  });
  const wash = await evaluate(`(() => {
    const group = document.querySelector('#section-wash-highlight');
    const width = group.getBoundingClientRect().width;
    const surfaces = [...group.querySelectorAll('.astryx-section')].filter(surface =>
      !group.contains(surface.parentElement.closest('.astryx-section')));
    return surfaces.map(surface => Math.abs(surface.getBoundingClientRect().width - width) < 0.5);
  })()`);
  assert.deepEqual(wash, [true, true]);

  const {root: {nodeId: documentId}} = await send('DOM.getDocument');
  const ax = async selector => {
    const {nodeId} = await send('DOM.querySelector', {nodeId: documentId, selector});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return node;
  };
  for (const selector of ['#section-reference-default .astryx-section-wrapper', '#section-native-region > .astryx-section']) {
    const node = await ax(selector);
    assert.ok(node.ignored || node.role.value === 'generic', selector);
  }
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.equal(nodes.filter(node => !node.ignored && node.role.value === 'region' &&
    node.name?.value === 'Section verification controls').length, 1);
  const region = await ax('#section-native-region');
  assert.equal(region.name.value, 'Section verification controls');
  assert.equal(region.role.value, 'region');

  assert.ok(await evaluate(`document.querySelector('#section-native-region > .astryx-section').offsetHeight < 120`));
  await evaluate(`document.getElementById('section-before-region').focus()`);
  const press = async (key, keyCode, options = {}) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: keyCode, ...options});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: keyCode});
  };
  await press('Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'section-measure-wrapper');
  await press('Enter', 13, {text: '\r'});
  await waitFor(`document.getElementById('section-native-region').dataset.mountedHeight === '120'`);
  assert.equal(await evaluate(`document.getElementById('section-native-region').dataset.clicks`), '1');
  await press('Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'section-native-link');
  await press('Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'section-after-region');
  await evaluate(`document.getElementById('section-native-region').click()`);
  await waitFor(`document.getElementById('section-native-region').dataset.clicks === '2'`);
  assert.equal(exceptions.length, 0);
  console.log('Section: patterns, paint, sizing, nested padding, bleed, wrapper events and native accessibility passed');
});
