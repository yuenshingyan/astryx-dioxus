import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral/paint regression only. This is not a pinned screenshot comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    Object.defineProperty(navigator, 'clipboard', {value: {async writeText(text) {
      window.closureCopiedSource = text;
    }}});
  `});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8309'});
  const fixture = "document.querySelector('#code-block-closure-coordinates')";
  await waitFor(`${fixture}?.querySelectorAll('.astryx-code-block').length === 3`);
  const metrics = await evaluate(`(() => {
    const fixture = ${fixture};
    return ['ordinary', 'diff', 'sibling'].map(name => {
      const block = fixture.querySelector('[data-closure-' + name + '] .astryx-code-block');
      const probe = document.createElement('span');
      probe.style.backgroundColor = 'var(--color-accent-muted)';
      block.append(probe);
      const accent = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return {
        background: getComputedStyle(block).backgroundColor,
        keywordColors: Array.from(block.querySelectorAll('[data-syntax-token=keyword]'), el => getComputedStyle(el).color),
        // Copy's tooltip is mounted inside the header too; read only its label.
        header: block.querySelector('.astryx-code-block__header > span').textContent,
        copyLabel: block.querySelector('button.astryx-code-block__copy').getAttribute('aria-label'),
        rows: Array.from(block.querySelectorAll('.astryx-code-block__line'), row => ({
          number: row.querySelector('[data-number]') ? Number(row.querySelector('[data-number]').dataset.number) : null,
          highlighted: row.dataset.highlighted === 'true',
          kind: row.dataset.diff ?? null,
          paint: getComputedStyle(row).backgroundColor,
          marker: row.querySelector('.astryx-code-block__diff-marker')?.textContent ?? null,
          keywords: row.querySelectorAll('[data-syntax-token=keyword]').length,
        })),
        accent,
      };
    });
  })()`);
  const [ordinary, diff, sibling] = metrics;
  assert.deepEqual(metrics.map(({background}) => background), [
    'rgb(255, 255, 255)', 'rgb(40, 42, 54)', 'rgb(255, 255, 255)',
  ], 'per-instance Dracula overrides the nearest GitHub Light without leaking to a sibling');
  for (const [block, expectedKeyword] of [[ordinary, 'rgb(207, 34, 46)'], [diff, 'rgb(255, 121, 198)'], [sibling, 'rgb(207, 34, 46)']]) {
    assert.ok(block.keywordColors.length > 0);
    assert.ok(block.keywordColors.every(color => color === expectedKeyword));
  }
  assert.equal(ordinary.header, 'excerpt.ts — ts');
  assert.equal(diff.header, 'ts diff');
  assert.deepEqual(metrics.map(({copyLabel}) => copyLabel), ['Copy code', 'Copy code', 'Copy code'],
    'Copy remains independently named rather than contributing to the title/language label');
  for (const block of [ordinary, diff]) {
    assert.deepEqual(block.rows.map(row => row.number), [40, 41, 42, 43, 44, 45]);
    assert.deepEqual(block.rows.filter(row => row.highlighted).map(row => row.number), [40, 43, 44],
      'out-of-range coordinates do not add rows or highlights');
    for (const row of block.rows.filter(row => row.highlighted)) {
      assert.equal(row.paint, block.accent, 'whole-row highlight uses the muted accent, including diff headers and changes');
      assert.notEqual(row.paint, block.background);
    }
  }
  assert.deepEqual(diff.rows.map(row => row.kind), ['header', 'header', 'header', 'removed', 'added', 'context']);
  assert.deepEqual(diff.rows.map(row => row.marker), ['', '', '', '-', '+', ' ']);
  assert.deepEqual(diff.rows.map(row => row.keywords), [0, 0, 0, 1, 1, 1],
    'file/hunk headers are raw; changed and context lines retain base-language keywords');
  assert.equal(diff.rows[1].paint, diff.rows[2].paint, 'file and hunk headers share their quiet paint');
  assert.notEqual(diff.rows[1].paint, diff.accent);
  const source = '--- a/file.ts\n+++ b/file.ts\n@@ -1,2 +1,2 @@\n-const x = 1;\n+const x = 2;\n const y = 3;\n';
  const diffBlock = `${fixture}.querySelector('[data-closure-diff] .astryx-code-block')`;
  assert.equal(await evaluate(`${diffBlock}.querySelector('code').textContent`), source);
  await evaluate(`${diffBlock}.querySelector('button.astryx-code-block__copy').click()`);
  await waitFor(`${diffBlock}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
  assert.equal(await evaluate('window.closureCopiedSource'), source,
    'copy preserves file/hunk headers, markers, whitespace and final newline, not gutter numbers');
  assert.deepEqual(exceptions, []);
  console.log('CodeBlock closure: palette precedence, file coordinates, diff layering, exact copy passed (not visual parity)');
});
