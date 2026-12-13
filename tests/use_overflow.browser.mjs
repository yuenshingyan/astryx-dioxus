import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

// Load the same browser module imported by the Rust hook, without needing a
// showcase route. This host owns its DOM and renders from the reported count.
const source = await readFile(new URL('../src/hooks/use_overflow/dom.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;
const computation = await readFile(new URL('../src/hooks/compute_overflow.js', import.meta.url));
const computationUrl = `data:text/javascript;base64,${computation.toString('base64')}`;

await withTarget(async ({evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {OverflowController} = await import(${JSON.stringify(moduleUrl)});
    const {getSingleLineFit} = await import(${JSON.stringify(computationUrl)});
    const fitSingleRow = getSingleLineFit();
    const labels = ['Alpha', 'Beta', 'Gamma'];
    const widths = [48, 34, 26];
    const button = (label, width) => {
      const element = document.createElement('button');
      element.textContent = label;
      element.style.cssText = 'flex:none;box-sizing:border-box;padding:0;border:0;overflow:hidden;width:' + width + 'px';
      return element;
    };
    window.fixture = ({width, observeParent = false, fromStart = false, gap = 0, floor = 0, indicator = false}) => {
      document.body.replaceChildren();
      const parent = document.createElement('div');
      parent.style.cssText = 'box-sizing:content-box;width:' + width + 'px;padding-inline:16px;border:4px solid';
      const visible = document.createElement('div');
      visible.style.cssText = 'display:flex;width:' + (observeParent ? 'max-content' : '100%') + ';gap:' + gap + 'px';
      const measure = document.createElement('div');
      measure.inert = true;
      measure.setAttribute('aria-hidden', 'true');
      measure.style.cssText = 'position:absolute;visibility:hidden;display:flex;width:max-content';
      measure.append(...labels.map((label, index) => button(label, widths[index])));
      if (indicator) {
        const last = button('+3 more', 22);
        last.dataset.overflowIndicator = '';
        measure.append(last);
      }
      parent.append(visible, measure);
      document.body.append(parent);
      const reports = [];
      function render(count) {
        const hasOverflow = count < labels.length;
        visible.dataset.count = count;
        const indices = fromStart ? labels.slice(labels.length - count) : labels.slice(0, count);
        const nodes = indices.map(label => button(label, measure.children[labels.indexOf(label)].offsetWidth));
        if (indicator && hasOverflow) {
          const trigger = button('+' + (labels.length - count) + ' more', 22);
          if (fromStart) nodes.unshift(trigger);
          else nodes.push(trigger);
        }
        visible.replaceChildren(...nodes);
        return {visibleCount: count, hasOverflow};
      }
      render(labels.length);
      const controller = new OverflowController(count => reports.push(render(count)), fitSingleRow);
      controller.configure(labels.length, gap, floor, fromStart, observeParent);
      if (fromStart) {
        controller.attachMeasure(measure);
        controller.attachContainer(visible);
      } else {
        controller.attachContainer(visible);
        controller.attachMeasure(measure);
      }
      window.current = {controller, parent, visible, measure, reports};
    };
  })()`);

  const expectItems = async expected => {
    const texts = 'Array.from(current.visible.children, child => child.textContent)';
    await waitFor(`JSON.stringify(${texts}) === ${JSON.stringify(JSON.stringify(expected))}`);
    assert.deepEqual(await evaluate(texts), expected);
  };
  const setup = async options => {
    await evaluate(`window.current?.controller.disconnect(); fixture(${JSON.stringify(options)})`);
  };

  // Self uses the visible width, not the padded parent or its wider content box.
  await setup({width: 108});
  await evaluate("current.visible.style.width = '82px'");
  await expectItems(['Alpha', 'Beta']); // 48 + 34: exact zero-gap boundary, default end
  await evaluate("current.visible.style.width = '20px'");
  await expectItems([]); // default floor is zero
  await setup({width: 82, gap: 8});
  await expectItems(['Alpha']); // a nonzero pixel gap changes the fit
  await setup({width: 20, floor: 2});
  await expectItems(['Alpha', 'Beta']);
  assert.ok(await evaluate('current.visible.scrollWidth > current.visible.clientWidth'), 'the minimum can overhang');

  await setup({width: 82, fromStart: true});
  await expectItems(['Beta', 'Gamma']); // keep the suffix in original DOM order

  await setup({width: 82, observeParent: true});
  await expectItems(['Alpha', 'Beta']); // border and padding do not count as available space
  assert.equal(await evaluate('current.parent.offsetWidth'), 122);
  await evaluate("current.parent.style.width = '50px'");
  await expectItems(['Alpha']);
  assert.equal(await evaluate('current.visible.offsetWidth'), 48, 'the visible row is still content-sized');
  await evaluate("current.parent.style.width = '108px'");
  await expectItems(['Alpha', 'Beta', 'Gamma']); // grow-back cannot be driven by the already-collapsed width

  await setup({width: 82, indicator: true});
  await expectItems(['Alpha', '+2 more']); // same width as the zero-gap case, with indicator space reserved
  assert.deepEqual(await evaluate(`({
    entries: Array.from(current.measure.children, node => [node.textContent, node.hasAttribute('data-overflow-indicator')]),
    hidden: getComputedStyle(current.measure).visibility,
    inert: current.measure.inert,
    ariaHidden: current.measure.getAttribute('aria-hidden'),
    indicatorWidth: current.measure.lastElementChild.offsetWidth,
  })`), {
    entries: [['Alpha', false], ['Beta', false], ['Gamma', false], ['+3 more', true]],
    hidden: 'hidden', inert: true, ariaHidden: 'true', indicatorWidth: 22,
  });
  await evaluate("current.parent.style.width = '108px'");
  await expectItems(['Alpha', 'Beta', 'Gamma']);
  assert.equal(await evaluate('current.measure.children.length'), 4, 'the sizing indicator remains when everything fits');
  // Check each change after delivery and settling. The callback history catches
  // transient counts that polling only the final DOM would miss.
  const settle = () => evaluate(`(async () => {
    for (let frame = 0; frame < 4; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
    }
  })()`);
  const assertReports = async (expected, message) => {
    await settle();
    assert.deepEqual(await evaluate('current.reports'), expected, message);
  };
  const all = {visibleCount: 3, hasOverflow: false};
  const folded = {visibleCount: 2, hasOverflow: true};

  await setup({width: 104, indicator: true});
  await evaluate(`
    Object.assign(current.measure.style, {width: '200px', height: '100px', alignItems: 'flex-start'});
    Object.assign(current.visible.style, {height: '20px', alignItems: 'flex-start', overflow: 'hidden'});
  `);
  await assertReports([folded], 'initial measured result');
  await evaluate("current.visible.style.width = '108px'");
  await assertReports([folded, all], 'container grow-back publishes one result');
  await evaluate("current.visible.style.width = '104px'");
  await assertReports([folded, all, folded], 'container shrink publishes one result');
  await expectItems(['Alpha', 'Beta', '+1 more']);

  // Gamma is not rendered in the visible row. Its hidden sizing copy changes
  // width without resizing the visible or measurement box or changing the sizing child list.
  const gamma = 'current.measure.children[2]';
  const boxWidths = '[current.visible.offsetWidth, current.measure.offsetWidth]';
  await evaluate(`${gamma}.style.width = '22px'`);
  assert.deepEqual(await evaluate(boxWidths), [104, 200]);
  await assertReports([folded, all, folded, all], 'measured child shrink publishes one result');
  await expectItems(['Alpha', 'Beta', 'Gamma']);

  await evaluate(`current.visible.style.height = '1px'; ${gamma}.style.height = '80px'`);
  assert.deepEqual(await evaluate(boxWidths), [104, 200]);
  assert.equal(await evaluate(`${gamma}.offsetHeight`), 80);
  assert.ok(await evaluate('current.visible.scrollHeight > current.visible.clientHeight'), 'vertical overflow exists');
  assert.ok(await evaluate('current.visible.scrollWidth === current.visible.clientWidth'), 'horizontal overflow does not');
  await assertReports([folded, all, folded, all], 'height-only changes do not publish any result');
  await expectItems(['Alpha', 'Beta', 'Gamma']);

  await evaluate(`${gamma}.style.width = '26px'`);
  assert.deepEqual(await evaluate(boxWidths), [104, 200]);
  await assertReports([folded, all, folded, all, folded], 'measured child growth publishes one result');
  await expectItems(['Alpha', 'Beta', '+1 more']);

  await evaluate('current.controller.disconnect()');
  assert.deepEqual(exceptions, []);
  console.log('useOverflow: fit, observation targets, width-only updates and stable resize transitions passed');
});
