import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const example = 'document.querySelector("#outline-dom-example")';
  const article = `${example}.querySelector('article')`;
  const entries = `Array.from(${example}.querySelectorAll('nav a'), link => [
    decodeURIComponent(link.getAttribute('href')), link.textContent, Number(link.dataset.level),
  ])`;
  const initial = [
    ['#before-you-start', 'Before you start', 2],
    ['#run-the-upgrade', 'Run the upgrade', 2],
    ['#check-the-result', 'Check the result', 2],
  ];
  const expectEntries = expected => waitFor(`JSON.stringify(${entries}) === ${JSON.stringify(JSON.stringify(expected))}`);
  const heading = id => `${article}.querySelector('[id="${id}"]')`;
  const expectArticleHeadings = async expected => assert.deepEqual(await evaluate(`
    Array.from(${article}.querySelectorAll(':scope > section > h2'), heading => [
      '#' + heading.id, heading.textContent, Number(heading.localName.slice(1)),
    ])
  `), expected, 'the plain article contains the headings that Outline links to');

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8224'});
  await waitFor(`${example}?.querySelector('nav a')`);
  await expectEntries(initial);
  await expectArticleHeadings(initial);
  assert.equal(await evaluate(`${article}.hasAttribute('id')`), false, 'the mounted article needs no lookup ID');

  // Mix levels out of order and nest headings under an ordinary section.
  const levels = [6, 1, 3, 2, 5, 4];
  const added = levels.map(level => [`#dom-test-${level}`, `Level ${level}`, level]);
  await evaluate(`(() => {
    const fixture = document.createElement('section');
    fixture.setAttribute('data-dom-outline-fixture', '');
    fixture.innerHTML = ${JSON.stringify(levels.map(level =>
      `<h${level} id="dom-test-${level}">  <span>Level ${level}</span>  </h${level}>`,
    ).join('') + '<h3 data-idless>Do not assign an ID</h3>' +
      '<h4 id="dom-test-blank"> &#160; </h4>' +
      '<h5 id="" data-empty-id>Leave this ID empty</h5>' +
      '<p id="dom-test-not-heading">Not a heading</p>')};
    ${article}.prepend(fixture);
    ${article}.insertAdjacentHTML('beforebegin', '<h2 id="dom-test-unrelated">Outside article</h2>');
  })()`);
  await expectEntries([...added, ...initial]);
  assert.equal(await evaluate(`${article}.querySelector('[data-idless]').getAttribute('id')`), null);
  assert.equal(await evaluate(`${article}.querySelector('[data-empty-id]').getAttribute('id')`), '');

  // Change an existing text node (characterData), not just the heading's children.
  await evaluate(`${heading('dom-test-6')}.querySelector('span').firstChild.data = '  Renamed  '`);
  added[0][1] = 'Renamed';
  await expectEntries([...added, ...initial]);

  await evaluate(`${heading('dom-test-6')}.id = 'dom-test:NewID'`);
  added[0][0] = '#dom-test:NewID';
  await expectEntries([...added, ...initial]);

  await evaluate(`${heading('dom-test-1')}.removeAttribute('id')`);
  added.splice(1, 1);
  await expectEntries([...added, ...initial]);

  await evaluate(`${article}.querySelector('[data-idless]').id = 'dom-test-newly-identified'`);
  added.push(['#dom-test-newly-identified', 'Do not assign an ID', 3]);
  await expectEntries([...added, ...initial]);

  await evaluate(`${heading('dom-test-3')}.remove()`);
  added.splice(1, 1);
  await expectEntries([...added, ...initial]);

  await evaluate(`${article}.querySelector('[data-dom-outline-fixture]').remove()`);
  await expectEntries(initial);
  await evaluate(`${example}.querySelector('button').click()`);
  const expanded = [...initial, ['#new-section-1', 'New section', 2]];
  await expectEntries(expanded);
  await expectArticleHeadings(expanded);
  await evaluate(`${example}.querySelector('nav a[href="#new-section-1"]').click()`);
  await waitFor(`location.hash === '#new-section-1' && document.activeElement === ${heading('new-section-1')}`);
  assert.deepEqual(exceptions, []);
  console.log('useOutlineFromDOM: scoped headings, mutations, and Add section navigation');
});
