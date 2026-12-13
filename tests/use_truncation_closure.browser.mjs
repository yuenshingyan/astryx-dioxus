// Offline native-browser test of shared observation when a clamped ref changes roots.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {openTextPage} from './internal/text_cdp.mjs';

const scripts = await Promise.all([
  '../src/utils/shared_resize_observer.js',
  '../src/utils/shared_mutation_observer.js',
  '../src/text/use_truncation.js',
].map(path => readFile(new URL(path, import.meta.url), 'utf8')));
const page = await openTextPage();
const {evaluate, waitFor} = page;
try {
  await evaluate(`(() => {
    ${scripts.join('\n')}
    const make = text => {
      const element = document.createElement('div');
      element.style.cssText = 'width:100px;overflow:hidden;white-space:nowrap';
      element.textContent = text;
      document.body.append(element);
      return element;
    };
    const resize = Symbol.for('astryx.dioxus.sharedResizeObserver');
    const content = Symbol.for('astryx.dioxus.sharedContentObserver');
    const cells = Array.from({length:24}, (_, i) => {
      const element = make('Overflowing status text for cell ' + i);
      const cell = { element };
      cell.hook = createTruncation((cut, fullText) => { cell.answer = [cut, fullText]; });
      cell.hook.attach(element, 1, false);
      return cell;
    });
    const resizeObserver = document[resize].observer;
    const contentObserver = document[content].observer;
    const replacement = make('Fits');
    window.fixture = { resize, content, cells, resizeObserver, contentObserver, replacement };
    return true;
  })()`);
  await waitFor('fixture.cells.every(cell => cell.answer[0] && cell.answer[1] === cell.element.textContent)');
  assert.deepEqual(await evaluate(`[
    document[fixture.resize].callbacks.size, document[fixture.content].callbacks.size
  ]`), [24, 25], 'all cells register with the same observer of each kind; removal watches the document once');

  await evaluate('fixture.cells[0].hook.attach(fixture.replacement, 1, false)');
  await waitFor('!fixture.cells[0].answer[0] && fixture.cells[0].answer[1] === "Fits"');
  assert.deepEqual(await evaluate(`(() => {
    const {resize, content, cells, resizeObserver, contentObserver, replacement} = fixture;
    const old = cells[0].element;
    return [old.isConnected, document[resize].observer === resizeObserver,
      document[content].observer === contentObserver, document[resize].callbacks.has(old),
      document[content].callbacks.has(old), document[resize].callbacks.has(replacement),
      document[content].callbacks.has(replacement), cells[1].answer[0]];
  })()`), [true, true, true, false, false, true, true, true],
  'reattachment releases the still-connected old root, observes the replacement and preserves peer measurements');

  await evaluate('fixture.cells.forEach(cell => cell.hook.dispose())');
  assert.equal(await evaluate('!document[fixture.resize] && !document[fixture.content]'), true);
  assert.deepEqual(page.errors, []);
} finally {
  await page.close();
}
