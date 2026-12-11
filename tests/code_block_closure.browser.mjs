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
  // Catalog recipes 13–16: compare actual rendered source and interaction with
  // pinned template inputs, not with another render of the port.
  const catalog = title => `Array.from(document.querySelectorAll('#code-block-examples h3')).find(el => el.textContent === ${JSON.stringify(title)}).nextElementSibling`;
  const commands = [
    'npm install @astryxdesign/core',
    'yarn add @astryxdesign/theme-neutral',
    'astryx upgrade --from 0.6.0 --apply --path apps/web/src --install-deps\nnpm run build',
  ];
  const snippets = "document.querySelectorAll('#code-block-snippet-example .astryx-code-block')";
  assert.equal(await evaluate(`${snippets}.length`), 3);
  for (const [index, source] of commands.entries()) {
    const snippet = `${snippets}[${index}]`;
    assert.deepEqual(await evaluate(`(() => {
      const block = ${snippet};
      const pre = block.querySelector('pre');
      const actions = block.querySelector('.astryx-code-block__actions');
      const button = actions.querySelector('button.astryx-code-block__copy');
      const p = pre.getBoundingClientRect(), a = actions.getBoundingClientRect();
      return {
        source: pre.querySelector('code').textContent,
        language: block.dataset.language,
        header: !!block.querySelector('.astryx-code-block__header'),
        numbers: block.querySelectorAll('[data-number]').length,
        rows: block.querySelectorAll('.astryx-code-block__line').length,
        separateColumn: p.right <= a.left,
        copyName: button.getAttribute('aria-label'),
      };
    })()`), {
      source, language: 'bash', header: false, numbers: 0,
      rows: index === 2 ? 2 : 1, separateColumn: true, copyName: 'Copy code',
    }, `Snippet ${index}: exact command, headerless rows and non-overlapping Copy column`);
    await evaluate(`${snippet}.querySelector('button.astryx-code-block__copy').click()`);
    await waitFor(`${snippet}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
    assert.equal(await evaluate('window.closureCopiedSource'), source);
  }
  const highlightedSource = `interface User {
  id: string;
  name: string;
}

export function useUser(id: string) {
  const [user, setUser] = useState<User>();
  useEffect(() => {
    fetchUser(id).then(setUser);
  }, [id]);
  return user;
}`;
  const configSource = `{
  "name": "@astryxdesign/core",
  "version": "0.0.5",
  "dependencies": {
    "@astryxdesign/theme-neutral": "^0.1.0",
    "react": "^19.0.0"
  },
  "scripts": {
    "build": "tsup",
    "test": "vitest"
  }
}`;
  const scrollSource = Array.from({length: 50}, (_, i) => `const line${i + 1} = ${i + 1};`).join('\n');
  for (const [title, block, source, language, header, highlighted] of [
    ['Highlighted', catalog('Code — Highlighted'), highlightedSource, 'typescript', 'useUser.ts — typescript', [8, 9, 10]],
    ['Config', catalog('Code — Config'), configSource, 'json', 'package.json — json', []],
    ['Scrollable', "document.querySelector('#code-block-scrollable-example .astryx-code-block')", scrollSource, 'typescript', 'many-lines.ts — typescript', []],
  ]) {
    assert.equal(await evaluate(`${block}.querySelector('code').textContent`), source, `${title}: pinned source`);
    assert.equal(await evaluate(`${block}.dataset.language`), language);
    assert.equal(await evaluate(`${block}.querySelector('.astryx-code-block__header > span').textContent`), header);
    assert.deepEqual(await evaluate(`Array.from(${block}.querySelectorAll('[data-number]'), el => [Number(el.dataset.number), el.getAttribute('aria-hidden')])`),
      source.split('\n').map((_, i) => [i + 1, 'true']), `${title}: complete decorative gutter`);
    assert.deepEqual(await evaluate(`Array.from(${block}.querySelectorAll('.astryx-code-block__line'), (row, i) => row.dataset.highlighted === 'true' ? i + 1 : null).filter(n => n !== null)`), highlighted);
    if (highlighted.length) {
      assert.ok(await evaluate(`(() => {
        const block = ${block};
        const rows = block.querySelectorAll('.astryx-code-block__line');
        const probe = document.createElement('span');
        probe.style.backgroundColor = 'var(--color-accent-muted)';
        block.append(probe);
        const accent = getComputedStyle(probe).backgroundColor;
        probe.remove();
        return [7, 8, 9].every(i => getComputedStyle(rows[i]).backgroundColor === accent)
          && getComputedStyle(rows[0]).backgroundColor !== accent;
      })()`), 'Highlighted: only focus rows use accent-muted paint');
    }
    await evaluate(`${block}.querySelector('button.astryx-code-block__copy').click()`);
    await waitFor(`${block}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
    assert.equal(await evaluate('window.closureCopiedSource'), source, `${title}: Copy excludes gutter and header`);
  }
  // Recipes 17–18: exact pinned inputs and observable controls, not visual parity.
  const showcaseSource = `import {useState, useEffect} from 'react';

export function useUser(id: string) {
  const [user, setUser] = useState<User | null>(null);

  useEffect(() => {
    fetch(\`/api/users/\${id}\`)
      .then(res => res.json())
      .then(setUser);
  }, [id]);

  return user;
}`;
  const terminalSource = '$ astryx init --features agents\n[ok] AI agent docs: AGENTS.md created (Astryx 0.7.17)\n$ pnpm astryx component CodeBlock --dense';
  const terminal = "document.querySelector('#code-block-terminal-example .astryx-code-block')";
  for (const [name, block, source, language, header, hasGutter] of [
    ['CodeBlock', catalog('CodeBlock'), showcaseSource, 'typescript', 'useUser.ts — typescript', true],
    ['Terminal', terminal, terminalSource, 'bash', 'bash', false],
  ]) {
    assert.equal(await evaluate(`${block}.querySelector('code').textContent`), source, `${name}: exact pinned source including blank lines and template literals`);
    assert.equal(await evaluate(`${block}.dataset.language`), language);
    assert.equal(await evaluate(`${block}.querySelector('.astryx-code-block__header > span').textContent`), header, `${name}: filename/language label excludes Copy tooltip`);
    assert.deepEqual(await evaluate(`Array.from(${block}.querySelectorAll('[data-number]'), el => [Number(el.dataset.number), el.getAttribute('aria-hidden')])`),
      hasGutter ? source.split('\n').map((_, i) => [i + 1, 'true']) : [], `${name}: complete decorative gutter or no gutter`);
    assert.equal(await evaluate(`${block}.querySelectorAll('.astryx-code-block__line').length`), source.split('\n').length);
    assert.equal(await evaluate(`${block}.querySelectorAll('button.astryx-code-block__copy').length`), 1);
    const copy = `${block}.querySelector('button.astryx-code-block__copy')`;
    assert.equal(await evaluate(`${copy}.getAttribute('aria-label')`), 'Copy code');
    assert.equal(await evaluate(`${copy}.disabled`), false);
    await evaluate(`${copy}.click()`);
    await waitFor(`${block}.querySelector('[data-code-block-status]').textContent === 'Copied code'`);
    assert.equal(await evaluate('window.closureCopiedSource'), source, `${name}: exact-source mocked clipboard excludes title and gutter`);
    assert.equal(await evaluate(`${copy}.getAttribute('aria-label')`), 'Copied code');
  }
  assert.deepEqual(await evaluate(`(() => {
    const block = ${terminal};
    const style = getComputedStyle(block);
    return [style.backgroundColor, getComputedStyle(block.querySelector('code')).color,
      getComputedStyle(block.querySelector('.astryx-code-block__header > span')).color];
  })()`), ['rgb(13, 17, 23)', 'rgb(230, 237, 243)', 'rgb(139, 148, 158)'],
  // Pinned githubDark.variable is #e6edf3; #c9d1d9 is punctuation, not base text.
  'Terminal inherits GitHub Dark background, variable and comment colors from SyntaxTheme');
  assert.ok(await evaluate(`(() => {
    const block = ${terminal};
    const width = block.getBoundingClientRect().width;
    return width > 0 && width <= 480 && Math.abs(width - block.parentElement.clientWidth) <= 1;
  })()`), 'Terminal fills its available scoped container, capped at the pinned 480px');
  // Actual bounded scrolling is also covered by the existing code_block suite.
  const scroll = "document.querySelector('#code-block-scrollable-example pre')";
  assert.equal(await evaluate(`getComputedStyle(${scroll}).maxBlockSize`), '280px');
  await evaluate(`${scroll}.scrollTop = ${scroll}.scrollHeight`);
  assert.ok(await evaluate(`${scroll}.scrollTop > 0 && ${scroll}.scrollHeight > ${scroll}.clientHeight`),
    'Scrollable: 50-line file actually moves within its max-height viewport');
  assert.deepEqual(exceptions, []);
  console.log('CodeBlock closure: palette precedence, file coordinates, diff layering, recipes 13–18 and exact copy passed (not visual parity)');
});
