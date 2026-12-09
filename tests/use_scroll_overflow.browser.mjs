import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/hooks/use_scroll_overflow/dom.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;
const fits = [false, false, false];
const start = [false, true, true];
const middle = [true, true, true];
const end = [true, false, true];

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {ScrollOverflowObserver} = await import(${JSON.stringify(moduleUrl)});
    const style = document.createElement('style');
    style.textContent = '#strip.wide-gap { column-gap: 12px; }' +
      '@media (max-width: 900px) { #strip.responsive-gap { column-gap: 12px; } }';
    document.head.append(style);
    window.afterFrames = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    window.addItem = (width, height = 20) => {
      const child = document.createElement('div');
      child.style.cssText = 'flex:none;width:' + width + 'px;height:' + height + 'px';
      strip.append(child);
      return child;
    };
    window.setup = (direction = 'ltr', widths = [100, 100], overflow = 'auto') => {
      window.observer?.disconnect();
      document.body.innerHTML = '<main id="host"><div id="strip"></div></main>';
      window.host = document.getElementById('host');
      window.strip = document.getElementById('strip');
      host.dir = direction;
      strip.style.cssText = 'box-sizing:border-box;display:flex;width:200px;height:80px;overflow-x:' + overflow;
      for (const width of widths) addItem(width);
      window.reports = [];
      window.callerMarkup = host.outerHTML;
      window.observer = new ScrollOverflowObserver(strip, (...edges) => reports.push(edges));
    };
    window.edges = () => reports.at(-1);
    window.range = () => strip.scrollWidth - strip.clientWidth;
    window.go = offset => strip.scrollLeft = (host.dir === 'rtl' ? -1 : 1) * offset;
  })()`);

  const expectEdges = async (expected) => {
    await waitFor(`JSON.stringify(edges()) === '${JSON.stringify(expected)}'`);
  };
  const afterLayout = async () => evaluate('afterFrames().then(() => null)');

  for (const [direction, overflow] of [
    ['ltr', 'auto'], ['ltr', 'scroll'], ['rtl', 'auto'], ['rtl', 'scroll'],
  ]) {
    await evaluate(`setup('${direction}', [500], '${overflow}')`);
    assert.deepEqual(await evaluate('edges()'), start, 'measure immediately on attach');
    await afterLayout();
    assert.equal(await evaluate('host.outerHTML === callerMarkup'), true,
      'attaching the hook leaves caller markup, styles, and attributes unchanged');
    for (const [offset, expected] of [
      ['1', start], ['2', middle], ['range() / 2', middle],
      ['range() - 1', end], ['range() - 2', middle], ['range()', end], ['0', start],
    ]) {
      await evaluate(`go(${offset})`);
      await expectEdges(expected);
    }
    // The sign and bounds of actual DOM geometry, not transformed fake offsets.
    await evaluate('go(range())');
    assert.equal(await evaluate('Math.sign(strip.scrollLeft)'), direction === 'rtl' ? -1 : 1);
    assert.equal(await evaluate(`Math.abs(strip.scrollLeft) === range()`), true);
  }

  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`setup('${direction}', [201])`);
    assert.equal(await evaluate('range()'), 1);
    assert.deepEqual(await evaluate('edges()'), fits);
    await evaluate('go(1)');
    await afterLayout();
    assert.deepEqual(await evaluate('reports'), [fits]);
    await evaluate('strip.firstElementChild.style.width = "202px"');
    // Both edges can be within 1px even when total overflow exceeds 1px.
    await expectEdges([false, false, true]);
    await evaluate('go(0)');
    await expectEdges(start);
  }

  await evaluate('setup()');
  await afterLayout();
  assert.deepEqual(await evaluate('reports'), [fits]);
  await evaluate('addItem(40)');
  await expectEdges(start);
  await evaluate('strip.lastElementChild.remove()');
  await expectEdges(fits);
  // Newly inserted children must remain size-observed, not just measured on insertion.
  await evaluate('window.newChild = addItem(0)');
  await afterLayout();
  assert.deepEqual(await evaluate('edges()'), fits);
  await evaluate('newChild.style.width = "40px"');
  await expectEdges(start);
  await evaluate('newChild.style.width = "0px"');
  await expectEdges(fits);
  await evaluate('newChild.remove()');
  await afterLayout();
  await evaluate('strip.firstElementChild.style.width = "140px"');
  await expectEdges(start);
  await evaluate('strip.style.width = "250px"');
  await expectEdges(fits);
  await evaluate('strip.style.width = "240px"; strip.firstElementChild.style.width = "160px"');
  await expectEdges(start);
  // Resize the container via its parent, not a mutation on the strip or an ancestor attribute.
  await evaluate(`host.style.width = '240px'; strip.style.width = '100%';`);
  await afterLayout();
  await evaluate(`document.styleSheets[0].insertRule('#host { width: 270px !important; }');`);
  await expectEdges(fits);
  await evaluate('document.styleSheets[0].deleteRule(0)');
  await expectEdges(start);

  await evaluate('setup()');
  await afterLayout();
  await evaluate('strip.classList.add("wide-gap")');
  await expectEdges(start);
  await evaluate('strip.style.columnGap = "0px"');
  await expectEdges(fits);
  await evaluate('strip.style.paddingInlineStart = "12px"');
  await expectEdges(start);
  await evaluate('strip.style.paddingInlineStart = "0px"');
  await expectEdges(fits);

  // A viewport breakpoint may change only the gap, not any observed box.
  await evaluate('setup(); strip.classList.add("responsive-gap")');
  await afterLayout();
  for (const [width, expected] of [[800, start], [1200, fits]]) {
    await send('Emulation.setDeviceMetricsOverride', {width, height: 1600, deviceScaleFactor: 1, mobile: false});
    await expectEdges(expected);
  }

  await evaluate('setup("ltr", []); addItem(100, 500); strip.scrollTop = 50');
  await afterLayout();
  assert.equal(await evaluate('strip.scrollTop'), 50);
  assert.deepEqual(await evaluate('reports'), [fits], 'vertical-only overflow does not report');

  await evaluate('setup("ltr", [500]); go(150)');
  await expectEdges(middle);
  await evaluate('host.style.display = "none"; strip.firstElementChild.style.width = "100px"');
  await afterLayout();
  assert.deepEqual(await evaluate('edges()'), middle, 'retain state while hidden');
  await evaluate('host.style.display = ""');
  await expectEdges(fits);

  // Cleanup on a replaced ref and when just the observed subtree is removed.
  await evaluate(`setup('ltr', [500]); observer.disconnect(); go(150); strip.replaceChildren();`);
  await afterLayout();
  assert.deepEqual(await evaluate('reports'), [start], 'explicit disconnect stops reports');
  await evaluate('setup("rtl", [500]); host.remove()');
  await expectEdges(fits);
  await evaluate(`document.body.append(host); go(150); strip.style.width = '190px';`);
  await afterLayout();
  assert.deepEqual(await evaluate('reports'), [start, fits], 'detached target is no longer watched');

  // Optional Rust/WASM integration probe once the coordinator mounts the showcase example.
  if (process.env.USE_SCROLL_OVERFLOW_SHOWCASE_URL) {
    await send('Page.navigate', {url: process.env.USE_SCROLL_OVERFLOW_SHOWCASE_URL});
    await waitFor(`!!document.getElementById('scroll-overflow-filter-strip')`);
    await evaluate(`window.stripElement = () => document.getElementById('scroll-overflow-filter-strip');
      window.next = () => document.getElementById('scroll-overflow-next');
      window.previous = () => document.getElementById('scroll-overflow-previous');
      window.mask = () => getComputedStyle(stripElement()).maskImage;`);
    await waitFor(`stripElement()?.querySelectorAll('.astryx-token').length === 2`);
    assert.equal(await evaluate('mask()'), 'none');
    assert.equal(await evaluate('stripElement().tabIndex'), -1);
    const add = `document.getElementById('scroll-overflow-add-filter').click()`;
    for (let count = 3; count <= 7; count++) {
      await evaluate(add);
      await waitFor(`stripElement().querySelectorAll('.astryx-token').length === ${count}`);
    }
    await waitFor(`next() && !previous() && mask().includes('to left')`);
    await evaluate('stripElement().scrollLeft = (stripElement().scrollWidth - stripElement().clientWidth) / 2');
    await waitFor(`next() && previous() && mask().includes('100%')`);
    await evaluate(`previous().click()`);
    await waitFor(`next() && !previous() && mask().includes('to left')`);
    await evaluate(`document.getElementById('scroll-overflow-rtl').click()`);
    await waitFor(`stripElement().dir === 'rtl' && next() && !previous() && mask().includes('to right')`);
    await evaluate('stripElement().scrollLeft = -stripElement().scrollWidth');
    await waitFor(`!next() && previous() && mask().includes('to left')`);
    await evaluate(`previous().click()`);
    await waitFor(`next() && stripElement().scrollLeft > -stripElement().scrollWidth + stripElement().clientWidth`);
    for (let count = 6; count >= 1; count--) {
      await evaluate(`stripElement().querySelector('.astryx-token__remove').click()`);
      await waitFor(`stripElement().querySelectorAll('.astryx-token').length === ${count}`);
    }
    await waitFor(`mask() === 'none' && !next() && !previous() && stripElement().tabIndex === -1`);
    // The same Rust callback must keep publishing after returning to a fitting strip.
    for (let count = 2; count <= 7; count++) {
      await evaluate(add);
      await waitFor(`stripElement().querySelectorAll('.astryx-token').length === ${count}`);
    }
    await waitFor(`next() && !previous() && mask().includes('to right') && stripElement().tabIndex === 0`);
  }

  assert.deepEqual(exceptions, []);
  console.log('useScrollOverflow: native logical edges, tolerance, content changes, and cleanup');
});
