import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8153'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const basicLink = '#featured-card-basic a[href="#changelog"]';
  const releaseLink = '#featured-card-release a[href="#release"]';
  const informativeImage = '#featured-card-informative img';
  const decorativeImage = '#featured-card-rtl img';
  await waitFor(`${query(informativeImage)}?.naturalWidth > 0 && ${query(decorativeImage)}?.naturalWidth > 0`);

  const {root} = await send('DOM.getDocument');
  const axNode = async selector => {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    assert.ok(nodeId, `Missing ${selector}`);
    const {nodes: [node]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return node;
  };
  const assertAccessible = async (selector, role, name) => {
    const node = await axNode(selector);
    assert.equal(node.ignored, false, selector);
    assert.equal(node.role?.value, role, selector);
    assert.equal(node.name?.value, name, selector);
  };

  // Content contracts only: these DOM assertions are not a visual comparison.
  const cardContent = async selector => evaluate(`(() => {
    const card = ${query(selector)};
    const body = card.querySelector('.astryx-top-nav-mega-menu-featured-card__body');
    const title = body.querySelector('.astryx-top-nav-mega-menu-featured-card__title');
    const description = body.querySelector('.astryx-top-nav-mega-menu-featured-card__description');
    const link = body.querySelector('a');
    return {
      title: title.textContent,
      description: description?.textContent ?? null,
      label: link?.firstElementChild.textContent ?? null,
      href: link?.getAttribute('href') ?? null,
      order: [...body.children].map(child => child.className || child.tagName.toLowerCase()),
      image: card.querySelector('img') !== null,
    };
  })()`);
  const standardOrder = [
    'astryx-top-nav-mega-menu-featured-card__title',
    'astryx-top-nav-mega-menu-featured-card__description',
    'astryx-top-nav-mega-menu-featured-card__link',
  ];
  assert.deepEqual(await cardContent('#featured-card-basic'), {
    title: "What's New",
    description: 'Check out the latest features and improvements in the Q2 release.',
    label: 'Read the changelog', href: '#changelog', order: standardOrder, image: false,
  });
  assert.deepEqual(await evaluate(`(() => {
    const section = document.querySelector('#top-nav-featured-card-examples');
    return [...section.querySelectorAll('h2, h3')].slice(0, 3).map(heading => heading.textContent);
  })()`), ['TopNavMegaMenuFeaturedCard', 'TopNavMegaMenuFeaturedCard — Basic', 'Top Nav Mega Menu Featured Card']);
  assert.equal(await evaluate(`${query('#featured-card-basic')}.closest('.astryx-top-nav-mega-menu') === null`), true);
  assert.deepEqual(await cardContent('#featured-card-informative'), {
    title: 'Photo of the week', description: 'From the travel collection.',
    label: null, href: null, order: [standardOrder[0], standardOrder[1], 'small'], image: true,
  });
  assert.equal(await evaluate(`${query('#featured-card-informative small')}.textContent`), 'Gallery picks are updated every Friday.');
  await assertAccessible(basicLink, 'link', 'Read the changelog');
  await evaluate(`${query(basicLink)}.click()`);
  await waitFor(`location.hash === '#changelog' && document.querySelector('#changelog:target') !== null`);
  await assertAccessible(informativeImage, 'image', 'Waves breaking below a coastal bluff');
  assert.equal((await axNode(decorativeImage)).ignored, true);

  const trigger = query('#top-nav-featured-card-examples button[aria-controls]');
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  await waitFor(trigger);
  await evaluate(`${trigger}.scrollIntoView({block: 'center', behavior: 'instant'}); ${trigger}.click()`);
  await waitFor(`${panel}.matches(':popover-open')`);
  const featuredSlotCard = ':scope > .astryx-top-nav-mega-menu__featured > #featured-card-release';
  assert.equal(await evaluate(`${panel}.querySelector(${JSON.stringify(featuredSlotCard)}) !== null`), true);
  assert.deepEqual(await cardContent('#featured-card-release'), {
    title: 'Introducing v2.0',
    description: 'Our biggest release yet with new components, faster builds, and a refreshed design language.',
    label: 'Explore the release', href: '#release', order: standardOrder, image: false,
  });
  await assertAccessible(releaseLink, 'link', 'Explore the release');
  await assertAccessible('#featured-card-rtl a', 'link', 'اقرأ المزيد');
  assert.deepEqual(await evaluate(`(() => {
    const card = document.querySelector('#featured-card-rtl');
    const img = card.querySelector('img');
    const link = card.querySelector('a');
    const [label, arrow] = link.children;
    const ltr = ${query(releaseLink)}.lastElementChild;
    return [img.offsetHeight, img.offsetWidth === card.clientWidth, getComputedStyle(img).objectFit,
      img.alt, img.getAttribute('aria-hidden'), getComputedStyle(ltr).transform,
      getComputedStyle(arrow).transform, arrow.getBoundingClientRect().right <= label.getBoundingClientRect().left];
  })()`), [140, true, 'cover', '', 'true', 'none', 'matrix(-1, 0, 0, 1, 0, 0)', true]);
  await evaluate(`${query(releaseLink)}.click()`);
  await waitFor(`location.hash === '#release' && document.querySelector('#release:target') !== null`);
  await evaluate(`history.replaceState(null, '', location.pathname + location.search)`);
  await evaluate(`document.querySelector('#featured-card-rtl a').click()`);
  await waitFor(`location.hash === '#release'`);
  assert.deepEqual(exceptions, []);
  console.log('Featured card: named examples, image accessibility, RTL, and navigation passed');
});
