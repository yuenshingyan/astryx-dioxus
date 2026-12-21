import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    Object.defineProperty(navigator, 'clipboard', {value: {async writeText(text) {
      window.codeCopyAttempts = (window.codeCopyAttempts ?? 0) + 1;
      if (window.holdCodeCopy) await new Promise(resolve => { window.releaseCodeCopy = resolve; });
      if (window.rejectCodeCopy) throw new Error('Clipboard denied');
      window.copiedCode = text;
    }}});
  `});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8309'});
  const block = `document.querySelector('#code-block-examples')`;
  const pre = `${block}.querySelector('pre')`;
  const button = `${block}.querySelector('button')`;
  const status = `${block}.querySelector('[data-code-block-status][role=status]')`;
  const error = `${block}.querySelector('[data-code-block-error][role=alert]')`;
  await waitFor(`${block} && ${button}`);
  await waitFor(`!!document.querySelector('#chat-list-full-featured .astryx-code-block code')`);
  const compactSpacing = await evaluate(`(() => {
    const compact = document.querySelector('#chat-list-full-featured .astryx-code-block');
    const numbered = ${block}.querySelector('.astryx-code-block:has(> .astryx-code-block__header[data-numbered])');
    const headerless = document.querySelector('#code-block-corner-example .astryx-code-block');
    return [compact, numbered, headerless].map(root => {
      const pre = root.querySelector('.astryx-code-block__pre');
      return [getComputedStyle(pre.querySelector('code')).marginBlockStart,
        getComputedStyle(pre).paddingBlockStart, getComputedStyle(pre).paddingBlockEnd];
    });
  })()`);
  // Source CodeBlock styles.codeWrapperCompact applies only below an unnumbered header.
  assert.deepEqual(compactSpacing, [['-8px', '12px', '12px'], ['0px', '12px', '12px'], ['0px', '12px', '12px']]);
  assert.deepEqual(await evaluate(`[${status}.textContent, ${error}.textContent]`), ['', '']);
  assert.ok(await evaluate(`${button}.getAttribute('aria-label') === 'Copy code' && ${button}.querySelector('[data-copy-glyph=copy]')`));
  await evaluate(`window.codeCopyRegions = [${status}, ${error}]`);
  assert.equal(await evaluate(`${pre}.tabIndex`), 0);
  assert.equal(await evaluate(`${pre}.querySelector('code').textContent.split('\\n').length`), 13);
  assert.equal(await evaluate(`${pre}.querySelectorAll('[aria-hidden=true][data-number]').length`), 13);
  await evaluate(`${button}.click()`);
  await waitFor(`${status}.textContent === 'Copied code' && ${error}.textContent === ''`);
  assert.equal(await evaluate('window.copiedCode'), await evaluate(`${pre}.querySelector('code').textContent`));
  assert.ok((await evaluate('window.copiedCode')).includes('fetch(`/api/users/${id}`)'));
  await evaluate(`window.rejectCodeCopy = true; ${button}.click()`);
  await waitFor(`${error}.textContent === 'Failed to copy value to clipboard.' && ${status}.textContent === ''`);
  assert.ok(await evaluate(`${button}.getAttribute('aria-label') === ${error}.textContent && ${button}.querySelector('[data-copy-glyph=failure]')`));
  assert.ok(await evaluate(`!${block}.textContent.includes('Clipboard denied')`));
  await evaluate(`window.rejectCodeCopy = false; ${button}.click()`);
  await waitFor(`${status}.textContent === 'Copied code' && ${error}.textContent === ''`);
  assert.ok(await evaluate(`${status} === window.codeCopyRegions[0] && ${error} === window.codeCopyRegions[1]`));
  const diff = `document.getElementById('code-block-diff-example')`;
  const source = '--- a/settings.rs\n+++ b/settings.rs\n@@ -1,2 +1,2 @@\n-const RETRIES: u8 = 2;\n+const RETRIES: u8 = 3;\n const DELAY: u8 = 5;';
  assert.deepEqual(await evaluate(`Array.from(${diff}.querySelectorAll('[data-diff]'), el => el.dataset.diff)`), ['header', 'header', 'header', 'removed', 'added', 'context']);
  assert.equal(await evaluate(`${diff}.querySelector('code').textContent`), source);
  assert.ok(await evaluate(`getComputedStyle(${diff}.querySelector('[data-diff=added]')).backgroundColor !== getComputedStyle(${diff}.querySelector('[data-diff=removed]')).backgroundColor`));
  await evaluate(`window.rejectCodeCopy = false; ${diff}.querySelector('button').click()`);
  await waitFor(`${diff}.querySelector('[data-code-block-status][role=status]').textContent === 'Copied code'`);
  assert.equal(await evaluate('window.copiedCode'), source);
  const disclosure = `document.getElementById('code-block-disclosure-example')`;
  const toggle = `${disclosure}.querySelector('button[aria-expanded]')`;
  const actions = `${disclosure}.querySelector('.astryx-code-block__actions')`;
  const save = `${actions}.querySelector('button:first-child')`;
  // Copy's tooltip may append siblings after its trigger; target the control, not its position.
  const copy = `${actions}.querySelector('button.astryx-code-block__copy')`;
  const region = `document.getElementById(${toggle}.getAttribute('aria-controls'))`;
  const [cardPaint, ...rowPaints] = await evaluate(`[
    getComputedStyle(${region}.closest('.astryx-code-block')).backgroundColor,
    ...Array.from(${region}.querySelectorAll('.astryx-code-block__line'), row => getComputedStyle(row).backgroundColor),
  ]`);
  const highlightPaint = rowPaints[7];
  assert.notEqual(highlightPaint, cardPaint, 'line emphasis must differ from the card background');
  assert.notEqual(highlightPaint, rowPaints[0], 'line emphasis must differ from an ordinary row');
  assert.deepEqual(rowPaints.flatMap((paint, index) => paint === highlightPaint ? [index + 1] : []), [8, 9, 10]);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${toggle}.getAttribute('aria-expanded')`), 'true', 'collapsible source starts expanded');
  assert.equal(await evaluate(`${region}.hidden`), false);
  assert.ok(await evaluate(`${actions}.parentElement.classList.contains('astryx-code-block__header') && !${toggle}.contains(${actions})`));
  await evaluate(`window.originalCodeRegion = ${region}; ${toggle}.focus()`);
  const press = async (key, code, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code, windowsVirtualKeyCode});
  };
  await press(' ', 'Space', 32, ' ');
  await waitFor(`${toggle}.getAttribute('aria-expanded') === 'false' && ${region}.hidden && ${region}.getClientRects().length === 0 && document.activeElement === ${toggle}`);
  assert.deepEqual(await evaluate(`Array.from(${actions}.querySelectorAll('button'), el => el.getAttribute('aria-label') ?? el.textContent.trim())`), ['Save excerpt', 'Copy code']);
  await evaluate(`${save}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${save}.textContent.trim() === 'Saved' && ${region}.hidden && document.activeElement === ${save}`);
  assert.equal(await evaluate(`${actions}.querySelectorAll('button.astryx-code-block__copy').length`), 1);
  assert.equal(await evaluate(`${copy}.getAttribute('aria-label')`), 'Copy code');
  await evaluate(`${copy}.click()`);
  await waitFor(`${disclosure}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
  assert.equal(await evaluate('window.copiedCode'), await evaluate(`${pre}.querySelector('code').textContent`));
  assert.ok(await evaluate(`${region}.hidden && window.originalCodeRegion === ${region}`));
  await evaluate(`${toggle}.focus()`);
  await press('Enter', 'Enter', 13, '\r');
  await waitFor(`${toggle}.getAttribute('aria-expanded') === 'true' && !${region}.hidden && window.originalCodeRegion === ${region}`);
  const counts = `${disclosure}.querySelector('[data-copy-counts]').textContent`;
  await waitFor(`${counts} === 'Copies: 1; failures: 0'`);
  await evaluate(`window.rejectCodeCopy = true; window.holdCodeCopy = true; window.attemptsBeforeFailure = window.codeCopyAttempts; ${copy}.click()`);
  await waitFor(`typeof window.releaseCodeCopy === 'function'`);
  await evaluate(`${copy}.click()`);
  assert.equal(await evaluate('window.codeCopyAttempts - window.attemptsBeforeFailure'), 1, 'pending repeated click must not start another clipboard write');
  assert.equal(await evaluate(counts), 'Copies: 1; failures: 0', 'no callback before the write settles');
  await evaluate(`window.releaseCodeCopy(); window.holdCodeCopy = false`);
  await waitFor(`${counts} === 'Copies: 1; failures: 1'`);
  const failure = `${disclosure}.querySelector('[data-code-block-error][role=alert]')`;
  const success = `${disclosure}.querySelector('[data-code-block-status][role=status]')`;
  assert.equal(await evaluate(`${failure}.textContent`), 'Failed to copy value to clipboard.');
  assert.equal(await evaluate(`${success}.textContent`), '');
  assert.ok(await evaluate(`${copy}.querySelector('[data-copy-glyph=failure]') && ${copy}.getAttribute('aria-label') === ${failure}.textContent`));
  assert.equal(await evaluate(`${disclosure}.textContent.includes('Clipboard denied')`), false, 'error details remain private');
  await evaluate(`window.rejectCodeCopy = false; ${copy}.click()`);
  await waitFor(`${counts} === 'Copies: 2; failures: 1' && ${failure}.textContent === ''`);
  assert.ok(await evaluate(`${copy}.querySelector('[data-copy-glyph=success]')`));
  assert.equal(await evaluate(`${success}.textContent`), 'Copied code');
  await evaluate(`${toggle}.click()`);
  await waitFor(`${region}.hidden`);
  const titleToggle = `${disclosure}.querySelector('[data-toggle-excerpt-title]')`;
  await evaluate(`${titleToggle}.click()`);
  await waitFor(`!${toggle} && !window.originalCodeRegion.hidden`);
  await evaluate(`${titleToggle}.click()`);
  await waitFor(`${toggle}?.getAttribute('aria-expanded') === 'true' && !${region}.hidden`);
  const corner = `document.querySelector('#code-block-corner-example .astryx-code-block')`;
  assert.ok(await evaluate(`!${corner}.querySelector('.astryx-code-block__header')`));
  assert.ok(await evaluate(`${corner}.querySelector('pre').getBoundingClientRect().right <= ${corner}.querySelector('.astryx-code-block__actions').getBoundingClientRect().left`));
  assert.deepEqual(await evaluate(`Array.from(${corner}.querySelectorAll('a,button'), el => el.getAttribute('aria-label') ?? el.textContent.trim())`), ['See full excerpt', 'Copy code']);
  const intrinsic = "document.getElementById('code-block-closure-sizing')";
  const intrinsicMetrics = await evaluate(`(() => {
    const parent = ${intrinsic};
    const blocks = Array.from(parent.querySelectorAll('.astryx-code-block'));
    return {
      parent: parent.getBoundingClientRect().width,
      rootRem: parseFloat(getComputedStyle(document.documentElement).fontSize),
      widths: blocks.map(el => el.getBoundingClientRect().width),
      declared: blocks.map(el => el.style.inlineSize),
      computed: blocks.map(el => getComputedStyle(el).width),
    };
  })()`);
  assert.deepEqual(intrinsicMetrics.declared, ['', 'fit-content', 'calc(100% - 2rem)']);
  assert.equal(intrinsicMetrics.widths[0], Math.min(400, intrinsicMetrics.parent), 'short default source uses intrinsic 400px floor, not full parent');
  assert.equal(intrinsicMetrics.widths[1], intrinsicMetrics.widths[0], 'explicit fit-content matches default');
  assert.ok(Math.abs(intrinsicMetrics.widths[2] - (intrinsicMetrics.parent - 2 * intrinsicMetrics.rootRem)) <= 1,
    `CSS expression resolves against parent: ${JSON.stringify(intrinsicMetrics)}`);
  const widthDemo = "document.getElementById('code-block-width-example')";
  const widths = `Array.from(${widthDemo}.querySelectorAll('.astryx-code-block'), el => el.getBoundingClientRect().width)`;
  assert.deepEqual(await evaluate(widths), [240, 360]);
  await evaluate(`${widthDemo}.style.inlineSize = '180px'`);
  assert.deepEqual(await evaluate(widths), [180, 180]);
  await evaluate(`${corner}.parentElement.style.inlineSize = '180px'; ${corner}.dir = 'rtl'`);
  assert.equal(await evaluate(`${corner}.getBoundingClientRect().width`), 180);
  assert.ok(await evaluate(`${corner}.querySelector('pre').getBoundingClientRect().left >= ${corner}.querySelector('.astryx-code-block__actions').getBoundingClientRect().right`));
  const card = `${widthDemo}.querySelector('[data-container=card]')`;
  const section = `${widthDemo}.querySelector('[data-container=section]')`;
  assert.deepEqual(await evaluate(`[${card}.dataset.size, ${card}.dataset.container, ${section}.dataset.size, ${section}.dataset.container]`), ['md', 'card', 'sm', 'section']);
  assert.ok(await evaluate(`getComputedStyle(${card}).backgroundColor !== 'rgba(0, 0, 0, 0)' && parseFloat(getComputedStyle(${card}).borderTopWidth) > 0 && parseFloat(getComputedStyle(${card}).borderRadius) > 0`), 'default card paints a surface, border and radius');
  assert.deepEqual(await evaluate(`[getComputedStyle(${section}).backgroundColor, getComputedStyle(${section}).borderTopWidth, getComputedStyle(${section}).borderRadius]`), ['rgba(0, 0, 0, 0)', '0px', '0px']);
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${section}.querySelector('pre')).fontSize) < parseFloat(getComputedStyle(${card}.querySelector('pre')).fontSize)`));
  assert.ok(await evaluate(`${section}.querySelector('[data-syntax-token=keyword]') && !${section}.querySelector('[data-syntax-ranges]')`));
  if (await evaluate(`typeof Highlight === 'function' && !!CSS.highlights`)) {
    await waitFor(`${card}.querySelector('[data-syntax-ranges]')`);
    await waitFor(`Array.from(CSS.highlights.get('astryx-code-keyword') ?? []).some(range => ${card}.contains(range.startContainer) && range.toString() === 'let')`);
    await waitFor(`${pre}.querySelector('[data-syntax-ranges]')`);
  } else {
    assert.ok(await evaluate(`${card}.querySelector('[data-syntax-token=keyword]')`));
  }
  assert.equal(await evaluate(`${card}.querySelector('code').textContent`), 'let answer = 42;\n');
  await evaluate(`${card}.querySelector('button').click()`);
  await waitFor(`${card}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
  assert.equal(await evaluate('window.copiedCode'), 'let answer = 42;\n');
  const scrollable = "document.querySelector('#code-block-scrollable-example pre')";
  // max-block-size bounds the content box; clientHeight also includes block padding.
  const scrollMetrics = await evaluate(`(() => {
    const viewport = ${scrollable};
    const style = getComputedStyle(viewport);
    return {
      maxBlockSize: style.maxBlockSize,
      contentHeight: viewport.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom),
      clientHeight: viewport.clientHeight,
      scrollHeight: viewport.scrollHeight,
      overflowY: style.overflowY,
    };
  })()`);
  assert.equal(scrollMetrics.maxBlockSize, '280px');
  assert.ok(scrollMetrics.contentHeight > 0 && scrollMetrics.contentHeight <= 280,
    `scrollable content box must respect max_height: ${JSON.stringify(scrollMetrics)}`);
  assert.ok(scrollMetrics.scrollHeight > scrollMetrics.clientHeight,
    `the 50-line sample must overflow vertically: ${JSON.stringify(scrollMetrics)}`);
  assert.equal(scrollMetrics.overflowY, 'auto');
  await evaluate(`${scrollable}.scrollTop = 100`);
  assert.ok(await evaluate(`${scrollable}.scrollTop > 0`), 'bounded content actually scrolls vertically');
  const snippet = "document.querySelector('#code-block-snippet-example .astryx-code-block:last-child pre')";
  assert.ok(await evaluate(`${snippet}.scrollWidth > ${snippet}.clientWidth`));
  assert.equal(await evaluate(`${snippet}.dataset.wrapped`), 'false');
  await evaluate(`${snippet}.scrollLeft = 100`);
  assert.ok(await evaluate(`${snippet}.scrollLeft > 0`), 'long unwrapped source actually scrolls horizontally');
  const terminal = "document.querySelector('#code-block-terminal-example .astryx-code-block')";
  assert.deepEqual(await evaluate(`[${terminal}.dataset.language, getComputedStyle(${terminal}).backgroundColor, ${terminal}.querySelectorAll('[data-number]').length, ${terminal}.querySelector('button').getAttribute('aria-label')]`), ['bash', 'rgb(13, 17, 23)', 0, 'Copy code']);
  assert.deepEqual(exceptions, []);
  console.log('Code Block: presentation, syntax modes, scrolling, disclosure and clipboard feedback passed');
});
