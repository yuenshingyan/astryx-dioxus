import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
  await waitFor('document.querySelector("#grid-align-stretch")');
  assert.deepEqual(await evaluate(`['fixed','gallery','auto-fit','dashboard','with-span'].map(id => document.getElementById('grid-'+id).children.length)`), [12, 6, 6, 6, 9]);
  const tracks = id => evaluate(`getComputedStyle(document.getElementById('${id}')).gridTemplateColumns.split(' ').length`);
  assert.equal(await tracks('grid-fixed'), 3);
  assert.equal(await tracks('grid-gallery'), 2);
  assert.equal(await tracks('grid-auto-fit'), 2);
  const fillsRow = id => evaluate(`(() => {
    const grid = document.getElementById('${id}');
    return Math.abs(grid.firstElementChild.getBoundingClientRect().width - grid.getBoundingClientRect().width) < .1;
  })()`);
  assert.equal(await evaluate(`(() => {
    const widths = [...document.querySelector('#grid-gallery').children].map(card => card.getBoundingClientRect().width);
    return widths.every(width => Math.abs(width - widths[0]) < .1);
  })()`), true, 'gallery cards have consistent widths across rows');
  await evaluate(`(() => {
    const gallery = document.getElementById('grid-gallery');
    for (const card of [...gallery.children].slice(1)) card.style.display = 'none';
  })()`);
  assert.equal(await tracks('grid-gallery'), 2, 'auto-fill reserves the empty track');
  assert.equal(await fillsRow('grid-gallery'), false);
  await evaluate(`(() => {
    const gallery = document.getElementById('grid-gallery');
    gallery.style.maxWidth = '120px';
    for (const card of gallery.children) card.style.removeProperty('display');
  })()`);
  assert.equal(await tracks('grid-gallery'), 1);
  assert.equal(await evaluate(`(() => {
    const gallery = document.getElementById('grid-gallery');
    const width = gallery.getBoundingClientRect().width;
    return [...gallery.children].every(card => Math.abs(card.getBoundingClientRect().width - width) < .1);
  })()`), true, 'capped gallery cards fill a single column below the 180px minimum');

  const toggleTeamCount = () => evaluate(`document.querySelector('input[type="checkbox"][aria-controls="grid-auto-fit"]').click()`);
  await toggleTeamCount();
  await waitFor(`document.getElementById('grid-auto-fit').children.length === 1`);
  assert.equal(await fillsRow('grid-auto-fit'), true, 'auto-fit collapses the empty track at wide width');
  const resizePanel = async (key, windowsVirtualKeyCode, width) => {
    // Exercise the native range control instead of assigning a value and fabricating an event.
    await evaluate(`document.getElementById('grid-panel-width').focus()`);
    assert.equal(await evaluate('document.activeElement.id'), 'grid-panel-width');
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
    assert.equal(await evaluate(`document.getElementById('grid-panel-width').value`), String(width),
      `${key} moves the native slider to ${width}`);
    await waitFor(`document.getElementById('grid-auto-fit').parentElement.style.width === 'min(${width}px, 100%)'`);
    assert.equal(await evaluate(`document.getElementById('grid-auto-fit').parentElement.getBoundingClientRect().width`), width,
      'the input handler updates the panel width, not just the slider value');
  };
  await resizePanel('Home', 36, 100);
  // The endpoint is a 100px panel; padding/borders may reduce the grid, but
  // reflow does not require it to be strictly smaller than that endpoint.
  const narrowGridWidth = await evaluate(`document.getElementById('grid-auto-fit').getBoundingClientRect().width`);
  assert.ok(narrowGridWidth > 0 && narrowGridWidth <= 100.1,
    `the grid fits the 100px panel below its 180px track minimum (actual ${narrowGridWidth}px)`);
  assert.equal(await tracks('grid-auto-fit'), 1);
  assert.equal(await fillsRow('grid-auto-fit'), true, 'the lone card still fills the narrow grid');
  await toggleTeamCount();
  await waitFor(`document.getElementById('grid-auto-fit').children.length === 6`);
  await resizePanel('End', 35, 480);
  await waitFor(`getComputedStyle(document.getElementById('grid-auto-fit')).gridTemplateColumns.split(' ').length === 2`);

  assert.deepEqual(await evaluate(`['grid-dashboard', 'grid-with-span'].map(id => {
    const grid = document.getElementById(id);
    const [featured, first, , nextRow] = [...grid.children].map(item => item.getBoundingClientRect());
    const last = grid.lastElementChild.getBoundingClientRect();
    const css = getComputedStyle(grid);
    const [firstTrack, secondTrack] = css.gridTemplateColumns.split(' ').map(parseFloat);
    const spanWidth = id === 'grid-dashboard' ? firstTrack + secondTrack + parseFloat(css.columnGap) : firstTrack;
    const close = (a, b) => Math.abs(a - b) < .1;
    return [close(last.width, grid.getBoundingClientRect().width),
      close(featured.top, first.top) && nextRow.top > first.top && close(featured.bottom, nextRow.bottom),
      close(featured.width, spanWidth)];
  })`), [[true,true,true], [true,true,true]], 'featured widgets span rows and summary cards span the full grid');
  await evaluate(`document.getElementById('grid-fixed').style.width = '120px'`);
  assert.equal(await tracks('grid-fixed'), 3, 'fixed columns do not reflow at narrow widths');
  await evaluate(`document.getElementById('grid-fixed').dir='rtl'`);
  assert.equal(await evaluate(`(()=>{const grid=document.getElementById('grid-fixed');return grid.children[0].textContent==='Item 1' && grid.children[0].getBoundingClientRect().x>grid.children[1].getBoundingClientRect().x})()`), true);
  const alignment = name => evaluate(`(() => {
    const grid = document.getElementById('grid-align-${name}');
    const {alignItems, justifyItems} = getComputedStyle(grid);
    const root = grid.getBoundingClientRect();
    const item = grid.firstElementChild.getBoundingClientRect();
    return {
      values: [alignItems, justifyItems],
      reflected: [grid.getAttribute('data-align'), grid.getAttribute('data-justify')],
      rect: [item.x - root.x, item.y - root.y, item.width, item.height],
    };
  })()`);
  const cases = [
    ['normal', ['normal', 'normal'], [0, 0, 160, 80], [0, 0, 160, 80]],
    ['start', ['start', 'end'], [120, 0, 40, 20], [0, 0, 40, 20]],
    ['center', ['center', 'start'], [0, 30, 40, 20], [120, 30, 40, 20]],
    ['end', ['end', 'center'], [60, 60, 40, 20], [60, 60, 40, 20]],
    ['stretch', ['stretch', 'stretch'], [0, 0, 160, 80], [0, 0, 160, 80]],
  ];
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`document.getElementById('grid-alignment-examples').dir = '${direction}'`);
    for (const [name, values, ltrRect, rtlRect] of cases) {
      assert.deepEqual(await alignment(name), {
        values,
        reflected: name === 'normal' ? [null, null] : values,
        rect: direction === 'ltr' ? ltrRect : rtlRect,
      }, `${direction}: ${name} item alignment`);
    }
  }

  for (const direction of ['ltr', 'rtl']) {
    assert.deepEqual(await evaluate(`(() => {
      const grid = document.getElementById('grid-masonry');
      grid.dir = '${direction}';
      const css = getComputedStyle(grid);
      const rect = element => element.getBoundingClientRect();
      const [tall, direct, short] = grid.children;
      const gap = parseFloat(css.rowGap);
      const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
      const close = (a, b) => Math.abs(a - b) < .1;
      return {
        gaps: close(gap, rem * .375) && css.columnGap === '0px',
        size: close(rect(grid).width, 240) && close(rect(grid).height, 120 + 2 * gap),
        rowHeight: css.gridAutoRows,
        spans: close(rect(tall).height, 120 + 2 * gap) && close(rect(direct).height, 40) &&
          close(rect(short).height, 80 + gap),
        placement: close(rect(tall).top, rect(direct).top) && close(rect(short).top, rect(direct).bottom + gap) &&
          close(rect(short).bottom, rect(tall).bottom) && close(rect(short).left, rect(direct).left) &&
          ('${direction}' === 'ltr' ? close(rect(tall).right, rect(direct).left) : close(rect(tall).left, rect(direct).right)),
        directChild: direct.tagName === 'BUTTON' && !grid.hasAttribute('role') && !grid.hasAttribute('tabindex'),
      };
    })()`), {
      gaps: true, size: true, rowHeight: '40px', spans: true, placement: true, directChild: true,
    }, `${direction}: explicit row spans, sizing and gap overrides`);
    await evaluate(`document.getElementById('grid-masonry-first').focus()`);
    for (const id of ['grid-masonry-second', 'grid-masonry-third']) {
      for (const type of ['keyDown', 'keyUp']) {
        await send('Input.dispatchKeyEvent', {type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
      }
      assert.equal(await evaluate('document.activeElement.id'), id, `${direction}: tab order follows DOM order`);
    }
  }

  await evaluate(`document.head.insertAdjacentHTML('beforeend', \`<style>
    @media (max-width: 600px) {
      #grid-fixed { grid-template-columns: repeat(2, 1fr); }
      #grid-masonry { grid-template-columns: repeat(3, 1fr); grid-auto-rows: 24px; }
      #grid-align-start { align-items: end; justify-items: start; }
    }
  </style>\`)`);
  await send('Emulation.setDeviceMetricsOverride', {width: 600,height: 900,deviceScaleFactor: 1,mobile: false});
  assert.equal(await tracks('grid-fixed'), 2, 'unlayered responsive caller CSS overrides fixed props');
  assert.equal(await tracks('grid-masonry'), 3);
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('grid-masonry')).gridAutoRows`), '24px',
    'caller media rule overrides the numeric row height as well as the column template');
  assert.deepEqual(await alignment('start'), {
    values: ['end', 'start'],
    reflected: ['start', 'end'],
    rect: [120, 60, 40, 20],
  }, 'RTL caller media rule overrides both axes without changing prop metadata');
  console.log('Grid: five patterns, fill/fit reflow, masonry, LTR/RTL alignment and tab order, and media overrides passed');
});
