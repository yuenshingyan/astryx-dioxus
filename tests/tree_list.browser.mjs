import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8291'});
  const tree = "document.querySelector('#tree-list-examples [role=tree]')";
  const row = label => `${tree}.querySelector('[aria-label="${label}"]')`;
  const isFocused = label => `document.activeElement === ${row(label)}`;
  const city = label => `document.querySelector('[aria-label="Cities"] [aria-label="${label}"]')`;
  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code:key, windowsVirtualKeyCode});
  };
  await waitFor(tree);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const {nodes} = await send('Accessibility.getFullAXTree');
  const projectTree = nodes.find(node => !node.ignored && node.role?.value === 'tree' && node.name?.value === 'Project files');
  assert.ok(projectTree, 'Project files has an accessible tree');
  // Catalog trees can expose another Button.tsx; only this tree's branch is collapsed.
  const nodesById = new Map(nodes.map(node => [node.nodeId, node]));
  const descendants = node => (node.childIds ?? []).flatMap(id => {
    const child = nodesById.get(id);
    assert.ok(child, `AX child ${id} is present`);
    return [child, ...descendants(child)];
  });
  const projectItems = descendants(projectTree).filter(node => !node.ignored && node.role?.value === 'treeitem');
  assert.ok(projectItems.some(node => node.name?.value === 'App.tsx'), 'expanded Project files children are exposed');
  assert.ok(!projectItems.some(node => node.name?.value === 'Button.tsx'), 'collapsed Project files children are excluded');
  // Tab starts on the first enabled city and on the selected nested project row.
  for (const [heading, stop] of [['h3', city('El Paso')], ['h2', row('App.tsx')]]) {
    await waitFor(`${stop}?.tabIndex === 0`);
    assert.equal(await evaluate(`${stop}.closest('[role=tree]').querySelectorAll('[tabindex="0"]').length`), 1);
    await evaluate(`(() => {
      const heading = document.querySelector('#tree-list-examples ${heading}');
      heading.tabIndex = -1;
      heading.focus();
    })()`);
    await key('Tab', 9);
    await waitFor(`document.activeElement === ${stop}`);
  }
  await key('Home', 36);
  await waitFor(isFocused('src'));
  assert.equal(await evaluate(`${row('src')}.tabIndex`), 0);
  assert.equal(await evaluate(`${row('App.tsx')}.tabIndex`), -1);
  await key('ArrowRight', 39);
  await waitFor(isFocused('components'));
  await key('ArrowRight', 39);
  await waitFor(`${row('components')}.getAttribute('aria-expanded') === 'true'`);
  await key('ArrowDown', 40);
  await waitFor(isFocused('Button.tsx'));
  await key('Enter', 13);
  await waitFor(`${row('Button.tsx')}.getAttribute('aria-selected') === 'true'`);
  await evaluate(`${tree}.dir = 'rtl'`);
  await key('ArrowRight', 39);
  await waitFor(isFocused('components'));
  await key('ArrowRight', 39);
  await waitFor(`${row('components')}.getAttribute('aria-expanded') === 'false'`);
  assert.equal(await evaluate(`${row('Button.tsx')}.getClientRects().length`), 0);
  assert.equal(await evaluate(`${tree}.querySelectorAll('[tabindex="0"]').length`), 1);
  await key('End', 35);
  await waitFor(isFocused('README.md'));
  await key('b', 66); // Button.tsx is hidden by its collapsed parent.
  assert.ok(await evaluate(isFocused('README.md')));

  // An items update can collapse an ancestor without first moving focus via a row click.
  const toggleSource = `document.querySelector('#tree-list-examples button')`;
  await evaluate(`${row('components')}.querySelector('.astryx-tree-list__row').click()`);
  await waitFor(`${row('components')}.getAttribute('aria-expanded') === 'true'`);
  await evaluate(`${row('Button.tsx')}.focus()`);
  await waitFor(isFocused('Button.tsx'));
  await evaluate(`${toggleSource}.click()`);
  await waitFor(`${row('src')}.getAttribute('aria-expanded') === 'false' && ${isFocused('src')}`);
  assert.equal(await evaluate(`${row('src')}.tabIndex`), 0);
  assert.equal(await evaluate(`${row('Button.tsx')}.tabIndex`), -1);
  assert.equal(await evaluate(`${tree}.querySelectorAll('[tabindex="0"]').length`), 1);
  await evaluate(`${toggleSource}.click()`);
  await waitFor(`${row('Button.tsx')}.getClientRects().length > 0`);
  assert.equal(await evaluate(`${row('Button.tsx')}.getAttribute('aria-selected')`), 'true');
  await evaluate(`${row('Button.tsx')}.focus(); ${toggleSource}.focus(); ${toggleSource}.click()`);
  await waitFor(`${row('src')}.getAttribute('aria-expanded') === 'false'`);
  assert.ok(await evaluate(`document.activeElement === ${toggleSource}`));

  const focusCity = label => waitFor(`document.activeElement === ${city(label)}`);
  await evaluate(`${city('El Paso')}.focus()`);
  // The key buffer is isolated per tree: the earlier 'b' cannot pollute this match.
  await key('e', 69);
  await focusCity('Évora');
  await key('e', 69);
  await focusCity('El Paso'); // Disabled Essen does not participate in cycling.
  await key('é', 69);
  await focusCity('Évora');
  // Verify that a different prefix is accepted after the documented reset interval.
  await new Promise(resolve => setTimeout(resolve, 550));
  await key('o', 79);
  await key('d', 68);
  await focusCity('Odense');
  const namedRow = (name, label) => `document.querySelector('[role="tree"][aria-label="${name}"] [role="treeitem"][aria-label="${label}"]')`;
  const advanced = namedRow('Interactive settings', 'Advanced');
  await evaluate(`${advanced}.focus()`);
  await key('Enter', 13);
  await waitFor(`${advanced}.getAttribute('aria-selected') === 'true'`);
  await key('ArrowDown', 40);
  await waitFor(`document.activeElement === ${namedRow('Interactive settings', 'Documentation')}`);
  await key('Enter', 13);
  await waitFor("location.hash === '#tree-list-documentation'");
  assert.equal(await evaluate(`${namedRow('Navigation tree', 'About')}.getAttribute('aria-selected')`), 'true');

  const setMotion = async (isTouch, preference) => {
    await send('Emulation.setTouchEmulationEnabled', {enabled: isTouch, maxTouchPoints: 1});
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: preference}]});
    await waitFor(`matchMedia('(pointer: ${isTouch ? 'coarse' : 'fine'})').matches`);
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())))');
  };
  const toggleAndSample = () => evaluate(`new Promise(resolve => {
    const root = ${tree};
    const branch = ${row('src')};
    const following = ${row('README.md')}.querySelector(':scope > .astryx-tree-list__row');
    const group = branch.querySelector(':scope > [role="group"]');
    const button = ${toggleSource};
    const top = element => element.getBoundingClientRect().top - root.getBoundingClientRect().top;
    const originalHeight = root.getBoundingClientRect().height;
    const originalFollowing = top(following);
    const originalButton = top(button);
    const commit = new MutationObserver(() => {
      commit.disconnect();
      // Sample after the component's observer, without racing the animation clock.
      queueMicrotask(() => {
        const groupFade = group.getAnimations().find(animation =>
          animation.effect.getKeyframes().some(frame => 'opacity' in frame));
        const rowTravel = following.getAnimations().find(animation =>
          animation.effect.getKeyframes().some(frame => 'translate' in frame));
        const chevron = branch.querySelector(':scope > .astryx-tree-list__row > .astryx-tree-list__marker > svg');
        const chevronTurn = chevron.getAnimations().find(animation =>
          animation.effect.getKeyframes().some(frame => 'transform' in frame));
        const motions = [groupFade, rowTravel, chevronTurn].filter(Boolean);
        for (const animation of motions) {
          animation.pause();
          animation.currentTime = 0;
        }
        const result = {
          opacity: groupFade?.effect.getKeyframes().map(frame => Number(frame.opacity)) ?? [],
          fadeDuration: groupFade?.effect.getTiming().duration ?? 0,
          isGliding: Boolean(rowTravel),
          coordinatedTiming: motions.map(animation => {
            const {duration, easing} = animation.effect.getTiming();
            return {duration, easing};
          }),
          chevronAngles: chevronTurn?.effect.getKeyframes().map(frame => frame.transform) ?? [],
          isInert: group.inert,
          rowShift: top(following) - originalFollowing,
          outsideShift: top(button) - originalButton,
          heightChange: root.getBoundingClientRect().height - originalHeight,
        };
        if (rowTravel) {
          for (const animation of motions) {
            animation.currentTime = Number(animation.effect.getTiming().duration) / 2;
          }
          result.midpointShift = top(following) - originalFollowing;
          result.midpointOpacity = Number(getComputedStyle(group).opacity);
          result.midpointOutsideShift = top(button) - originalButton;
        }
        for (const animation of root.getAnimations({subtree: true})) animation.finish();
        resolve(result);
      });
    });
    commit.observe(branch, {attributes: true, attributeFilter: ['aria-expanded']});
    button.click();
  })`);
  const assertOutsideSnaps = ({outsideShift, heightChange}) => {
    assert.notEqual(heightChange, 0);
    assert.ok(Math.abs(outsideShift - heightChange) < 1, {outsideShift, heightChange});
  };
  await setMotion(true, 'no-preference');
  await evaluate(`${tree}.style.setProperty('--duration-medium', '600ms');
    ${tree}.style.setProperty('--ease-move', 'linear')`);
  for (const [opacity, isInert] of [[[0, 1], false], [[1, 0], true]]) {
    const sample = await toggleAndSample();
    assert.deepEqual(sample.opacity, opacity);
    assert.equal(sample.isInert, isInert);
    assert.equal(sample.isGliding, true);
    assert.equal(sample.coordinatedTiming.length, 3, 'group, following row and chevron all animate');
    assert.deepEqual(sample.coordinatedTiming, Array(3).fill({duration: 600, easing: 'linear'}),
      'children, following rows and chevron share the caller-scoped medium glide tokens');
    assert.deepEqual(sample.chevronAngles, isInert
      ? ['rotate(90deg)', 'rotate(0deg)'] : ['rotate(0deg)', 'rotate(90deg)']);
    assert.ok(Math.abs(sample.rowShift) < 1);
    assert.ok(sample.midpointOpacity > 0 && sample.midpointOpacity < 1, 'children paint a partial fade');
    assert.ok(sample.midpointShift / sample.heightChange > 0 &&
      sample.midpointShift / sample.heightChange < 1, 'following row travels between its old and new positions');
    assert.ok(Math.abs(sample.midpointOutsideShift - sample.heightChange) < 1,
      'content outside the unhandled tree is already at its final position mid-glide');
    assertOutsideSnaps(sample);
    await waitFor(`!${tree}.querySelector('[data-tree-list-exiting]')`);
  }
  await evaluate(`${tree}.style.removeProperty('--duration-medium');
    ${tree}.style.removeProperty('--ease-move')`);
  await setMotion(true, 'reduce');
  for (const [opacity, isInert] of [[[0, 1], false], [[1, 0], true]]) {
    const sample = await toggleAndSample();
    assert.deepEqual(sample.opacity, opacity);
    assert.equal(sample.fadeDuration, 200);
    assert.equal(sample.isInert, isInert);
    assert.equal(sample.isGliding, false);
    assert.ok(Math.abs(sample.rowShift - sample.heightChange) < 1);
    assertOutsideSnaps(sample);
    await waitFor(`!${tree}.querySelector('[data-tree-list-exiting]')`);
  }
  await setMotion(false, 'no-preference');
  const mouse = await toggleAndSample();
  assert.deepEqual(mouse.opacity, []);
  assert.equal(mouse.isGliding, false);
  assert.ok(Math.abs(mouse.rowShift - mouse.heightChange) < 1);
  assertOutsideSnaps(mouse);
  assert.deepEqual(exceptions, []);
  console.log('TreeList: keyboard, catalog interactions, and tree-local disclosure motion passed');
});
