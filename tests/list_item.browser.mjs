import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8203'});
  await waitFor(`document.querySelectorAll('#list-item-features > li').length === 2`);
  assert.deepEqual(await evaluate(`(() => {
    const [first, last] = document.querySelectorAll('#list-item-features > li');
    const number = document.querySelector('#steps-list .astryx-list-item__marker');
    return [getComputedStyle(first).paddingInlineStart, getComputedStyle(first).paddingBlockStart,
      getComputedStyle(first).borderBlockEndWidth, getComputedStyle(last).borderBlockEndWidth,
      first.querySelector('[data-kind]').dataset.kind, number.dataset.kind,
      getComputedStyle(number, '::before').content, getComputedStyle(number.parentElement).counterIncrement];
  })()`), ['0px', '12px', '1px', '0px', 'circle', 'decimal', 'counter(astryx-list) "."', 'astryx-list 1']);
  const counters = await evaluate(`(() => {
    const list = document.querySelector('#steps-list');
    const row = list.querySelector('li');
    const marker = row.querySelector('.astryx-list-item__marker');
    const label = row.querySelector('.astryx-item__label');
    const originalListStyle = list.style.cssText;
    const originalRowStyle = row.style.cssText;
    const markerWidth = () => marker.getBoundingClientRect().width;
    try {
      return ['ltr', 'rtl'].map(direction => {
        list.style.direction = direction;
        row.style.removeProperty('--_item-inset-inline');
        row.style.removeProperty('counter-increment');
        const short = markerWidth();
        row.style.counterIncrement = 'astryx-list 123456789';
        const hanging = markerWidth();
        const inset = parseFloat(getComputedStyle(row).paddingInlineStart);
        const markerStyle = getComputedStyle(marker);
        const labelStyle = getComputedStyle(label);
        const usesBodyMetrics = markerStyle.fontSize === labelStyle.fontSize &&
          markerStyle.lineHeight === labelStyle.lineHeight;
        const whiteSpace = getComputedStyle(marker, '::before').whiteSpace;
        row.style.setProperty('--_item-inset-inline', '0px');
        return {direction, short, hanging, flush: markerWidth(), inset, usesBodyMetrics, whiteSpace};
      });
    } finally {
      list.style.cssText = originalListStyle;
      row.style.cssText = originalRowStyle;
    }
  })()`);
  for (const {direction, short, hanging, flush, inset, usesBodyMetrics, whiteSpace} of counters) {
    assert.ok(usesBodyMetrics, `${direction}: counter should use label typography metrics`);
    assert.equal(whiteSpace, 'nowrap', direction);
    assert.ok(hanging > short && inset > 0, `${direction}: expected a long counter and a nonzero inset`);
    assert.ok(Math.abs(flush - hanging - inset) < 0.1, `${direction}: long counter should use the full inset`);
  }
  await waitFor(`document.querySelectorAll('#list-item-alignment > li').length === 4`);
  await evaluate('document.fonts.ready.then(() => true)');
  const patterns = await evaluate(`(() => {
    const rows = name => [...document.querySelectorAll('#list-item-' + name + ' > li')];
    const text = (row, part) => row.querySelector('.astryx-item__' + part)?.textContent.trim() ?? null;
    return {
      basic: rows('basic').map(row => [text(row, 'label'), text(row, 'description')]),
      showcase: rows('showcase').map(row => [
        !!row.querySelector('.astryx-item__start svg'), text(row, 'end'),
      ]),
      media: rows('media').map(row => [
        !!row.querySelector('.astryx-item__start .astryx-avatar'),
        !!row.querySelector('.astryx-item__start svg'), text(row, 'end'),
      ]),
      metadata: rows('metadata').map(row => [row.dataset.density, text(row, 'end')]),
      addsRowAction: !!document.querySelector(':is(#list-item-static, #list-item-basic, #list-item-alignment) li[tabindex], :is(#list-item-static, #list-item-basic, #list-item-alignment) li :is(button, a[href])'),
    };
  })()`);
  assert.deepEqual(patterns, {
    basic: [
      ['Profile', 'Name, avatar, and bio'],
      ['Notifications', 'Email and push alerts'],
      ['Security', 'Password and two-factor auth'],
    ],
    showcase: [[true, '3 new'], [true, null], [true, null], [true, 'Pro']],
    media: [[true, false, 'Owner'], [true, false, 'On call'], [false, true, null]],
    metadata: [['compact', '3'], ['compact', 'Yesterday'], ['compact', 'Apr 12']],
    addsRowAction: false,
  });

  // Recovered enclosing assertion union from 9b057c6; the native action class is
  // now expected on interactive recipes, without normalizing away their anatomy.
  const recipeDetails = await evaluate(`(() => {
    const rows = name => [...document.querySelectorAll('#list-item-' + name + ' > li')];
    const text = (row, part) => row.querySelector('.astryx-item__' + part)?.textContent.trim() ?? null;
    const details = row => ({
      label: text(row, 'label'), description: text(row, 'description'),
      hasIcon: !!row.querySelector('.astryx-item__start svg'), end: text(row, 'end'),
      badgeVariant: row.querySelector('.astryx-item__end .astryx-badge')?.dataset.variant ?? null,
      slotOrder: [...row.children].map(node => node.className),
    });
    return {
      headers: ['showcase', 'media', 'metadata'].map(name =>
        document.querySelector('#list-item-' + name)?.previousElementSibling?.textContent.trim()),
      showcase: rows('showcase').map(details),
      media: rows('media').map(row => ({...details(row),
        avatarSize: row.querySelector('.astryx-item__start .astryx-avatar')?.dataset.size ?? null,
        iconSize: row.querySelector('.astryx-item__start .astryx-icon')?.dataset.size ?? null,
      })),
      metadata: rows('metadata').map(row => ({...details(row), density: row.dataset.density,
        iconSize: row.querySelector('.astryx-item__start .astryx-icon')?.dataset.size ?? null,
      })),
    };
  })()`);
  const actionSlots = ['astryx-item__start', 'astryx-item__content astryx-item__action', 'astryx-item__end'];
  assert.deepEqual(recipeDetails, {
    headers: ['Settings', 'Team', 'Inbox'],
    showcase: [
      {label: 'Notifications', description: 'Push, email, and SMS alerts', hasIcon: true,
        end: '3 new', badgeVariant: 'blue', slotOrder: actionSlots},
      {label: 'Privacy', description: 'Manage data sharing preferences', hasIcon: true,
        end: null, badgeVariant: null, slotOrder: actionSlots.slice(0, 2)},
      {label: 'Appearance', description: 'Theme, font size, and display', hasIcon: true,
        end: null, badgeVariant: null, slotOrder: actionSlots.slice(0, 2)},
      {label: 'Billing', description: 'Plans and payment methods', hasIcon: true,
        end: 'Pro', badgeVariant: 'purple', slotOrder: actionSlots},
    ],
    media: [
      {label: 'Ada Lovelace', description: 'Design systems engineer', avatarSize: 'sm',
        hasIcon: false, iconSize: null, end: 'Owner', badgeVariant: 'purple', slotOrder: actionSlots},
      {label: 'Grace Hopper', description: 'Platform infrastructure', avatarSize: 'sm',
        hasIcon: false, iconSize: null, end: 'On call', badgeVariant: 'blue', slotOrder: actionSlots},
      {label: 'Invite teammate', description: 'Send an invitation to collaborate', avatarSize: null,
        hasIcon: true, iconSize: 'sm', end: null, badgeVariant: null, slotOrder: actionSlots.slice(0, 2)},
    ],
    metadata: [
      {label: 'Launch checklist', description: '3 tasks still need an owner', density: 'compact',
        hasIcon: true, iconSize: 'sm', end: '3', badgeVariant: 'blue', slotOrder: actionSlots},
      {label: 'Security review', description: 'Waiting on approval', density: 'compact',
        hasIcon: true, iconSize: 'sm', end: 'Yesterday', badgeVariant: null, slotOrder: actionSlots},
      {label: 'Old incident report', description: 'Archived and read-only', density: 'compact',
        hasIcon: true, iconSize: 'sm', end: 'Apr 12', badgeVariant: null,
        slotOrder: ['astryx-item__start', 'astryx-item__content', 'astryx-item__end']},
    ],
  });
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#list-item-metadata > li')];
    return rows.map(row => [row.getAttribute('aria-current'), row.getAttribute('aria-selected'),
      row.getAttribute('aria-disabled'), row.querySelector('.astryx-item__content').tagName]);
  })()`), [['true', null, null, 'BUTTON'], [null, null, null, 'BUTTON'], [null, null, 'true', 'SPAN']]);
  assert.deepEqual(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#list-item-static > li')];
    return rows.map(row => [row.tagName, row.querySelector('.astryx-item__content').tagName,
      row.hasAttribute('tabindex'), row.hasAttribute('aria-current'), row.hasAttribute('aria-selected'),
      row.hasAttribute('aria-disabled'), !!row.querySelector('button, a[href]')]);
  })()`), [['LI', 'SPAN', false, false, false, false, false], ['LI', 'SPAN', false, false, false, false, false]]);

  const {alignment, overflow} = await evaluate(`(() => {
    const [center, start, firstLine, plain] = document.querySelectorAll('#list-item-alignment > li');
    const rect = node => node.getBoundingClientRect();
    const middle = box => (box.top + box.bottom) / 2;
    return {
      alignment: [center, start, firstLine].map(row => {
        const label = row.querySelector('.astryx-item__label');
        const description = row.querySelector('.astryx-item__description');
        const lineHeight = parseFloat(getComputedStyle(label).lineHeight);
        const labelBox = rect(label);
        const contentBox = rect(row.querySelector('.astryx-item__content'));
        const target = row.dataset.align === 'center' ? middle(contentBox) :
          row.dataset.align === 'start' ? labelBox.top : labelBox.top + lineHeight / 2;
        const slotEdges = [...row.querySelectorAll(':scope > :is(.astryx-item__start, .astryx-item__end) > .astryx-icon')]
          .map(rect).map(box => row.dataset.align === 'start' ? box.top : middle(box));
        return {
          align: row.dataset.align, target, slotEdges,
          richLabelWraps: labelBox.height > lineHeight,
          richDescriptionWraps: rect(description).height > parseFloat(getComputedStyle(description).lineHeight),
        };
      }),
      overflow: ['label', 'description'].map(part => {
        const node = plain.querySelector('.astryx-item__' + part);
        const style = getComputedStyle(node);
        return [style.whiteSpace, style.textOverflow, node.scrollWidth > node.clientWidth];
      }),
    };
  })()`);
  assert.deepEqual(alignment.map(row => row.align), ['center', 'start', 'first-line']);
  for (const {align, target, slotEdges, richLabelWraps, richDescriptionWraps} of alignment) {
    assert.ok(richLabelWraps && richDescriptionWraps, `${align}: rich text should wrap`);
    assert.equal(slotEdges.length, 2);
    for (const edge of slotEdges) {
      assert.ok(Math.abs(edge - target) <= 1, `${align}: slot at ${edge}, expected ${target}`);
    }
  }
  assert.deepEqual(overflow, [['nowrap', 'ellipsis', true], ['nowrap', 'ellipsis', true]]);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'listitem'));
  assert.deepEqual(exceptions, []);
  console.log('ListItem: native rows, inherited layout, counter hang, named patterns, alignment and overflow passed');
});
