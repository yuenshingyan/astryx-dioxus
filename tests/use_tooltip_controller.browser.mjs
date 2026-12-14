// Offline contract tests of the actual hook controller; not a visual-parity capture.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';
import {inputStreamSources} from './internal/input_stream_sources.mjs';

const owners = [
  ...inputStreamSources,
  'src/private_attributes/layer_root.js', 'src/layer/layer_surface_press.js',
  'src/utils/trigger_focus.js', 'src/layer/gesture_counter.js',
  'src/layer/use_touch_trigger.js', 'src/tooltip/use_tooltip.js',
  'src/tooltip/standalone_tooltip.js',
];
const controller = (await Promise.all(owners.map(path => readFile(path, 'utf8')))).join('\n');
const styles = await readFile('assets/astryx.css', 'utf8');

await withTarget(async ({evaluate, send, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`document.head.appendChild(Object.assign(document.createElement('style'), {textContent: ${JSON.stringify(styles)}}));
    document.body.innerHTML = '<main dir="ltr" style="position:fixed;left:400px;top:400px;--spacing-1:4px;--spacing-2:8px"><div id="anchor" tabindex="0" style="width:140px;height:60px"><button id="child">Child</button></div><div id="tip" class="astryx-tooltip astryx-tooltip--component" popover="manual" role="tooltip">Help</div></main><button id="outside">Outside</button>'`);
  // Timer interception is local to the evaluated controller, not browser globals.
  // It proves scheduled delays and boundary behavior without wall-clock flakiness.
  await evaluate(`(() => {
    const jobs = new Map(); let sequence = 0, now = 0, receive;
    window.hookTest = {
      command(value) { const resolve = receive; receive = null; resolve(value); },
      delays() { return [...jobs.values()].map(job => job.at - now); },
      advance(ms) {
        now += ms;
        for (const [id, job] of [...jobs]) if (job.at <= now) { jobs.delete(id); job.fn(); }
      },
    };
    const tip = document.getElementById('tip');
    Object.assign(tip.dataset, {tooltipAnchor:'anchor', tooltipEnabled:'true', tooltipFocus:'auto',
      tooltipTouch:'auto', tooltipDelay:'200', tooltipHideDelay:'0', placement:'above', alignment:'center'});
    let first = true;
    const dioxus = {send() {}, recv: () => first ? (first = false, Promise.resolve('tip'))
      : new Promise(resolve => {receive = resolve;})};
    const setTimeout = (fn, ms) => { const id = ++sequence; jobs.set(id, {fn, at:now + Number(ms)}); return id; };
    const clearTimeout = id => jobs.delete(id);
    window.hookTest.done = (async () => { ${controller}\n })();
  })()`);
  const shown = () => evaluate(`document.getElementById('tip').matches(':popover-open')`);
  const command = async value => evaluate(`hookTest.command(${JSON.stringify(value)})`);
  const config = async values => evaluate(`Object.assign(document.getElementById('tip').dataset, ${JSON.stringify(values)})`);
  const pointer = async (type, target = 'anchor', pointerType = 'mouse') => evaluate(`document.getElementById(${JSON.stringify(target)}).dispatchEvent(new PointerEvent(${JSON.stringify(type)}, {bubbles:true, pointerType:${JSON.stringify(pointerType)}, pointerId:1, isPrimary:true, button:0}))`);
  const focus = async id => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:'Tab', code:'Tab', windowsVirtualKeyCode:9});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key:'Tab', code:'Tab', windowsVirtualKeyCode:9});
    await evaluate(`document.getElementById('outside').focus(); document.getElementById(${JSON.stringify(id)}).focus()`);
  };

  // Four placements x three alignments x two inherited directions, away from edges.
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`document.querySelector('main').dir = ${JSON.stringify(direction)}`);
    for (const placement of ['above', 'below', 'start', 'end']) {
      for (const alignment of ['start', 'center', 'end']) {
        await config({placement, alignment});
        await command('show');
        await evaluate(`document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))`);
        const geometry = await evaluate(`(() => {
          const tip = document.getElementById('tip'), anchor = document.getElementById('anchor');
          const a = anchor.getBoundingClientRect(), b = tip.getBoundingClientRect();
          return {a:{left:a.left,right:a.right,top:a.top,bottom:a.bottom,width:a.width,height:a.height},
            b:{left:b.left,right:b.right,top:b.top,bottom:b.bottom,width:b.width,height:b.height},
            direction:getComputedStyle(tip).direction};
        })()`);
        const {a, b} = geometry;
        const label = `${direction}/${placement}/${alignment}`;
        assert.equal(geometry.direction, direction, label);
        const vertical = ['above', 'below'].includes(placement);
        const before = vertical ? placement === 'above' : (placement === 'start') !== (direction === 'rtl');
        assert.ok(vertical ? (before ? b.bottom < a.top : b.top > a.bottom)
          : (before ? b.right < a.left : b.left > a.right), `placement: ${label}`);
        const actual = vertical ? b.left : b.top;
        const expected = alignment === 'center'
          ? (vertical ? a.left + (a.width - b.width) / 2 : a.top + (a.height - b.height) / 2)
          : vertical ? ((alignment === 'start') !== (direction === 'rtl') ? a.left : a.right - b.width)
            : alignment === 'start' ? a.top : a.bottom - b.height;
        assert.ok(Math.abs(actual - expected) < 2, `alignment: ${label}: ${actual} != ${expected}`);
        await command('hide');
      }
    }
  }

  await pointer('pointerover');
  assert.deepEqual(await evaluate('hookTest.delays()'), [200], 'default hover delay');
  await evaluate('hookTest.advance(199)');
  assert.equal(await shown(), false, 'closed before 200ms');
  await evaluate('hookTest.advance(1)');
  assert.equal(await shown(), true, 'open at 200ms');
  await pointer('pointerout');
  assert.deepEqual(await evaluate('hookTest.delays()'), [100], 'zero hideDelay has pinned hover bridge');
  await evaluate('hookTest.advance(100)');
  assert.equal(await shown(), false);

  await config({tooltipFocus:'auto'});
  await focus('anchor');
  assert.equal(await shown(), true, 'auto counts trigger itself');
  await command('hide');
  await evaluate(`document.getElementById('anchor').tabIndex = -1`);
  await focus('child');
  assert.equal(await shown(), false, 'auto excludes descendant of currently nonfocusable trigger');
  await evaluate(`document.getElementById('anchor').tabIndex = 0`);
  await focus('child');
  assert.equal(await shown(), true, 'auto rechecks roving trigger when focus arrives');
  await evaluate(`document.getElementById('anchor').tabIndex = -1; document.getElementById('outside').focus()`);
  assert.deepEqual(await evaluate('hookTest.delays()'), [0], 'default focus hide is scheduled without delay even after roving tabindex changes');
  await evaluate('hookTest.advance(0)');
  assert.equal(await shown(), false);
  await config({tooltipFocus:'always'});
  await focus('child');
  assert.equal(await shown(), true, 'always counts descendant of nonfocusable trigger');
  await command('hide');
  await config({tooltipFocus:'never'});
  await focus('anchor');
  assert.equal(await shown(), false, 'never excludes trigger focus');
  await focus('child');
  assert.equal(await shown(), false, 'never excludes descendant focus');

  const tap = async target => {
    await pointer('pointerdown', target, 'touch');
    await pointer('pointerup', target, 'touch');
    await evaluate(`document.getElementById(${JSON.stringify(target)}).dispatchEvent(new MouseEvent('click', {bubbles:true}))`);
  };
  await config({tooltipTouch:'auto'});
  await tap('anchor');
  assert.equal(await shown(), true, 'auto opens nonaction trigger');
  await command('hide');
  await tap('child');
  assert.equal(await shown(), false, 'auto leaves nested enabled action alone');
  await evaluate(`document.getElementById('anchor').setAttribute('role', 'button')`);
  await tap('anchor');
  assert.equal(await shown(), false, 'auto leaves semantic action alone');
  await evaluate(`document.getElementById('anchor').setAttribute('aria-disabled', 'true')`);
  await tap('anchor');
  assert.equal(await shown(), true, 'aria-disabled semantic action has no action');
  await command('hide');
  await evaluate(`document.getElementById('anchor').removeAttribute('aria-disabled'); document.getElementById('child').setAttribute('aria-disabled', 'true')`);
  await tap('child');
  assert.equal(await shown(), true, 'aria-disabled native control has no action');
  await command('hide');
  await evaluate(`document.getElementById('child').removeAttribute('aria-disabled')`);
  await config({tooltipTouch:'tap'});
  await tap('child');
  assert.equal(await shown(), true, 'tap overrides working native action');
  await tap('child');
  assert.equal(await shown(), false, 'second completed tap closes without intervening scroll');
  await config({tooltipTouch:'none'});
  await tap('anchor');
  assert.equal(await shown(), false, 'none excludes semantic control tap');
  await evaluate(`document.getElementById('anchor').removeAttribute('role')`);
  await tap('anchor');
  assert.equal(await shown(), false, 'none excludes nonaction tap');
  await command('dispose');
  await evaluate('hookTest.done');
  assert.deepEqual(exceptions, []);
  console.log('useTooltip closure: geometry matrix, timer boundaries, focus gate and completed tap policies passed');
});
