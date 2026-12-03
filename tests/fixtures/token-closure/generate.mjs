// Run against a built checkout of the pinned upstream, not the Dioxus port.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import assert from 'node:assert/strict';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
assert.ok(process.argv.length === 3 || process.argv[3] === '--archive',
  'Usage: node generate.mjs /path/to/built/upstream [--archive]');
const source = resolve(process.argv[2]);
const recipes = 'packages/cli/assets/templates/blocks/components/Token';
if (process.argv[3] !== '--archive') {
  assert.equal(execFileSync('git', ['rev-parse', 'HEAD'], {cwd: source, encoding: 'utf8'}).trim(), pin);
  assert.equal(execFileSync('git', ['status', '--porcelain', '--untracked-files=no'], {cwd: source, encoding: 'utf8'}).trim(), '');
}
const inputs = {
  [`${recipes}/TokenShowcase.tsx`]: '513d7ac819f286f4f5b5a1a0f9389f1fdb367f4d',
  [`${recipes}/TokenClickable.tsx`]: 'ac8ee64058b64cd14f1cc52348e20b641524c1b9',
  [`${recipes}/TokenColors.tsx`]: '2e94c9590b9f68119a0572b1b2f1767d0f3b0868',
  [`${recipes}/TokenEndContent.tsx`]: '8b8bcfdaab1811575d2fcd8f050dfc3bf936725d',
  [`${recipes}/TokenIcon.tsx`]: 'd4005fc43bbbcbb315a35f2f570e35f91ab836e7',
  [`${recipes}/TokenRemovable.tsx`]: '064d122b322567b807ddc97a060ede4ec125b921',
  'packages/core/src/Token/Token.tsx': '174c7fa8759f0021bf1806df365fae950e029817',
  'packages/core/src/reset.css': '45a6eacc096652deca44ca53b7c3a894e78302d9',
  'packages/themes/neutral/src/neutralTheme.ts': '69b053e64622468f34212b9b3b7dc274c8f38947',
  'pnpm-lock.yaml': 'e73a088cf275578d2d1724dfb2b3b852c9274ec5',
};
for (const [path, expected] of Object.entries(inputs)) {
  const body = await readFile(join(source, path));
  const hash = createHash('sha1').update(`blob ${body.length}\0`).update(body).digest('hex');
  assert.equal(hash, expected, `Upstream blob: ${path}`);
}
const docsite = join(source, 'apps/docsite');
const core = join(source, 'packages/core');
const theme = join(source, 'packages/themes/neutral');
const require = createRequire(join(core, 'package.json'));
const {transformAsync} = require('@babel/core');
const scratch = await mkdtemp(join(docsite, '.token-reference-'));
try {
  const recipeNames = ['Showcase', 'Clickable', 'Colors', 'EndContent', 'Icon', 'Removable'];
  for (const name of recipeNames) {
    const filename = join(source, recipes, `Token${name}.tsx`);
    const {code} = await transformAsync(await readFile(filename, 'utf8'), {
      filename, babelrc: false, configFile: false,
      presets: [[require.resolve('@babel/preset-react'), {runtime: 'automatic'}], require.resolve('@babel/preset-typescript')],
    });
    await writeFile(join(scratch, `${name}.mjs`), code);
  }
  await writeFile(join(scratch, 'render.mjs'), `
import {createElement as h} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';
${recipeNames.map(name => `import ${name} from './${name}.mjs';`).join('\n')}
export const markup = Object.fromEntries([['light', 'light'], ['dark', 'dark']].map(([id, mode]) => [id,
  renderToStaticMarkup(h(Theme, {theme: neutralTheme, mode},
    [${recipeNames.join(', ')}].map((Recipe, i) => h('div', {key: i, 'data-token-reference': i}, h(Recipe)))))
]));
`);
  const {markup} = await import(pathToFileURL(join(scratch, 'render.mjs')));
  const sheets = await Promise.all([
    join(core, 'src/reset.css'), join(core, 'dist/astryx.css'), join(theme, 'dist/theme.css'),
  ].map(path => readFile(path, 'utf8')));
  // Full build CSS, including reset, theme scopes, and StyleX layer ordering.
  const fixture = {pin, css: sheets.join('\n'), markup};
  await writeFile(new URL('./reference.json.gz', import.meta.url), gzipSync(JSON.stringify(fixture)));
} finally {
  await rm(scratch, {recursive: true, force: true});
}
