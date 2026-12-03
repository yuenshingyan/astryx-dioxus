import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8230'});
  const nav = "document.getElementById('workspace-side-nav')";
  await waitFor(`${nav}?.querySelector('[aria-current=page]')`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'navigation' && node.name?.value === 'Workspace navigation'));
  const geometry = await evaluate(`(() => {
    const rail = ${nav};
    const [top, scroll, bottom] = [...rail.children];
    const zones = [top.firstElementChild, document.getElementById('workspace-side-nav-top-content'),
      document.getElementById('workspace-side-nav-footer'), bottom.querySelector('.astryx-side-nav__footer-icons')];
    const before = zones.map(zone => zone.getBoundingClientRect().y);
    const childBefore = scroll.firstElementChild.getBoundingClientRect().y;
    scroll.scrollTop = scroll.scrollHeight;
    return {width: rail.clientWidth, offset: scroll.scrollTop,
      fixed: zones.every((zone, i) => zone.getBoundingClientRect().y === before[i]),
      childrenMoved: scroll.firstElementChild.getBoundingClientRect().y < childBefore,
      placements: [top.contains(zones[1]), bottom.contains(zones[2]), bottom.contains(zones[3])],
      sizes: [...bottom.querySelectorAll('button')].map(button => button.dataset.size)};
  })()`);
  assert.equal(geometry.width, 260);
  assert.ok(geometry.offset > 0 && geometry.fixed && geometry.childrenMoved,
    'only children scroll; header, topContent, footer and footerIcons stay stationary');
  assert.deepEqual(geometry.placements, [true, true, true]);
  assert.deepEqual(geometry.sizes, ['sm', 'lg'], 'footer icon controls inherit sm unless explicitly sized');
  assert.deepEqual(exceptions, []);
  console.log('SideNav: named landmark, independent middle scroll and footer sizing passed');
});
