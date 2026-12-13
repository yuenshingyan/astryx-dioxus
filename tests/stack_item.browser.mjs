import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

function watchScrollResources() {
  const ids = new Set(['stack-item-scroll', 'stack-item-scroll-default', 'stack-item-scroll-span']);
  const mutations = new WeakMap();
  const signals = new WeakMap();
  window.MutationObserver = class extends window.MutationObserver {
    observe(target, options) {
      super.observe(target, options);
      if (!ids.has(target.id)) return;
      if (!mutations.has(target)) mutations.set(target, new Set());
      mutations.get(target).add(this);
      this.stackItemRoot = target;
    }
    disconnect() {
      mutations.get(this.stackItemRoot)?.delete(this);
      super.disconnect();
    }
  };
  const add = EventTarget.prototype.addEventListener;
  EventTarget.prototype.addEventListener = function (type, callback, options) {
    // The root load listener shares its abort signal with the other measurement listeners.
    if (ids.has(this.id) && type === 'load' && options?.signal) {
      if (!signals.has(this)) signals.set(this, new Set());
      signals.get(this).add(options.signal);
    }
    return add.call(this, type, callback, options);
  };
  window.stackItemScrollResources = (root, child = root.firstElementChild) => {
    const resize = document[Symbol.for('astryx.dioxus.sharedResizeObserver')]?.callbacks;
    const resizeCount = el => [...(resize?.get(el)?.values() ?? [])].reduce((sum, count) => sum + count, 0);
    return [mutations.get(root)?.size ?? 0,
      [...(signals.get(root) ?? [])].filter(signal => !signal.aborted).length,
      resizeCount(root), resizeCount(child)];
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `(${watchScrollResources.toString()})()`});
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8115'});
  await waitFor('!!document.getElementById("stack-item-scroll")');
  const announced = async id => {
    const {root} = await send('DOM.getDocument', {depth: 0});
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: `#${id}`});
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return [node?.role?.value, node?.name?.value ?? ''];
  };
  assert.deepEqual(await evaluate(`['showcase','fill'].map(id => [...document.getElementById('stack-item-'+id).children].map(item => getComputedStyle(item).flexGrow))`), [['0','1','0'],['0','1']]);
  assert.deepEqual(await evaluate(`['showcase','fill','source-example'].map(id => {
    const root = document.getElementById('stack-item-'+id);
    const width = [...root.children].reduce((sum,item) => sum + item.getBoundingClientRect().width, 0);
    return Math.abs(width + (root.children.length - 1) * parseFloat(getComputedStyle(root).columnGap) - root.getBoundingClientRect().width) <= 1;
  })`), [true,true,true]);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('stack-item-source-example');
    return [...row.children].map(item => [item.textContent, getComputedStyle(item).flexShrink]);
  })()`), [['Logo','0'], ['Content','1'], ['Actions','0']]);
  assert.deepEqual(await evaluate(`(() => {
    const parent = document.getElementById('stack-item-align');
    const {left, right} = parent.getBoundingClientRect();
    const [unwrapped, start, center, end, stretch] = [...parent.children].map(el => el.getBoundingClientRect());
    const close = (a, b) => Math.abs(a - b) <= 1;
    return [close(unwrapped.left + unwrapped.right, left + right), close(start.left, left),
      close(center.left + center.right, left + right), close(end.right, right),
      close(stretch.left, left) && close(stretch.right, right)];
  })()`), [true,true,true,true,true]);
  await waitFor('document.querySelectorAll("[data-stack-item-mounted=true]").length >= 3');
  assert.deepEqual(await evaluate(`(() => {
    const roots = [...document.querySelectorAll('[data-stack-item-mounted=true]')];
    window.stackItemMountedRoots = roots;
    return roots.map(root => [root.id, root.localName, root.classList.contains('astryx-stack-item'),
      root.children.length, root.firstElementChild?.textContent]);
  })()`), [
    ['stack-item-scroll', 'div', true, 1, 'Content'],
    ['stack-item-scroll-span', 'span', true, 1, 'Wide content'],
    ['stack-item-scroll-article', 'article', true, 1, 'Native article'],
  ]);
  const assertSameMountedRoots = async () => assert.equal(await evaluate(`
    window.stackItemMountedRoots.every(root => root === document.getElementById(root.id))
  `), true, 'overflow changes must not replace a mounted root');
  const click = suffix => evaluate(`document.getElementById('stack-item-toggle-${suffix}').click()`);
  const scrollRoot = `document.getElementById('stack-item-scroll')`;
  const hasGroupName = (id, name) => `(() => {
    const root = document.getElementById('stack-item-scroll${id}');
    return root?.getAttribute('role') === 'group' && root.getAttribute('aria-label') === ${JSON.stringify(name)};
  })()`;
  await waitFor(hasGroupName('', 'Contenu'));
  await waitFor(hasGroupName('-explicit', 'Content'));
  await waitFor(hasGroupName('-span', 'Wide items'));
  await assertSameMountedRoots();
  assert.deepEqual(await announced('stack-item-scroll'), ['group', 'Contenu']);
  assert.deepEqual(await announced('stack-item-scroll-explicit'), ['group', 'Content']);
  assert.deepEqual(await announced('stack-item-scroll-span'), ['group', 'Wide items']);
  await click('locale');
  await waitFor(hasGroupName('', 'Content'));
  assert.deepEqual(await announced('stack-item-scroll'), ['group', 'Content']);
  assert.deepEqual(await announced('stack-item-scroll-explicit'), ['group', 'Content']);
  assert.deepEqual(await announced('stack-item-scroll-span'), ['group', 'Wide items']);
  await assertSameMountedRoots();
  await click('locale');
  await waitFor(hasGroupName('', 'Contenu'));
  assert.deepEqual(await evaluate(`['stack-item-scroll', 'stack-item-scroll-span'].map((id, axis) => {
    const item = document.getElementById(id);
    const css = getComputedStyle(item);
    const dimension = axis === 0 ? 'height' : 'width';
    return [css.minWidth, css.minHeight, css.overflow, item.hasAttribute('tabindex'),
      item.getBoundingClientRect()[dimension] === item.parentElement.getBoundingClientRect()[dimension]];
  })`), Array(2).fill(['0px', '0px', 'auto', false, true]));
  assert.deepEqual(await evaluate(`(() => {
    const item = document.getElementById('stack-item-scroll-span');
    item.scrollLeft = 30;
    return [item.localName, item.getAttribute('aria-label'), item.scrollLeft, item.hasAttribute('tabindex')];
  })()`), ['span', 'Wide items', 30, false]);
  assert.deepEqual(await evaluate(`(() => {
    const item = document.getElementById('stack-item-scroll-article');
    item.scrollTop = 30;
    return [item.localName, item.getAttribute('role'), item.getAttribute('aria-label'), item.scrollTop];
  })()`), ['article', null, null, 30]);
  assert.deepEqual(await announced('stack-item-scroll-article'), ['article', '']);
  assert.equal(await evaluate(`(() => {const item=document.getElementById('stack-item-scroll'); item.scrollTop=30; return item.scrollTop;})()`), 30);
  await click('overflow');
  const hasNoGeneratedSemantics = `!${scrollRoot}.hasAttribute('role') && !${scrollRoot}.hasAttribute('aria-label')`;
  await waitFor(hasNoGeneratedSemantics);
  await assertSameMountedRoots();
  await click('overflow');
  await waitFor(hasGroupName('', 'Contenu'));
  await assertSameMountedRoots();

  const active = root => `stackItemScrollResources(${root}).join() === '1,1,1,1'`;
  const released = capture => `stackItemScrollResources(...${capture}).every(count => count === 0)`;
  const spanRoot = `document.getElementById('stack-item-scroll-span')`;
  const assertDefaultDoesNotScroll = async () => assert.deepEqual(await evaluate(`(() => {
    const item = document.getElementById('stack-item-scroll-default');
    const css = getComputedStyle(item);
    item.scrollTop = 30;
    return [css.minWidth, css.minHeight, css.overflow, item.scrollHeight > item.clientHeight,
      item.clientHeight === item.parentElement.clientHeight, item.scrollTop,
      item.hasAttribute('data-astryx-item-scroll'), item.hasAttribute('role'),
      stackItemScrollResources(item)];
  })()`), ['0px', '0px', 'visible', true, true, 0, false, false, [0, 0, 0, 0]],
  'omitted is_scrollable leaves overflowing fill content unscrollable and unobserved');
  await assertDefaultDoesNotScroll();
  assert.equal(await evaluate(active(scrollRoot)), true, 'one lease on each resource');
  await evaluate(`window.stackItemBeforeDisable = [${scrollRoot}, ${scrollRoot}.firstElementChild]`);
  await click('scrollable');
  await waitFor(`${hasNoGeneratedSemantics} && !${scrollRoot}.hasAttribute('data-astryx-item-scroll')`);
  await waitFor(released('window.stackItemBeforeDisable'));
  assert.equal(await evaluate(`getComputedStyle(${scrollRoot}).overflow`), 'visible');
  assert.equal(await evaluate(active(spanRoot)), true, 'disabling does not release the span leases');

  await click('scrollable');
  await waitFor(hasGroupName('', 'Contenu'));
  assert.equal(await evaluate(active(scrollRoot)), true, 're-enable acquires one fresh lease');
  await evaluate(`window.stackItemBeforeUnmount = [${scrollRoot}, ${scrollRoot}.firstElementChild]`);
  await click('present');
  await waitFor(`!${scrollRoot} && ${released('window.stackItemBeforeUnmount')}`);
  assert.equal(await evaluate(active(spanRoot)), true, 'unmounting does not release the span leases');
  assert.deepEqual(await announced('stack-item-scroll-span'), ['group', 'Wide items']);

  await click('present');
  await waitFor(hasGroupName('', 'Contenu'));
  await waitFor(`${scrollRoot}.dataset.stackItemMounted === 'true'`);
  assert.equal(await evaluate(`${scrollRoot} !== window.stackItemBeforeUnmount[0] && ${active(scrollRoot)}`), true);
  await assertDefaultDoesNotScroll();
  assert.equal(exceptions.length,0);
  console.log('StackItem: named layouts, mounted roots, both scroll axes, locale precedence, and subscription cleanup passed');
});
